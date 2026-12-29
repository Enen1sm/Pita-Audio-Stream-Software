use axum::body::Body;
use axum::http::{Request, StatusCode, header};
use http_body_util::BodyExt;
use pita_server::AppState;
use pita_server::config::AppConfig;
use pita_server::db::init_pool_and_migrate;
use pita_server::modules::library::seeder::seed_demo_catalog_if_empty;
use pita_server::routes::build_router;
use pita_shared::model::{CatalogOverviewResponse, TrackDetailResponse};
use tower::ServiceExt;

#[tokio::test]
async fn streams_audio_with_http_range_and_records_history() {
    let pool = init_pool_and_migrate("sqlite::memory:")
        .await
        .expect("sqlite migration succeeds");

    let temp_audio_dir = std::env::temp_dir().join(format!("pita-test-{}", uuid::Uuid::new_v4()));
    let seeded = seed_demo_catalog_if_empty(&pool, &temp_audio_dir)
        .await
        .expect("demo seeder succeeds");
    assert!(seeded);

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
    let app = build_router(AppState::new(pool.clone(), config));

    let overview_res = app
        .clone()
        .oneshot(
            Request::builder()
                .uri("/api/catalog/overview")
                .body(Body::empty())
                .unwrap(),
        )
        .await
        .unwrap();
    assert_eq!(overview_res.status(), StatusCode::OK);
    let overview_bytes = overview_res.into_body().collect().await.unwrap().to_bytes();
    let overview: CatalogOverviewResponse = serde_json::from_slice(&overview_bytes).unwrap();
    assert_eq!(overview.tracks.len(), 3);

    let track_id = &overview.tracks[0].id;
    let detail_res = app
        .clone()
        .oneshot(
            Request::builder()
                .uri(format!("/api/tracks/{track_id}"))
                .body(Body::empty())
                .unwrap(),
        )
        .await
        .unwrap();
    assert_eq!(detail_res.status(), StatusCode::OK);
    let detail_bytes = detail_res.into_body().collect().await.unwrap().to_bytes();
    let detail: TrackDetailResponse = serde_json::from_slice(&detail_bytes).unwrap();
    assert_eq!(detail.stream_url, format!("/api/tracks/{track_id}/stream"));

    // Full request (200 OK + Accept-Ranges)
    let full_res = app
        .clone()
        .oneshot(
            Request::builder()
                .uri(&detail.stream_url)
                .body(Body::empty())
                .unwrap(),
        )
        .await
        .unwrap();
    assert_eq!(full_res.status(), StatusCode::OK);
    assert_eq!(
        full_res.headers().get(header::ACCEPT_RANGES).unwrap(),
        "bytes"
    );
    assert_eq!(
        full_res.headers().get(header::CONTENT_TYPE).unwrap(),
        "audio/wav"
    );
    let full_bytes = full_res.into_body().collect().await.unwrap().to_bytes();
    assert!(full_bytes.starts_with(b"RIFF"));

    // Partial Range request (206 Partial Content) for middle seek
    let range_res = app
        .clone()
        .oneshot(
            Request::builder()
                .uri(&detail.stream_url)
                .header(header::RANGE, "bytes=100-199")
                .body(Body::empty())
                .unwrap(),
        )
        .await
        .unwrap();
    assert_eq!(range_res.status(), StatusCode::PARTIAL_CONTENT);
    let content_range = range_res
        .headers()
        .get(header::CONTENT_RANGE)
        .unwrap()
        .to_str()
        .unwrap()
        .to_string();
    assert!(content_range.starts_with("bytes 100-199/"));
    let slice_bytes = range_res.into_body().collect().await.unwrap().to_bytes();
    assert_eq!(slice_bytes.len(), 100);
    assert_eq!(&slice_bytes[..], &full_bytes[100..200]);

    // Invalid out-of-bounds range -> 416
    let bad_range = app
        .clone()
        .oneshot(
            Request::builder()
                .uri(&detail.stream_url)
                .header(header::RANGE, "bytes=99999999-")
                .body(Body::empty())
                .unwrap(),
        )
        .await
        .unwrap();
    assert_eq!(bad_range.status(), StatusCode::RANGE_NOT_SATISFIABLE);

    // Record play history
    let play_res = app
        .clone()
        .oneshot(
            Request::builder()
                .method("POST")
                .uri(format!("/api/tracks/{track_id}/play"))
                .header(header::CONTENT_TYPE, "application/json")
                .body(Body::from(r#"{"played_ms":4200}"#))
                .unwrap(),
        )
        .await
        .unwrap();
    assert_eq!(play_res.status(), StatusCode::NO_CONTENT);

    let (history_count,): (i64,) = sqlx::query_as("SELECT COUNT(*) FROM play_history")
        .fetch_one(&pool)
        .await
        .unwrap();
    assert_eq!(history_count, 1);

    // Missing track -> 404
    let missing_res = app
        .oneshot(
            Request::builder()
                .uri("/api/tracks/does-not-exist/stream")
                .body(Body::empty())
                .unwrap(),
        )
        .await
        .unwrap();
    assert_eq!(missing_res.status(), StatusCode::NOT_FOUND);

    let _ = std::fs::remove_dir_all(&temp_audio_dir);
}
