use axum::body::Body;
use axum::http::{Request, StatusCode, header};
use http_body_util::BodyExt;
use pita_server::AppState;
use pita_server::config::AppConfig;
use pita_server::db::init_pool_and_migrate;
use pita_server::modules::library::seeder::generate_synthetic_wav;
use pita_server::routes::build_router;
use pita_shared::model::{AuthSessionResponse, PlaylistSummary, UploadTrackResponse};
use tower::ServiceExt;

fn extract_cookie_pair(res: &axum::response::Response) -> String {
    res.headers()
        .get(header::SET_COOKIE)
        .expect("expected Set-Cookie header")
        .to_str()
        .unwrap()
        .split(';')
        .next()
        .unwrap()
        .to_string()
}

fn build_multipart_body(
    boundary: &str,
    fields: &[(&str, &str)],
    file_field: (&str, &str, &str, &[u8]),
) -> Vec<u8> {
    let mut body = Vec::new();
    for (name, val) in fields {
        body.extend_from_slice(format!("--{boundary}\r\n").as_bytes());
        body.extend_from_slice(
            format!("Content-Disposition: form-data; name=\"{name}\"\r\n\r\n").as_bytes(),
        );
        body.extend_from_slice(val.as_bytes());
        body.extend_from_slice(b"\r\n");
    }

    let (field_name, filename, content_type, data) = file_field;
    body.extend_from_slice(format!("--{boundary}\r\n").as_bytes());
    body.extend_from_slice(
        format!(
            "Content-Disposition: form-data; name=\"{field_name}\"; filename=\"{filename}\"\r\n"
        )
        .as_bytes(),
    );
    body.extend_from_slice(format!("Content-Type: {content_type}\r\n\r\n").as_bytes());
    body.extend_from_slice(data);
    body.extend_from_slice(b"\r\n");
    body.extend_from_slice(format!("--{boundary}--\r\n").as_bytes());
    body
}

