# Progres Pengembangan — Pita

## Fase 0 — Inisiasi, Pemeriksaan Repo, Skill & Perencanaan *(Selesai & Di-merge ke `main`)*
- Clone & pemeriksaan repositori `https://github.com/Enen1sm/Pita-Audio-Stream-Software`.
- Pembacaan skill `impeccable` (v4.13.20) dan `hallmark` (v2.0.0) serta verifikasi versi stabil crate Rust.
- Penulisan `PRODUCT.md`, `DESIGN.md` (3 arah visual), `README.md`, `docs/ROADMAP.md`, `docs/DECISIONS.md`, `docs/PROGRESS.md`, `CHANGELOG.md`, `.env.example`, dan `.gitignore`.
- Persetujuan pengguna: **Opsi C (*Arsip Kaset Indie*)**, **Leptos 0.8 CSR (`trunk`) + Axum 0.8 + SQLx 0.9.1**, serta izin pemasangan toolchain Rust.

---

## Fase 1 — Fondasi Cargo Workspace & Design System *(Selesai di branch `feat/phase-1-workspace-design-system`)*

### Yang Sudah Selesai
- **Toolchain & Workspace Rust:**
  - Terpasang `rustc 1.101.0`, `cargo 1.101.0`, `clippy`, `rustfmt`, target `wasm32-unknown-unknown`, `trunk 0.22.2`, dan `wasm-bindgen-cli 0.2.131`.
  - Cargo workspace aktif: `crates/shared` (`pita-shared`), `crates/server` (`pita-server`), dan `crates/web` (`pita-web`).
- **Database & Backend Awal (`crates/server`):**
  - Migrasi SQLite `0001_initial_schema.sql` (`users`, `sessions`, `artists`, `albums`, `tracks`, `playlists`, `playlist_tracks`, `favorites`, `play_history`) dengan kolom wajib `source_type`, `license_name`, `license_url`, dan `attribution_text`.
  - Batas modul terpisah: `modules::auth`, `modules::library`, `modules::player`, `modules::storage`.
  - Endpoint `GET /api/health` dan `GET /api/catalog/overview`, plus penyajian SPA static `crates/web/dist`.
- **Design System & Antarmuka Awal (`crates/web` + `DESIGN.md`):**
  - Mengunci **Opsi C (*Arsip Kaset Indie*)** di `DESIGN.md` dan `crates/web/styles/tokens.css` (OKLCH *putty* + *deep navy* + jingga kaset, `Schibsted Grotesk` + `Red Hat Mono` `tabular-nums`).
  - `base.css` & `app.css`: `overflow-x: clip`, `:focus-visible` instan, `prefers-reduced-motion`, skip link, top nav desktop, mobile bottom nav, mini player dock persisten, serta state loading/empty/error.
  - Perutean SPA Leptos: `/`, `/cari`, `/koleksi`, `/album/:id`, `/artis/:id`, `/unggah`, `/masuk`, dan fallback 404.
- **Verifikasi & Audit Kualitas:**
  - `cargo fmt --check`, `cargo clippy --all-targets -- -D warnings`, `cargo test` (`6 passed`, `0 failed`), `trunk build --offline`, dan `cargo build -p pita-server` lulus setelah edit terakhir.
  - Verifikasi browser pada `1440×900`, `840×900`, dan `390×844` berjalan pada build Fase 1 (sebelum batch perbaikan critique terakhir).
  - Audit `/impeccable critique` (subagent `flash`) memberikan skor awal `21/40` dan menghasilkan temuan F1–F15; seluruh temuan P1–P3 utama telah diperbaiki di kode (kontras border kontrol `>= 3:1` lewat `--color-border-control`, tinggi input mobile `44px`, penghapusan jargon teknis/roadmap dari UI pendengar, percent-encoding + sinkronisasi quick search, WAI-ARIA `tablist`/`tabpanel` dengan navigasi panah keyboard, perbaikan bingkai ganda `.sleeve-item`, penambahan field file audio & mode Daftar Akun, serta tautan kembali pada 404).

### Yang Belum / Catatan Jujur
- Setelah perbaikan batch critique terakhir (`F1–F15`), verifikasi ulang di browser terblokir karena koneksi webview/DevTools Chrome terputus; pengujian visual build hasil perbaikan critique belum dijalankan ulang di browser.
- Pemutar `<audio>`, HTTP Range streaming (`206 Partial Content`), Media Session API, pencarian SQLite penuh, playlist CRUD, autentikasi Argon2, dan unggah file audio masuk di Fase 2–4 sesuai roadmap.
