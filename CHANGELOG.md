# Changelog

Semua perubahan penting pada proyek **Pita** dicatat di dokumen ini. Format mengikuti [Keep a Changelog](https://keepachangelog.com/id-ID/1.1.0/) dan [Conventional Commits](https://www.conventionalcommits.org/).

## [Unreleased]

### Streaming Lagu Online Multi-Sumber (`feat/online-streaming`)
- Menambahkan `docs/SOURCES.md` (ketentuan & rate limit Audius, Jamendo, Internet Archive, YouTube, dan lokal) dan `docs/features/online-streaming.md`.
- Menambahkan migrasi SQLite `0002_online_sources.sql` (`tracks` multi-sumber, `track_sources`, dan `provider_search_cache`).
- Mengimplementasikan trait Rust `MusicProvider` dengan 5 provider (`Local`, `Audius`, `Jamendo`, `Internet Archive`, `YouTube`), `ProviderRegistry` (eksekusi paralel, cache SQLite, graceful degradation, deduplikasi yang menyimpan seluruh tautan sumber & atribusi), serta `reqwest 0.13` (`rustls`).
- Menambahkan endpoint `POST /api/tracks/materialize`, `GET /api/tracks/{id}/playback`, dan perluasan `GET /api/search?q=...&sources=...&include_youtube=...`.
- Memperbarui `PlayerState`, `LibraryState`, `TrackList`, `SearchPage`, dan menambahkan komponen `YoutubePanel` terlihat (`>= 200×200px`) sesuai ToS YouTube.
- Menambahkan test integrasi `crates/server/tests/providers_online.rs`.

### Fase 4 — Autentikasi & Unggah Audio
- Menambahkan DTO auth & upload (`RegisterRequest`, `LoginRequest`, `AuthResponse`, `AuthSessionResponse`, `UploadTrackResponse`) serta validasi username, email, nama tampilan, kata sandi, artis, dan album di `crates/shared`.
- Mengimplementasikan autentikasi berbasis `argon2` (Argon2id) dan cookie sesi `HttpOnly` (`pita_session`) yang tersimpan di tabel SQLite `sessions`, beserta extractor Axum `AuthUser` dan `OptionalAuthUser`.
- Melindungi rute mutasi/koleksi pribadi (`/api/library`, `/api/playlists*`, `/api/favorites*`, `/api/history`, `/api/tracks/upload`, `DELETE /api/tracks/{id}`) dengan isolasi per akun.
- Mengimplementasikan unggah multipart audio (`POST /api/tracks/upload`) dengan batas ukuran, penyimpanan aman UUID di `audio_dir/uploads/`, validasi format & durasi memakai `lofty`, dan kewajiban atribusi kepemilikan atau lisensi Creative Commons, serta `DELETE /api/tracks/{id}` khusus pengunggah.
- Membangun `AuthState`, tampilan Masuk/Daftar/Keluar di `AuthPage`, form unggah `FormData` di `UploadPage` dengan tombol putar langsung, ajakan masuk bersih di `LibraryPage` & `PlaylistPickerDrawer`, indikator nama pengguna di `TopNavBar`, debounce pencarian `250ms`, dan pemformatan waktu `played_at`.
- Menambahkan test integrasi `crates/server/tests/auth_and_upload.rs` dan memperbarui `library_and_search.rs` agar menggunakan sesi terautentikasi.

### Fase 3 — Library, Playlist CRUD, Pencarian, Favorit & Detail Katalog
- Menambahkan DTO Fase 3 (`AlbumDetailResponse`, `ArtistDetailResponse`, `SearchResponse`, `PlaylistDetailResponse`, `CreatePlaylistRequest`, `UpdatePlaylistRequest`, `ReorderPlaylistRequest`, `FavoriteStatusResponse`, `LibraryOverviewResponse`, `PlayHistoryEntry`) serta `validate_playlist_title` di `crates/shared`.
- Mengimplementasikan endpoint backend di `crates/server`: `GET /api/search?q=...`, `GET /api/albums/{id}`, `GET /api/artists/{id}`, `GET /api/library`, CRUD penuh playlist (`POST /api/playlists`, `GET/PATCH/DELETE /api/playlists/{id}`, tambah/hapus/urutkan ulang lagu), toggle favorit (`GET /api/favorites/ids`, `POST/DELETE /api/favorites/{track_id}`), dan `DELETE /api/history`, plus test integrasi `library_and_search.rs`.
- Mengganti `ServeDir::not_found_service` menjadi `ServeDir::fallback` agar rute SPA langsung (`/album/:id`, `/artis/:id`, `/koleksi`, `/cari`) mengembalikan `HTTP 200 OK`.
- Membangun `LibraryState`, komponen `TrackList` (putar, favorit, simpan ke playlist, antrean), `PlaylistPickerDrawer` (modal + `Escape` + buat playlist cepat), serta halaman penuh untuk Pencarian (`/cari`), Koleksi (`/koleksi`: Playlist, Lagu Favorit, Riwayat Putar), Album (`/album/:id`), Artis (`/artis/:id`), dan Playlist (`/playlist/:id`).
- Memperbaiki temuan critique Fase 3: tata letak baris lagu 2-baris di mobile `390px` agar judul lagu tampil utuh, aksesibilitas `PlaylistPickerDrawer` + error lokal tanpa tertukar dengan retry audio, *stale-while-revalidate* untuk mencegah kedipan skeleton saat reorder/favorit, konfirmasi 2-langkah untuk bersihkan riwayat, serta status metadata playlist.

### Fase 2 — Player Inti, HTTP Range Streaming & Media Session API
- Menambahkan mesin antrean deterministik `QueueState` & `RepeatMode` (`Off`, `All`, `One`) di `crates/shared/src/queue.rs` beserta unit test lengkap.
- Menambahkan endpoint backend `GET /api/tracks/{id}`, `GET /api/tracks/{id}/stream` (HTTP Range `206 Partial Content` & `416 Range Not Satisfiable`), `POST /api/tracks/{id}/play`, serta seeder opsional `PITA_SEED_DEMO=true` yang menghasilkan 3 file WAV sintetis berlisensi `CC0 1.0`.
- Mengimplementasikan `PlayerState` persisten berbasis `HtmlAudioElement` lintas rute, kontrol play/pause, prev/next, seek bar, volume/mute, shuffle, repeat, laci `QueueDrawer` dengan atribusi lisensi & fitur Undo kosongkan antrean, pintasan keyboard (`Spasi`, `←`/`→`, `M`, `Esc`), dan integrasi penuh **Media Session API** dalam Rust (`web_sys_unstable_apis`).
- Memperbaiki temuan critique Fase 2 (P1–P3): perbaikan shortcut `Escape` di dalam drawer + pemulihan fokus, hitbox seek slider `28px` di mobile, feedback `aria-live` saat menambah antrean, kontrol mute & timecode di mobile, kontras tombol aktif, token `--color-backdrop`, state buffering, dan penanganan error pemutaran.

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