#[tokio::test]
async fn auth_session_isolation_and_audio_upload_work_end_to_end() {
    let pool = init_pool_and_migrate("sqlite::memory:")
        .await
        .expect("sqlite migration succeeds");

    let temp_audio_dir = std::env::temp_dir().join(format!("pita-auth-{}", uuid::Uuid::new_v4()));
    let config = AppConfig {
        host: "127.0.0.1".to_string(),
        port: 0,
        database_url: "sqlite::memory:".to_string(),
        audio_dir: temp_audio_dir.clone(),
        static_dir: std::path::PathBuf::from("target/nonexistent-dist"),
        cors_origin: "http://127.0.0.1:8080".to_string(),
        max_upload_bytes: 512_000,
        seed_demo: false,
        cookie_secure: false,
    };
    let app = build_router(AppState::new(pool, config));

    // Unauthenticated library & upload must fail with 401
    let unauth_lib = app
        .clone()
        .oneshot(
            Request::builder()
                .uri("/api/library")
                .body(Body::empty())
                .unwrap(),
        )
        .await
        .unwrap();
    assert_eq!(unauth_lib.status(), StatusCode::UNAUTHORIZED);

    let unauth_me = app
        .clone()
        .oneshot(
            Request::builder()
                .uri("/api/auth/me")
                .body(Body::empty())
                .unwrap(),
        )
        .await
        .unwrap();
    assert_eq!(unauth_me.status(), StatusCode::OK);
    let me_guest: AuthSessionResponse =
        serde_json::from_slice(&unauth_me.into_body().collect().await.unwrap().to_bytes()).unwrap();
    assert!(!me_guest.authenticated);
    assert!(me_guest.user.is_none());

    // Register user A
    let reg_a = app
        .clone()
        .oneshot(
            Request::builder()
                .method("POST")
                .uri("/api/auth/register")
                .header(header::CONTENT_TYPE, "application/json")
                .body(Body::from(
                    r#"{"username":"senja_a","email":"senja@pita.local","display_name":"Senja A","password":"sandiaman123"}"#,
                ))
                .unwrap(),
        )
        .await
        .unwrap();
    assert_eq!(reg_a.status(), StatusCode::CREATED);
    let cookie_a = extract_cookie_pair(&reg_a);

    // Duplicate registration returns 409 Conflict
    let dup_a = app
        .clone()
        .oneshot(
            Request::builder()
                .method("POST")
                .uri("/api/auth/register")
                .header(header::CONTENT_TYPE, "application/json")
                .body(Body::from(
                    r#"{"username":"senja_a","email":"lain@pita.local","display_name":"Duplikat","password":"sandiaman123"}"#,
                ))
                .unwrap(),
        )
        .await
        .unwrap();
    assert_eq!(dup_a.status(), StatusCode::CONFLICT);

    // Authenticated /api/auth/me returns user A
    let me_a = app
        .clone()
        .oneshot(
            Request::builder()
                .uri("/api/auth/me")
                .header(header::COOKIE, &cookie_a)
                .body(Body::empty())
                .unwrap(),
        )
        .await
        .unwrap();
    let me_a_json: AuthSessionResponse =
        serde_json::from_slice(&me_a.into_body().collect().await.unwrap().to_bytes()).unwrap();
    assert!(me_a_json.authenticated);
    assert_eq!(me_a_json.user.unwrap().username, "senja_a");

    // User A creates private playlist; User B cannot see or mutate it
    let pl_a_res = app
        .clone()
        .oneshot(
            Request::builder()
                .method("POST")
                .uri("/api/playlists")
                .header(header::COOKIE, &cookie_a)
                .header(header::CONTENT_TYPE, "application/json")
                .body(Body::from(
                    r#"{"title":"Rahasia Senja","description":null,"is_public":false}"#,
                ))
                .unwrap(),
        )
        .await
        .unwrap();
    assert_eq!(pl_a_res.status(), StatusCode::CREATED);
    let pl_a: PlaylistSummary =
        serde_json::from_slice(&pl_a_res.into_body().collect().await.unwrap().to_bytes()).unwrap();

    // Register user B
    let reg_b = app
        .clone()
        .oneshot(
            Request::builder()
                .method("POST")
                .uri("/api/auth/register")
                .header(header::CONTENT_TYPE, "application/json")
                .body(Body::from(
                    r#"{"username":"fajar_b","email":"fajar@pita.local","display_name":"Fajar B","password":"sandiaman456"}"#,
                ))
                .unwrap(),
        )
        .await
        .unwrap();
    assert_eq!(reg_b.status(), StatusCode::CREATED);
    let cookie_b = extract_cookie_pair(&reg_b);

    let b_reads_a_pl = app
        .clone()
        .oneshot(
            Request::builder()
                .uri(format!("/api/playlists/{}", pl_a.id))
                .header(header::COOKIE, &cookie_b)
                .body(Body::empty())
                .unwrap(),
        )
        .await
        .unwrap();
    assert_eq!(b_reads_a_pl.status(), StatusCode::NOT_FOUND);

    // Reject corrupted non-audio upload
    let boundary = "----PitaTestBoundary123";
    let bad_body = build_multipart_body(
        boundary,
        &[
            ("title", "Bukan Audio"),
            ("artist_name", "Penguji"),
            ("source_type", "user_upload"),
            ("license_name", "Hak Milik Pribadi"),
            ("attribution_text", "Milik pribadi"),
        ],
        ("file", "palsu.wav", "audio/wav", b"not actually a wav file"),
    );
    let bad_upload = app
        .clone()
        .oneshot(
            Request::builder()
                .method("POST")
                .uri("/api/tracks/upload")
                .header(header::COOKIE, &cookie_a)
                .header(
                    header::CONTENT_TYPE,
                    format!("multipart/form-data; boundary={boundary}"),
                )
                .body(Body::from(bad_body))
                .unwrap(),
        )
        .await
        .unwrap();
    assert_eq!(bad_upload.status(), StatusCode::BAD_REQUEST);

    // Valid synthetic WAV upload with CC attribution
    let wav_bytes = generate_synthetic_wav(3, [220.0, 277.18, 329.63]);
    let good_body = build_multipart_body(
        boundary,
        &[
            ("title", "Rekaman Pita Malam"),
            ("artist_name", "Studio Pita"),
            ("album_title", "Arsip 2026"),
            ("release_year", "2026"),
            ("source_type", "creative_commons"),
            ("license_name", "CC BY 4.0"),
            (
                "license_url",
                "https://creativecommons.org/licenses/by/4.0/",
            ),
            ("attribution_text", "Studio Pita (CC BY 4.0)"),
        ],
        ("file", "rekaman.wav", "audio/wav", &wav_bytes),
    );
    let good_upload = app
        .clone()
        .oneshot(
            Request::builder()
                .method("POST")
                .uri("/api/tracks/upload")
                .header(header::COOKIE, &cookie_a)
                .header(
                    header::CONTENT_TYPE,
                    format!("multipart/form-data; boundary={boundary}"),
                )
                .body(Body::from(good_body))
                .unwrap(),
        )
        .await
        .unwrap();
    assert_eq!(good_upload.status(), StatusCode::CREATED);
    let uploaded: UploadTrackResponse =
        serde_json::from_slice(&good_upload.into_body().collect().await.unwrap().to_bytes())
            .unwrap();
    assert_eq!(uploaded.track.title, "Rekaman Pita Malam");
    assert!(uploaded.track.duration_ms >= 2900);

    // Uploaded track streams cleanly with HTTP 206 Partial Content
    let stream_res = app
        .clone()
        .oneshot(
            Request::builder()
                .uri(&uploaded.stream_url)
                .header(header::RANGE, "bytes=0-63")
                .body(Body::empty())
                .unwrap(),
        )
        .await
        .unwrap();
    assert_eq!(stream_res.status(), StatusCode::PARTIAL_CONTENT);

    // User B cannot delete User A's track
    let b_del_a = app
        .clone()
        .oneshot(
            Request::builder()
                .method("DELETE")
                .uri(format!("/api/tracks/{}", uploaded.track.id))
                .header(header::COOKIE, &cookie_b)
                .body(Body::empty())
                .unwrap(),
        )
        .await
        .unwrap();
    assert_eq!(b_del_a.status(), StatusCode::FORBIDDEN);

    // Logout user A invalidates session cookie
    let logout_res = app
        .clone()
        .oneshot(
            Request::builder()
                .method("POST")
                .uri("/api/auth/logout")
                .header(header::COOKIE, &cookie_a)
                .body(Body::empty())
                .unwrap(),
        )
        .await
        .unwrap();
    assert_eq!(logout_res.status(), StatusCode::NO_CONTENT);

    let after_logout_lib = app
        .clone()
        .oneshot(
            Request::builder()
                .uri("/api/library")
                .header(header::COOKIE, &cookie_a)
                .body(Body::empty())
                .unwrap(),
        )
        .await
        .unwrap();
    assert_eq!(after_logout_lib.status(), StatusCode::UNAUTHORIZED);

    // Login again with email + password succeeds
    let login_res = app
        .oneshot(
            Request::builder()
                .method("POST")
                .uri("/api/auth/login")
                .header(header::CONTENT_TYPE, "application/json")
                .body(Body::from(
                    r#"{"identifier":"senja@pita.local","password":"sandiaman123"}"#,
                ))
                .unwrap(),
        )
        .await
        .unwrap();
    assert_eq!(login_res.status(), StatusCode::OK);

    let _ = std::fs::remove_dir_all(&temp_audio_dir);
}
