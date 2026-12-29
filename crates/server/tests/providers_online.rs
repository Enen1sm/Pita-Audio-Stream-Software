use std::sync::Arc;
use std::sync::atomic::{AtomicUsize, Ordering};

use axum::body::Body;
use axum::http::{Request, StatusCode, header};
use http_body_util::BodyExt;
use pita_server::AppState;
use pita_server::config::AppConfig;
use pita_server::db::init_pool_and_migrate;
use pita_server::modules::providers::registry::{ProviderRegistry, deduplicate_tracks};
use pita_server::modules::providers::youtube::parse_iso8601_duration_ms;
use pita_server::modules::providers::{
    MusicProvider, ProviderError, ProviderFuture, is_allowed_archive_license_url,
};
use pita_server::routes::build_router;
use pita_shared::model::{
    LibraryOverviewResponse, LicenseAttribution, PlaybackDescriptor, PlaybackKind, ProviderId,
    SearchResponse, SourceType, TrackSourceLink, TrackSummary,
};
use tower::ServiceExt;

struct MockProvider {
    id: ProviderId,
    enabled: bool,
    fail: bool,
    calls: AtomicUsize,
    tracks: Vec<TrackSummary>,
}

impl MusicProvider for MockProvider {
    fn id(&self) -> ProviderId {
        self.id
    }

    fn is_enabled(&self) -> bool {
        self.enabled
    }

    fn search<'a>(
        &'a self,
        _query: &'a str,
        _limit: usize,
    ) -> ProviderFuture<'a, Vec<TrackSummary>> {
        self.calls.fetch_add(1, Ordering::SeqCst);
        let fail = self.fail;
        let tracks = self.tracks.clone();
        Box::pin(async move {
            if fail {
                Err(ProviderError::Timeout)
            } else {
                Ok(tracks)
            }
        })
    }

    fn get_metadata<'a>(
        &'a self,
        external_id: &'a str,
    ) -> ProviderFuture<'a, Option<TrackSummary>> {
        let found = self
            .tracks
            .iter()
            .find(|t| t.external_id.as_deref() == Some(external_id))
            .cloned();
        Box::pin(async move { Ok(found) })
    }

    fn resolve_playback<'a>(
        &'a self,
        external_id: &'a str,
    ) -> ProviderFuture<'a, PlaybackDescriptor> {
        let id = self.id;
        let ext = external_id.to_string();
        Box::pin(async move {
            if id == ProviderId::Youtube {
                Ok(PlaybackDescriptor::YoutubeEmbed {
                    watch_url: format!("https://www.youtube.com/watch?v={ext}"),
                    video_id: ext,
                })
            } else {
                Ok(PlaybackDescriptor::AudioStream {
                    url: format!("https://example.org/stream/{ext}.mp3"),
                    mime_type: Some("audio/mpeg".to_string()),
                })
            }
        })
    }
}

fn sample_external_track(
    provider: ProviderId,
    ext_id: &str,
    title: &str,
    artist: &str,
    duration_ms: i64,
    playback_kind: PlaybackKind,
    source_type: SourceType,
) -> TrackSummary {
    let origin_url = format!("https://example.org/{}/{ext_id}", provider.as_str());
    let stream_url = if playback_kind == PlaybackKind::AudioStream {
        Some(format!("https://example.org/stream/{ext_id}.mp3"))
    } else {
        None
    };
    TrackSummary {
        id: format!("{}:{ext_id}", provider.as_str()),
        title: title.to_string(),
        artist_id: format!("{}-artist:1", provider.as_str()),
        artist_name: artist.to_string(),
        album_id: None,
        album_title: None,
        duration_ms,
        license: LicenseAttribution {
            source_type,
            license_name: "CC BY 4.0".to_string(),
            license_url: Some("https://creativecommons.org/licenses/by/4.0/".to_string()),
            attribution_text: format!("{artist} ({})", provider.display_label()),
        },
        provider,
        external_id: Some(ext_id.to_string()),
        origin_url: Some(origin_url.clone()),
        artwork_url: None,
        playback_kind,
        stream_url: stream_url.clone(),
        sources: vec![TrackSourceLink {
            provider,
            external_id: ext_id.to_string(),
            origin_url,
            license_name: "CC BY 4.0".to_string(),
            license_url: Some("https://creativecommons.org/licenses/by/4.0/".to_string()),
            attribution_text: format!("{artist} ({})", provider.display_label()),
            playback_kind,
            stream_url,
        }],
    }
}

