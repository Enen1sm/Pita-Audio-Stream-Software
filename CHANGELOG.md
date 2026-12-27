# Changelog

Semua perubahan penting pada proyek **Pita** dicatat di dokumen ini. Format mengikuti [Keep a Changelog](https://keepachangelog.com/id-ID/1.1.0/) dan [Conventional Commits](https://www.conventionalcommits.org/).

## [Unreleased]

### Fase 1 — Fondasi Cargo Workspace & Design System
- Mengunci arah visual **Opsi C (*Arsip Kaset Indie*)** di `DESIGN.md` dan `crates/web/styles/tokens.css` (OKLCH *putty*, *deep navy*, jingga kaset, `Schibsted Grotesk` + `Red Hat Mono`).
- Membuat Cargo workspace (`crates/shared`, `crates/server`, `crates/web`) dengan batas modul `auth`, `library`, `player`, dan `storage`.
- Menambahkan migrasi SQLite `0001_initial_schema.sql` beserta model domain bersama, validasi lisensi/atribusi, dan `encode_query_component`.
- Membangun endpoint server `GET /api/health` dan `GET /api/catalog/overview`, serta SPA serving untuk `crates/web/dist`.
- Membangun antarmuka dasar Leptos (Top Nav Bar, Mobile Bottom Nav, Mini Player Dock, Beranda, Pencarian, Koleksi, Album/Artis, Unggah, Masuk) dan memperbaiki temuan audit/critique P1–P3 (kontras border kontrol, target sentuh mobile `44px`, WAI-ARIA tabs, penghapusan jargon teknis di UI, sinkronisasi pencarian, dan penanganan 404).

### Fase 0 — Inisiasi & Perencanaan
- Menambahkan `PRODUCT.md`, `DESIGN.md` (termasuk 3 kandidat arah visual), dan `README.md`.
- Menambahkan dokumentasi perencanaan: `docs/ROADMAP.md`, `docs/DECISIONS.md`, dan `docs/PROGRESS.md`.
- Menambahkan `.gitignore` dan `.env.example`.
