use axum::body::Body;
use axum::http::{Request, StatusCode};
use http_body_util::BodyExt;
use pita_server::AppState;
use pita_server::config::AppConfig;
use pita_server::db::init_pool_and_migrate;
use pita_server::routes::build_router;
use pita_shared::model::{CatalogOverviewResponse, HealthResponse};
use tower::ServiceExt;

#[tokio::test]
async fn health_and_empty_catalog_respond_ok() {
    let pool = init_pool_and_migrate("sqlite::memory:")
        .await
        .expect("in-memory sqlite migration succeeds");

    let config = AppConfig {
        host: "127.0.0.1".to_string(),
        port: 0,
        database_url: "sqlite::memory:".to_string(),
        audio_dir: std::path::PathBuf::from("target/test-audio"),
        static_dir: std::path::PathBuf::from("target/nonexistent-dist"),
        cors_origin: "http://127.0.0.1:8080".to_string(),
        max_upload_bytes: 1024,
        seed_demo: false,
        cookie_secure: false,
    };

    let app = build_router(AppState::new(pool, config));

    let health_res = app
        .clone()
        .oneshot(
            Request::builder()
                .uri("/api/health")
                .body(Body::empty())
                .unwrap(),
        )
        .await
        .unwrap();
    assert_eq!(health_res.status(), StatusCode::OK);
    let body = health_res.into_body().collect().await.unwrap().to_bytes();
    let health: HealthResponse = serde_json::from_slice(&body).unwrap();
    assert_eq!(health.status, "ok");
    assert_eq!(health.app_name, "Pita");
    assert_eq!(health.track_count, 0);

    let catalog_res = app
        .oneshot(
            Request::builder()
                .uri("/api/catalog/overview")
                .body(Body::empty())
                .unwrap(),
        )
        .await
        .unwrap();
    assert_eq!(catalog_res.status(), StatusCode::OK);
    let cat_body = catalog_res.into_body().collect().await.unwrap().to_bytes();
    let catalog: CatalogOverviewResponse = serde_json::from_slice(&cat_body).unwrap();
    assert!(catalog.tracks.is_empty());
    assert!(catalog.albums.is_empty());
}
