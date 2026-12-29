use axum::body::Body;
use axum::http::{Request, StatusCode, header};
use http_body_util::BodyExt;
use pita_server::AppState;
use pita_server::config::AppConfig;
use pita_server::db::init_pool_and_migrate;
use pita_server::modules::library::seeder::seed_demo_catalog_if_empty;
use pita_server::routes::build_router;
use pita_shared::model::{
    AlbumDetailResponse, ArtistDetailResponse, FavoriteStatusResponse, LibraryOverviewResponse,
    PlaylistDetailResponse, PlaylistSummary, SearchResponse,
};
use tower::ServiceExt;

#[tokio::test]
async fn library_playlists_favorites_and_search_work_end_to_end() {
    let pool = init_pool_and_migrate("sqlite::memory:")
        .await
        .expect("sqlite migration succeeds");

    let temp_audio_dir = std::env::temp_dir().join(format!("pita-lib-{}", uuid::Uuid::new_v4()));
    seed_demo_catalog_if_empty(&pool, &temp_audio_dir)
        .await
        .expect("demo seeder succeeds");

    let config = AppConfig {
        host: "127.0.0.1".to_string(),
        port: 0,
        database_url: "sqlite::memory:".to_string(),
        audio_dir: temp_audio_dir.clone(),
        static_dir: std::path::PathBuf::from("target/nonexistent-dist"),
        cors_origin: "http://127.0.0.1:8080".to_string(),
        max_upload_bytes: 1024,
        seed_demo: true,
        cookie_secure: false,
    };
    let app = build_router(AppState::new(pool, config));

    // Register test listener and extract session cookie
    let reg_res = app
        .clone()
        .oneshot(
            Request::builder()
                .method("POST")
                .uri("/api/auth/register")
                .header(header::CONTENT_TYPE, "application/json")
                .body(Body::from(
                    r#"{"username":"penguji_lib","email":"lib@pita.local","display_name":"Penguji Library","password":"katasandiku1"}"#,
                ))
                .unwrap(),
        )
        .await
        .unwrap();
    assert_eq!(reg_res.status(), StatusCode::CREATED);
    let session_cookie = reg_res
        .headers()
        .get(header::SET_COOKIE)
        .unwrap()
        .to_str()
        .unwrap()
        .split(';')
        .next()
        .unwrap()
        .to_string();

    // Search tracks, albums, artists
    let search_res = app
        .clone()
        .oneshot(
            Request::builder()
                .uri("/api/search?q=Senja")
                .body(Body::empty())
                .unwrap(),
        )
        .await
        .unwrap();
    assert_eq!(search_res.status(), StatusCode::OK);
    let search_bytes = search_res.into_body().collect().await.unwrap().to_bytes();
    let search: SearchResponse = serde_json::from_slice(&search_bytes).unwrap();
    assert_eq!(search.tracks.len(), 1);
    assert_eq!(search.tracks[0].id, "demo-track-01");

    // Album & Artist detail
    let album_res = app
        .clone()
        .oneshot(
            Request::builder()
                .uri("/api/albums/demo-album-01")
                .body(Body::empty())
                .unwrap(),
        )
        .await
        .unwrap();
    assert_eq!(album_res.status(), StatusCode::OK);
    let album_bytes = album_res.into_body().collect().await.unwrap().to_bytes();
    let album: AlbumDetailResponse = serde_json::from_slice(&album_bytes).unwrap();
    assert_eq!(album.tracks.len(), 2);

    let artist_res = app
        .clone()
        .oneshot(
            Request::builder()
                .uri("/api/artists/demo-artist-01")
                .body(Body::empty())
                .unwrap(),
        )
        .await
        .unwrap();
    assert_eq!(artist_res.status(), StatusCode::OK);
    let artist_bytes = artist_res.into_body().collect().await.unwrap().to_bytes();
    let artist: ArtistDetailResponse = serde_json::from_slice(&artist_bytes).unwrap();
    assert_eq!(artist.artist.name, "Gelombang Pita");
    assert_eq!(artist.albums.len(), 1);
    assert_eq!(artist.tracks.len(), 2);

    // Create playlist
    let create_pl_res = app
        .clone()
        .oneshot(
            Request::builder()
                .method("POST")
                .uri("/api/playlists")
                .header(header::COOKIE, &session_cookie)
                .header(header::CONTENT_TYPE, "application/json")
                .body(Body::from(
                    r#"{"title":"Putar Malam","description":"Pilihan tenang","is_public":true}"#,
                ))
                .unwrap(),
        )
        .await
        .unwrap();
    assert_eq!(create_pl_res.status(), StatusCode::CREATED);
    let pl_bytes = create_pl_res
        .into_body()
        .collect()
        .await
        .unwrap()
        .to_bytes();
    let playlist: PlaylistSummary = serde_json::from_slice(&pl_bytes).unwrap();

    // Add 2 tracks and reorder
    for tid in ["demo-track-01", "demo-track-03"] {
        let add_res = app
            .clone()
            .oneshot(
                Request::builder()
                    .method("POST")
                    .uri(format!("/api/playlists/{}/tracks", playlist.id))
                    .header(header::COOKIE, &session_cookie)
                    .header(header::CONTENT_TYPE, "application/json")
                    .body(Body::from(format!(r#"{{"track_id":"{tid}"}}"#)))
                    .unwrap(),
            )
            .await
            .unwrap();
        assert_eq!(add_res.status(), StatusCode::CREATED);
    }

    let reorder_res = app
        .clone()
        .oneshot(
            Request::builder()
                .method("PUT")
                .uri(format!("/api/playlists/{}/tracks/reorder", playlist.id))
                .header(header::COOKIE, &session_cookie)
                .header(header::CONTENT_TYPE, "application/json")
                .body(Body::from(r#"{"from_position":2,"to_position":1}"#))
                .unwrap(),
        )
        .await
        .unwrap();
    assert_eq!(reorder_res.status(), StatusCode::NO_CONTENT);

    let pl_detail_res = app
        .clone()
        .oneshot(
            Request::builder()
                .uri(format!("/api/playlists/{}", playlist.id))
                .body(Body::empty())
                .unwrap(),
        )
        .await
        .unwrap();
    assert_eq!(pl_detail_res.status(), StatusCode::OK);
    let pl_detail_bytes = pl_detail_res
        .into_body()
        .collect()
        .await
        .unwrap()
        .to_bytes();
    let pl_detail: PlaylistDetailResponse = serde_json::from_slice(&pl_detail_bytes).unwrap();
    assert_eq!(pl_detail.tracks.len(), 2);
    assert_eq!(pl_detail.tracks[0].track.id, "demo-track-03");
    assert_eq!(pl_detail.tracks[1].track.id, "demo-track-01");

    // Rename & remove track 1
    let patch_res = app
        .clone()
        .oneshot(
            Request::builder()
                .method("PATCH")
                .uri(format!("/api/playlists/{}", playlist.id))
                .header(header::COOKIE, &session_cookie)
                .header(header::CONTENT_TYPE, "application/json")
                .body(Body::from(
                    r#"{"title":"Putar Malam v2","description":null,"is_public":false}"#,
                ))
                .unwrap(),
        )
        .await
        .unwrap();
    assert_eq!(patch_res.status(), StatusCode::OK);

    let del_track_res = app
        .clone()
        .oneshot(
            Request::builder()
                .method("DELETE")
                .uri(format!("/api/playlists/{}/tracks/1", playlist.id))
                .header(header::COOKIE, &session_cookie)
                .body(Body::empty())
                .unwrap(),
        )
        .await
        .unwrap();
    assert_eq!(del_track_res.status(), StatusCode::NO_CONTENT);

    // Toggle favorite on & off
    let fav_res = app
        .clone()
        .oneshot(
            Request::builder()
                .method("POST")
                .uri("/api/favorites/demo-track-02")
                .header(header::COOKIE, &session_cookie)
                .body(Body::empty())
                .unwrap(),
        )
        .await
        .unwrap();
    assert_eq!(fav_res.status(), StatusCode::OK);
    let fav: FavoriteStatusResponse =
        serde_json::from_slice(&fav_res.into_body().collect().await.unwrap().to_bytes()).unwrap();
    assert!(fav.is_favorite);

    // Library overview contains playlist & favorite
    let lib_res = app
        .clone()
        .oneshot(
            Request::builder()
                .uri("/api/library")
                .header(header::COOKIE, &session_cookie)
                .body(Body::empty())
                .unwrap(),
        )
        .await
        .unwrap();
    assert_eq!(lib_res.status(), StatusCode::OK);
    let lib: LibraryOverviewResponse =
        serde_json::from_slice(&lib_res.into_body().collect().await.unwrap().to_bytes()).unwrap();
    assert_eq!(lib.playlists.len(), 1);
    assert_eq!(lib.playlists[0].title, "Putar Malam v2");
    assert_eq!(lib.playlists[0].track_count, 1);
    assert_eq!(lib.favorites.len(), 1);
    assert_eq!(lib.favorites[0].id, "demo-track-02");

    // Delete playlist
    let del_pl_res = app
        .oneshot(
            Request::builder()
                .method("DELETE")
                .uri(format!("/api/playlists/{}", playlist.id))
                .header(header::COOKIE, &session_cookie)
                .body(Body::empty())
                .unwrap(),
        )
        .await
        .unwrap();
    assert_eq!(del_pl_res.status(), StatusCode::NO_CONTENT);

    let _ = std::fs::remove_dir_all(&temp_audio_dir);
}
