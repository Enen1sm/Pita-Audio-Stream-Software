# Pita — Software Audio Streaming

**Pita** adalah aplikasi web (PWA) audio streaming berbasis Rust dengan pengalaman inti setara layanan musik modern (pemutaran berkesinambungan dengan mini player, antrean, pencarian, pustaka, playlist, favorit, riwayat putar, unggah audio, dan kontrol Media Session), dibangun di atas identitas visual sendiri serta kepatuhan konten legal (file milik pengguna dan musik berlisensi Creative Commons).

> **Status saat ini:** Fase 4 selesai di branch `feat/phase-4-auth-upload` (Autentikasi Argon2id + cookie sesi `HttpOnly`, isolasi koleksi per akun, dan unggah audio multipart dengan validasi `lofty` serta atribusi lisensi CC). Menunggu persetujuan untuk merge ke `main` dan masuk ke Fase 5 (Polish, PWA, Aksesibilitas & Deploy).

## Menjalankan Secara Lokal (Pengembangan)

1. Salin `.env.example` menjadi `.env` (atur `PITA_SEED_DEMO=true` bila ingin mengisi 3 lagu uji sintetis CC0 1.0 saat database kosong):
   ```bash
   cp .env.example .env
   ```
2. Bangun frontend WebAssembly (PWA) dengan Trunk:
   ```bash
   cd crates/web && trunk build
   ```
3. Jalankan backend Axum dari root repositori:
   ```bash
   cargo run -p pita-server
   ```
4. Buka `http://127.0.0.1:3000` di browser.

## Arsitektur Workspace

```text
Pita-Audio-Stream-Software/
├── crates/
│   ├── shared/   # DTO, tipe domain (Track, Album, Artist, Playlist, LicenseAttribution), validasi
│   ├── server/   # Axum + Tokio API, HTTP Range audio streaming, SQLite via SQLx, auth & upload
│   └── web/      # Leptos (CSR WASM / PWA), HTML + CSS berbasis DESIGN.md, Media Session
├── docs/
│   ├── ROADMAP.md
│   ├── DECISIONS.md
│   ├── PROGRESS.md
│   └── features/ # Rencana fitur unik (ditulis & disetujui sebelum implementasi)
├── PRODUCT.md
├── DESIGN.md
└── CHANGELOG.md
```

## Prinsip Konten Audio

- Pita **hanya** memutar dan menyimpan file audio milik pengguna atau musik berlisensi bebas (Creative Commons / domain publik).
- Tidak ada fitur pengunduhan atau *ripping* dari Spotify, YouTube, atau layanan pihak ketiga mana pun.
- Setiap lagu wajib menyimpan metadata atribusi lisensi (`license_name`, `license_url`, `attribution_text`).

## Dokumentasi Utama

- [PRODUCT.md](PRODUCT.md) — Tujuan produk, pengguna, cakupan MVP, dan prinsip produk.
- [DESIGN.md](DESIGN.md) — Satu-satunya sumber kebenaran desain (anti-slop, token OKLCH, aksesibilitas, 3 kandidat arah visual).
- [docs/ROADMAP.md](docs/ROADMAP.md) — Peta jalan Fase 0–5 dan arsitektur modular.
- [docs/DECISIONS.md](docs/DECISIONS.md) — Catatan keputusan arsitektur (ADR) dan versi library resmi.
- [docs/PROGRESS.md](docs/PROGRESS.md) — Log kemajuan per fase dan daftar blocker/verifikasi.
- [CHANGELOG.md](CHANGELOG.md) — Catatan perubahan per rilis/fase.
