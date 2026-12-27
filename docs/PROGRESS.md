# Progres Pengembangan — Pita

## Fase 0 — Inisiasi, Pemeriksaan Repo, Skill & Perencanaan *(Selesai & Di-merge ke `main`)*
- Dokumen `PRODUCT.md`, `DESIGN.md`, `README.md`, `docs/*`, `CHANGELOG.md`, `.env.example`, `.gitignore`.

## Fase 1 — Fondasi Cargo Workspace & Design System *(Selesai & Di-merge ke `main`)*
- Workspace `crates/shared`, `crates/server`, `crates/web`, migrasi SQLite `0001_initial_schema.sql`, serta sistem desain Opsi C (*Arsip Kaset Indie*).

---

## Fase 2 — Player Inti, HTTP Range Streaming & Media Session API *(Selesai di branch `feat/phase-2-core-player`)*

### Yang Sudah Selesai
- **Domain & Logika Antrean (`crates/shared`):**
  - `crates/shared/src/queue.rs`: `QueueState`, `RepeatMode` (`Off`, `All`, `One`), `PrevStep`, `enqueue`, `insert_next`, `jump_to`, `remove_at`, `clear_upcoming`, `advance_next`, `step_prev` (ulang lagu jika > 3 detik), dan shuffle deterministik tanpa mengulang lagu aktif berturut-turut.
  - Tambahan DTO `TrackDetailResponse` dan `RecordPlayRequest` di `crates/shared/src/model.rs`.
- **Backend Streaming & Demo Seeder (`crates/server`):**
  - `GET /api/tracks/{id}`: detail trek + `stream_url`.
  - `GET /api/tracks/{id}/stream`: streaming audio dengan `ServeFile` mendukung penuh `Range` (`206 Partial Content`, `Accept-Ranges: bytes`, `Content-Range`, dan `416 Range Not Satisfiable`).
  - `POST /api/tracks/{id}/play`: mencatat riwayat pemutaran (`play_history`).
  - `crates/server/src/modules/library/seeder.rs`: generator WAV sintetis internal berlisensi `CC0 1.0` (`PITA_SEED_DEMO=true`) agar pengujian pemutar tidak memakai file berhak cipta.
- **Frontend Player & Media Session (`crates/web`):**
  - `crates/web/src/state/player.rs`: `HtmlAudioElement` persisten lintas rute, event buffering (`loadstart`/`waiting`/`canplay`), pembaruan posisi, pencatatan riwayat putar (> 2 detik), pintasan keyboard (`Spasi`, `←`/`→`, `M`, `Esc`), serta integrasi **Media Session API** penuh di Rust (`.cargo/config.toml` dengan `--cfg=web_sys_unstable_apis`, tanpa JavaScript kustom).
  - `crates/web/src/components/mini_player.rs` & `queue_drawer.rs`: Mini player dengan seek bar, kontrol play/pause/prev/next/shuffle/repeat/volume/mute, badge jumlah antrean, laci antrean dengan atribusi lisensi CC + tautan lisensi, Undo `Kosongkan berikutnya`, dan legenda pintasan.
  - `crates/web/src/pages/home.rs`: tombol `Putar Semua`, tombol putar/jeda per baris, judul lagu dapat diklik untuk memutar, dan tombol `+` tambah ke antrean dengan pengumuman `aria-live`.
- **Verifikasi & Critique:**
  - `cargo fmt --check`, `cargo clippy --all-targets -- -D warnings`, `cargo test` (**10 passed, 0 failed**), `trunk build --offline`, dan `cargo build -p pita-server` lulus.
  - Pengujian browser desktop (`1440×900`) dan mobile (`390×844`) mengonfirmasi streaming audio HTTP `206 Partial Content`, persistensi pemutar lintas rute (`/`, `/cari`, `/koleksi`), seek, kontrol transport, laci antrean, dan `Escape` + pemulihan fokus.
  - Audit `/impeccable critique` Fase 2 oleh subagent penilai independen memberi skor awal `23/40` (`F1–F15`); seluruh temuan P1 (`F1–F6`) dan temuan P2/P3 (`F7–F15`) utama telah diperbaiki di kode dan diverifikasi ulang di browser (kecuali penyesuaian 3 baris CSS terakhir pada `.player-time-mobile` & padding bawah `.queue-drawer` yang hanya diverifikasi lewat build Rust/Trunk).

### Catatan Jujur / Hal yang Masih Terbuka
- Saat perpindahan lagu cepat di browser, browser sesekali membatalkan request `POST /api/tracks/{id}/play` yang sedang berjalan (`net::ERR_ABORTED`), tidak memengaruhi pemutaran audio (berhasil HTTP `204` pada pemutaran normal); di Fase 3/4 dapat ditingkatkan dengan `keepalive` atau antrean telemetry non-blocking.
- Fitur pencarian penuh SQLite, CRUD playlist, lagu favorit, halaman detail album/artis, dan halaman riwayat masuk di **Fase 3**; login Argon2 & unggah audio masuk di **Fase 4**.
