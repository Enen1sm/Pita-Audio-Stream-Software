# Peta Jalan Pengembangan (Roadmap) — Pita

## Arsitektur Modular

Seluruh kode akan diorganisasi dalam Cargo workspace dengan batas modul yang jelas agar fitur unik di masa depan dapat ditambahkan melalui `docs/features/` tanpa merusak modul inti:

- `crates/shared`: Model domain, DTO API (`Track`, `Album`, `Artist`, `Playlist`, `QueueItem`, `LicenseAttribution`, `UserProfile`), validasi metadata, tanpa ketergantungan I/O.
- `crates/server`:
  - `auth`: Registrasi, login, hashing password Argon2, manajemen sesi cookie `HttpOnly`.
  - `storage`: Penyimpanan file audio aman (nama file terhash/UUID, validasi ekstensi/MIME, pembacaan metadata & durasi via `lofty`), terpisah dari logika HTTP agar mudah diganti ke object storage di masa depan.
  - `library`: CRUD track, album, artis, playlist, favorit, riwayat putar, pencarian SQLite (`FTS5` atau query terindeks).
  - `streaming`: Endpoint audio dengan dukungan penuh HTTP `Range` (`206 Partial Content`, `Accept-Ranges: bytes`, `Content-Range`, `ETag`).
- `crates/web` (Leptos PWA):
  - `player`: State global pemutar (`AudioEngine`, antrean, shuffle, repeat, volume, posisi seek), komponen mini player persisten, integrasi Media Session API.
  - `library`: Halaman Beranda, Pencarian, Album, Artis, Library, Playlist, Favorit, Riwayat Putar.
  - `auth` & `upload`: Halaman masuk/daftar, formulir unggah audio dan atribusi lisensi CC.
  - `design-system`: Token CSS dari `DESIGN.md`, komponen atomik yang konsisten.

---

## Rencana Fase

### Fase 0 — Inisiasi, Desain & Perencanaan *(Saat ini)*
- [x] Clone & inspeksi repositori GitHub.
- [x] Periksa ketersediaan dan baca dokumen skill `impeccable` & `hallmark`.
- [x] Verifikasi versi stabil terbaru pustaka Rust resmi di crates.io / docs.rs.
- [x] Tulis `PRODUCT.md`, `DESIGN.md` (termasuk 3 arah visual), `README.md`, `docs/ROADMAP.md`, `docs/DECISIONS.md`, `docs/PROGRESS.md`, `CHANGELOG.md`, `.env.example`, `.gitignore`.
- [x] **Persetujuan pengguna:** Pilihan arah visual (**Opsi C**), persetujuan stack Rust & versi crate, serta izin pemasangan toolchain Rust lokal.

### Fase 1 — Fondasi Cargo Workspace & Design System *(Selesai, menunggu review & merge)*
- [x] Persiapkan toolchain Rust (`rustup`, `rustc`, `cargo`, target `wasm32-unknown-unknown`, `trunk`).
- [x] Inisiasi Cargo workspace (`crates/shared`, `crates/server`, `crates/web`).
- [x] Konfigurasi SQLx + SQLite migrasi awal (skema tabel `users`, `sessions`, `artists`, `albums`, `tracks`, `playlists`, `playlist_tracks`, `favorites`, `play_history`).
- [x] Implementasi fondasi CSS dari `DESIGN.md` (`tokens.css`, `base.css`, layout shell responsif, routing dasar, navigasi keyboard, empty/loading/error states).
- [x] Verifikasi: `cargo fmt --check`, `cargo clippy --all-targets -- -D warnings`, `cargo test`, build Trunk WASM, uji browser mobile & desktop, `/impeccable audit` & `/impeccable critique` (catatan: verifikasi ulang browser pasca-perbaikan critique terakhir tertunda karena sesi browser terputus).

### Fase 2 — Player Inti & Streaming HTTP Range *(Selesai, menunggu review & merge)*
- [x] Endpoint streaming audio di `crates/server` dengan HTTP Range (`206 Partial Content`) untuk seek mulus di file audio besar/panjang.
- [x] Seeder/dukungan audio sampel berlisensi bebas (CC0 1.0 sintetis internal via `PITA_SEED_DEMO=true`) lengkap dengan atribusi untuk pengujian.
- [x] State global player di `crates/web` (play/pause, next/prev, seek akurat, volume/mute, shuffle, repeat off/all/one, manajemen antrean).
- [x] Mini player persisten yang tidak pernah menghentikan audio saat berpindah rute.
- [x] Integrasi Media Session API (judul, artis, album, posisi, handler play/pause/next/prev/seekto dari lock screen & tombol media).
- [x] Verifikasi penuh + uji browser mobile & desktop + critique UI & perbaikan.

### Fase 3 — Library, Playlist, & Pencarian *(Selesai, menunggu review & merge)*
- [x] Halaman Beranda, Pencarian instan (track, album, artis, playlist), Halaman Album, Halaman Artis, dan Halaman Playlist.
- [x] CRUD Playlist (buat, ubah nama/deskripsi/visibilitas, tambah/hapus/urutkan lagu).
- [x] Lagu Favorit dan Riwayat Putar (mencatat pemutaran nyata setelah > 2 detik + bersihkan riwayat).
- [x] Tampilan atribusi lisensi CC setiap lagu pada daftar lagu dan antrean pemutar.
- [x] Verifikasi penuh + uji browser mobile & desktop + critique UI & perbaikan.

### Fase 4 — Autentikasi & Unggah Audio *(Selesai, menunggu review & merge)*
- [x] Registrasi & Login pengguna (Argon2id + sesi cookie `HttpOnly` di SQLite).
- [x] Proteksi rute mutasi (unggah, ubah/hapus playlist milik pengguna, favorit, riwayat pribadi).
- [x] Pipeline unggah audio (validasi format MP3/FLAC/OGG/Opus/WAV/M4A/AAC, batas ukuran, ekstraksi durasi dengan `lofty`, form wajib atribusi kepemilikan atau lisensi CC).
- [x] Verifikasi build/test/smoke HTTP & audit statis CSS *(verifikasi visual subagent browser & critique otomatis tertunda karena kuota API 429)*.

### Fase 5 — Polish, PWA, Aksesibilitas & Deploy
- Manifest PWA (`manifest.webmanifest`) dan Service Worker untuk App Shell (tanpa mengganggu streaming Range audio).
- Uji performa, audit aksesibilitas keyboard & screen reader, audit `prefers-reduced-motion`, dan sweep final `impeccable` + `hallmark`.
- Panduan deploy mandiri (*self-hosting*) + Docker/systemd opsional sesuai kebutuhan pengguna.