#[test]
fn archive_license_filter_and_iso_duration_work() {
    assert!(!is_allowed_archive_license_url(None));
    assert!(!is_allowed_archive_license_url(Some("")));
    assert!(!is_allowed_archive_license_url(Some(
        "https://example.com/all-rights-reserved"
    )));
    assert!(is_allowed_archive_license_url(Some(
        "http://creativecommons.org/licenses/by/4.0/"
    )));
    assert!(is_allowed_archive_license_url(Some(
        "https://creativecommons.org/publicdomain/zero/1.0/"
    )));

    assert_eq!(parse_iso8601_duration_ms("PT3M42S"), 222_000);
    assert_eq!(parse_iso8601_duration_ms("PT1H2M5S"), 3_725_000);
    assert_eq!(parse_iso8601_duration_ms("invalid"), 0);
}

#[test]
fn deduplicate_tracks_preserves_all_source_links() {
    let audius = sample_external_track(
        ProviderId::Audius,
        "a1",
        "Hujan Malam",
        "Raka",
        180_000,
        PlaybackKind::AudioStream,
        SourceType::ExternalStream,
    );
    let yt = sample_external_track(
        ProviderId::Youtube,
        "y1",
        "Hujan Malam (Official Audio)",
        "Raka",
        182_000,
        PlaybackKind::YoutubeEmbed,
        SourceType::YoutubeEmbed,
    );

    let merged = deduplicate_tracks(vec![yt, audius]);
    assert_eq!(merged.len(), 1);
    assert_eq!(merged[0].provider, ProviderId::Audius);
    assert_eq!(merged[0].sources.len(), 2);
    assert!(
        merged[0]
            .sources
            .iter()
            .any(|s| s.provider == ProviderId::Audius)
    );
    assert!(
        merged[0]
            .sources
            .iter()
            .any(|s| s.provider == ProviderId::Youtube)
    );
}

