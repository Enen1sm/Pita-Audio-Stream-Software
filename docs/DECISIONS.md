# Catatan Keputusan Arsitektur (ADR) — Pita

## ADR-001: Stack Rust End-to-End & Pilihan Mode Leptos (CSR vs SSR)

- **Status:** **Disetujui pengguna** (27 Des 2026) — Leptos `0.8` CSR via `trunk` + Axum `0.8` + SQLx `0.9.1`.
- **Konteks:** Pita membutuhkan backend HTTP Range streaming, database SQLite, serta frontend PWA dengan HTML + CSS biasa dan pemutar audio persisten lintas rute.
- **Versi Stabil Resmi yang Diverifikasi (crates.io / docs.rs):**
  - `axum`: `0.8.9`
  - `tokio`: `1.55.0`
  - `tower-http`: `0.7.1`
  - `sqlx`: `0.9.1` *(catatan: mensyaratkan Rust toolchain >= 1.94.0; alternatif stabil `0.8.x` jika memakai `tower-sessions-sqlx-store 0.16.0`)*
  - `leptos`: `0.8.23` dan `leptos_router`: `0.8.17`
  - `wasm-bindgen`: `0.2.130` dan `web-sys`: `0.3.107`
  - `gloo-net`: `0.8.0`
  - `trunk` (bundler WASM): `0.22.2`
  - `serde`: `1.0.230`
  - `argon2`: `0.6.0`
  - `lofty` (pembacaan metadata/durasi audio): `0.22.3` *(v0.22.4 tercatat di-yank di crates.io)*
- **Pilihan yang Diusulkan (Leptos CSR via Trunk vs SSR via `leptos_axum`):**
  - **Rekomendasi: Leptos 0.8 CSR (kompilasi WASM via Trunk) + Axum 0.8 sebagai server API, HTTP Range streaming, dan penyaji file statis `dist/` pada produksi.**
  - **Alasan:**
    1. Pita adalah aplikasi audio streaming interaktif (PWA), bukan situs konten statis yang bergantung pada SEO publik.
    2. Pemutaran audio `<audio>`, antrean reaktif, dan Media Session API sepenuhnya berjalan di sisi klien; CSR menghindari risiko *hydration mismatch* dan kerumitan dual-compile server/client saat mengembangkan komponen player.
    3. Aplikasi dapat dijalankan dengan satu server Axum di produksi yang menyajikan REST/Range API sekaligus hasil build statis Trunk, dan mendukung pola *App Shell* PWA secara alami.
  - **Alternatif:** `leptos_axum` SSR (`cargo-leptos`) — unggul untuk SEO dan First Contentful Paint halaman publik, namun lebih kompleks pada pipeline build, membutuhkan kompilasi ganda serta pemisahan ketat kode server-only vs client-only di setiap komponen.

---

## ADR-002: Kebijakan JavaScript Minimal & Aktivasi Media Session API via `web-sys`

- **Status:** Ditetapkan dan diverifikasi di Fase 2
- **Aturan:** Seluruh logika UI, pemutar audio (`HtmlAudioElement`), dan **Media Session API** (`MediaSession`, `MediaMetadata`, `MediaPositionState`, `MediaSessionAction`, `MediaSessionActionDetails`, `MediaSessionPlaybackState`) ditulis 100% dalam Rust menggunakan `web-sys` `0.3.108` dengan flag `--cfg=web_sys_unstable_apis` di `.cargo/config.toml` — **nol baris JavaScript kustom tambahan** diperlukan di Fase 2.
- **Kandidat JavaScript di fase mendatang:** Hanya `sw.js` (Service Worker PWA) pada Fase 5 karena berjalan di Worker context terpisah di luar modul WASM utama.

---

## ADR-003: Streaming Audio dengan HTTP Range Request & Penyimpanan Terpisah

- **Status:** Direncanakan
- **Keputusan:** File audio disimpan di direktori lokal terkonfigurasi (`PITA_AUDIO_DIR`) menggunakan ID acak/UUID (bukan nama file asli pengguna untuk mencegah *path traversal*). Endpoint streaming menggunakan dukungan HTTP `Range` (`tower-http` `ServeFile` atau handler streaming Range kustom dengan otorisasi) agar seek audio panjang instan dan tidak mengunduh seluruh file terlebih dahulu.

---

## ADR-004: Kepatuhan Konten & Atribusi Lisensi

- **Status:** Ditetapkan sebagai aturan mutlak
- **Keputusan:** Pita tidak akan pernah mengimplementasikan *scraper* atau pengunduh dari Spotify, YouTube, atau layanan komersial lainnya. Skema tabel `tracks` sejak migrasi pertama mewajibkan kolom `source_type` (`user_upload` | `creative_commons`), `license_name`, `license_url`, dan `attribution_text`.

---

## ADR-005: `DESIGN.md` sebagai Sumber Kebenaran Tunggal Desain

- **Status:** Ditetapkan
- **Keputusan:** Semua token warna (OKLCH), skala tipografi, jarak, aturan aksesibilitas, dan resolusi perbedaan antara `impeccable` dan `hallmark` merujuk ke `DESIGN.md`.

---

## ADR-006: Sesi Cookie `HttpOnly` & Validasi Audio `lofty` Tanpa JavaScript Tambahan

- **Status:** Diimplementasikan di Fase 4
- **Keputusan:**
  - Autentikasi menggunakan Argon2id (`argon2 0.6.0` di `spawn_blocking`) dengan token sesi opak 256-bit acak (`Uuid::new_v4` ganda) yang disimpan di tabel SQLite `sessions` dan dikirim melalui cookie `HttpOnly; SameSite=Lax` (`PITA_COOKIE_SECURE=true` untuk HTTPS).
  - Kedaluwarsa sesi dievaluasi langsung oleh SQLite (`strftime('%Y-%m-%dT%H:%M:%SZ', 'now', '+14 days')`) tanpa ketergantungan crate waktu tambahan.
  - Unggahan audio di frontend dikirim menggunakan `web_sys::FormData` dan `gloo_net::http::Request::body` — tetap **100% Rust tanpa JavaScript kustom**.
  - Validasi format dan ekstraksi durasi audio dijalankan di `spawn_blocking` menggunakan `lofty`, dengan pembersihan file sementara otomatis apabila validasi atau penyimpanan database gagal.

---

## ADR-007: Trait `MusicProvider` & Integrasi Streaming Online Multi-Sumber

- **Status:** Diimplementasikan di branch `feat/online-streaming`
- **Keputusan:**
  - Menggunakan trait dyn-compatible `MusicProvider` di `crates/server/src/modules/providers/` dengan `tokio::task::JoinSet` dan `reqwest 0.13` (`rustls`).
  - Memperluas tabel `tracks` (migrasi `0002_online_sources.sql`) beserta `track_sources` dan `provider_search_cache` agar playlist, favorit, dan riwayat dapat memuat lagu dari seluruh 5 sumber tanpa merombak relasi database.
  - YouTube hanya dipanggil saat submit eksplisit (`include_youtube=true`) dengan cache 24 jam dan panel IFrame resmi terlihat minimal `200×200px` sesuai ToS.