#[tokio::test]
async fn online_search_cache_graceful_degradation_and_materialize_flow() {
    let pool = init_pool_and_migrate("sqlite::memory:")
        .await
        .expect("sqlite migration 0001+0002 succeeds");

    let audius_mock = Arc::new(MockProvider {
        id: ProviderId::Audius,
        enabled: true,
        fail: false,
        calls: AtomicUsize::new(0),
        tracks: vec![sample_external_track(
            ProviderId::Audius,
            "aud-101",
            "Gelombang Malam",
            "Nada Indie",
            195_000,
            PlaybackKind::AudioStream,
            SourceType::ExternalStream,
        )],
    });
    let jamendo_mock = Arc::new(MockProvider {
        id: ProviderId::Jamendo,
        enabled: true,
        fail: true,
        calls: AtomicUsize::new(0),
        tracks: Vec::new(),
    });
    let youtube_mock = Arc::new(MockProvider {
        id: ProviderId::Youtube,
        enabled: true,
        fail: false,
        calls: AtomicUsize::new(0),
        tracks: vec![sample_external_track(
            ProviderId::Youtube,
            "yt-999",
            "Gelombang Malam (Official Audio)",
            "Nada Indie",
            196_000,
            PlaybackKind::YoutubeEmbed,
            SourceType::YoutubeEmbed,
        )],
    });

    let registry = Arc::new(ProviderRegistry::from_providers(
        pool.clone(),
        vec![
            audius_mock.clone(),
            jamendo_mock.clone(),
            youtube_mock.clone(),
        ],
    ));

    let temp_audio_dir = std::env::temp_dir().join(format!("pita-online-{}", uuid::Uuid::new_v4()));
    let mut config = AppConfig::for_tests(temp_audio_dir.clone(), 1024, false);
    config.online_providers_enabled = true;
    let app = build_router(AppState::with_providers(pool, config, registry));

    // 1. Search without include_youtube skips YouTube and survives Jamendo timeout
    let s1 = app
        .clone()
        .oneshot(
            Request::builder()
                .uri("/api/search?q=Gelombang")
                .body(Body::empty())
                .unwrap(),
        )
        .await
        .unwrap();
    assert_eq!(s1.status(), StatusCode::OK);
    let r1: SearchResponse =
        serde_json::from_slice(&s1.into_body().collect().await.unwrap().to_bytes()).unwrap();
    assert_eq!(r1.tracks.len(), 1);
    assert_eq!(audius_mock.calls.load(Ordering::SeqCst), 1);
    assert_eq!(youtube_mock.calls.load(Ordering::SeqCst), 0);

    // 2. Search with include_youtube merges duplicate track and hits Audius cache
    let s2 = app
        .clone()
        .oneshot(
            Request::builder()
                .uri("/api/search?q=Gelombang&include_youtube=true")
                .body(Body::empty())
                .unwrap(),
        )
        .await
        .unwrap();
    assert_eq!(s2.status(), StatusCode::OK);
    let r2: SearchResponse =
        serde_json::from_slice(&s2.into_body().collect().await.unwrap().to_bytes()).unwrap();
    assert_eq!(r2.tracks.len(), 1);
    assert_eq!(r2.tracks[0].sources.len(), 2);
    assert_eq!(audius_mock.calls.load(Ordering::SeqCst), 1); // served from SQLite cache
    assert_eq!(youtube_mock.calls.load(Ordering::SeqCst), 1);

    // 3. Playback endpoint resolves external stream cleanly
    let pb_res = app
        .clone()
        .oneshot(
            Request::builder()
                .uri("/api/tracks/youtube:yt-999/playback")
                .body(Body::empty())
                .unwrap(),
        )
        .await
        .unwrap();
    assert_eq!(pb_res.status(), StatusCode::OK);
    let pb: PlaybackDescriptor =
        serde_json::from_slice(&pb_res.into_body().collect().await.unwrap().to_bytes()).unwrap();
    assert!(matches!(pb, PlaybackDescriptor::YoutubeEmbed { .. }));

    // 4. Materialize online track -> Favorite -> Library check
    let mat_body = serde_json::json!({ "track": r2.tracks[0] });
    let mat_res = app
        .clone()
        .oneshot(
            Request::builder()
                .method("POST")
                .uri("/api/tracks/materialize")
                .header(header::CONTENT_TYPE, "application/json")
                .body(Body::from(mat_body.to_string()))
                .unwrap(),
        )
        .await
        .unwrap();
    assert_eq!(mat_res.status(), StatusCode::OK);
    let saved: TrackSummary =
        serde_json::from_slice(&mat_res.into_body().collect().await.unwrap().to_bytes()).unwrap();
    assert_eq!(saved.id, "audius:aud-101");

    let reg = app
        .clone()
        .oneshot(
            Request::builder()
                .method("POST")
                .uri("/api/auth/register")
                .header(header::CONTENT_TYPE, "application/json")
                .body(Body::from(
                    r#"{"username":"online_u","email":"online@pita.local","display_name":"Online User","password":"sandipita99"}"#,
                ))
                .unwrap(),
        )
        .await
        .unwrap();
    let cookie = reg
        .headers()
        .get(header::SET_COOKIE)
        .unwrap()
        .to_str()
        .unwrap()
        .split(';')
        .next()
        .unwrap()
        .to_string();

    let fav = app
        .clone()
        .oneshot(
            Request::builder()
                .method("POST")
                .uri(format!("/api/favorites/{}", saved.id))
                .header(header::COOKIE, &cookie)
                .body(Body::empty())
                .unwrap(),
        )
        .await
        .unwrap();
    assert_eq!(fav.status(), StatusCode::OK);

    let lib_res = app
        .oneshot(
            Request::builder()
                .uri("/api/library")
                .header(header::COOKIE, &cookie)
                .body(Body::empty())
                .unwrap(),
        )
        .await
        .unwrap();
    assert_eq!(lib_res.status(), StatusCode::OK);
    let lib: LibraryOverviewResponse =
        serde_json::from_slice(&lib_res.into_body().collect().await.unwrap().to_bytes()).unwrap();
    assert_eq!(lib.favorites.len(), 1);
    assert_eq!(lib.favorites[0].provider, ProviderId::Audius);

    let _ = std::fs::remove_dir_all(&temp_audio_dir);
}
