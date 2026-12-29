# Progres Pengembangan — Pita

## Fase 0 — Inisiasi, Pemeriksaan Repo, Skill & Perencanaan *(Selesai & Di-merge ke `main`)*
- Dokumen `PRODUCT.md`, `DESIGN.md`, `README.md`, `docs/*`, `CHANGELOG.md`, `.env.example`, `.gitignore`.

## Fase 1 — Fondasi Cargo Workspace & Design System *(Selesai & Di-merge ke `main`)*
- Workspace `crates/shared`, `crates/server`, `crates/web`, migrasi SQLite `0001_initial_schema.sql`, serta sistem desain Opsi C (*Arsip Kaset Indie*).

## Fase 2 — Player Inti, HTTP Range Streaming & Media Session API *(Selesai & Di-merge ke `main`)*
- `QueueState`, HTTP Range `206 Partial Content`, `HtmlAudioElement` persisten lintas rute, `QueueDrawer`, seeder demo `CC0 1.0`, dan Media Session API 100% dalam Rust.

---

## Fase 3 — Library, Playlist CRUD, Pencarian, Favorit & Detail Katalog *(Selesai di branch `feat/phase-3-library-playlists-search`)*

### Yang Sudah Selesai
- **Model & Validasi Bersama (`crates/shared`):**
  - Menambahkan DTO lengkap untuk album, artis, pencarian, detail/CRUD/reorder playlist, status favorit, riwayat putar, dan ringkasan koleksi di `crates/shared/src/model.rs`, serta `validate_playlist_title` di `crates/shared/src/validation.rs`.
- **Backend Library & Pencarian (`crates/server`):**
  - Endpoint baru: `GET /api/search?q=...`, `GET /api/albums/{id}`, `GET /api/artists/{id}`, `GET /api/library`, `POST /api/playlists`, `GET/PATCH/DELETE /api/playlists/{id}`, `POST /api/playlists/{id}/tracks`, `DELETE /api/playlists/{id}/tracks/{position}`, `PUT /api/playlists/{id}/tracks/reorder`, `GET /api/favorites/ids`, `POST/DELETE /api/favorites/{track_id}`, dan `DELETE /api/history`.
  - `crates/server/src/modules/auth/mod.rs`: menyediakan `resolve_active_user_id` sementara (`local-listener`) untuk menjaga integritas foreign-key sebelum sistem login multi-pengguna hadir di Fase 4.
  - Perbaikan `ServeDir::fallback` di `crates/server/src/routes/mod.rs` sehingga navigasi langsung ke rute SPA mengembalikan `HTTP 200 OK`.
  - Test integrasi `crates/server/tests/library_and_search.rs` memverifikasi search, detail album/artis, create/rename/add/reorder/remove/delete playlist, favorit, dan ringkasan library.
- **Frontend Library, Search & Detail (`crates/web`):**
  - `crates/web/src/state/library.rs`: state global reaktif untuk daftar favorit (dengan *optimistic update* + rollback), daftar playlist, dan pemilih playlist.
  - `crates/web/src/components/track_list.rs` & `playlist_picker.rs`: daftar lagu terpadu (putar/jeda, tautan artis/album, badge lisensi, favorit, simpan ke playlist, tambah ke antrean) serta laci modal `PlaylistPickerDrawer` (dukungan `Escape`, fokus otomatis, dan buat playlist baru langsung).
  - Halaman penuh: `HomePage` (5 tab termasuk Artis & Playlist), `SearchPage` (`/cari` dengan query URL & hasil terkelompok), `LibraryPage` (`/koleksi`: Playlist, Lagu Favorit, Riwayat Putar dengan konfirmasi hapus), serta `AlbumDetailPage`, `ArtistDetailPage`, dan `PlaylistDetailPage` (edit info, ubah urutan naik/turun, hapus lagu, hapus playlist).
- **Verifikasi & Perbaikan Critique:**
  - `cargo fmt --check`, `cargo clippy --all-targets -- -D warnings`, `cargo test` (**11 passed, 0 failed**), `trunk build --offline`, dan `cargo build -p pita-server` lulus setelah edit terakhir.
  - Audit `/impeccable critique` Fase 3 (subagent `flash`) memberi skor awal `22/40` (`F1–F20`); temuan kritis/major telah diperbaiki dan diverifikasi ulang di browser pada `390×844` dan `1440×900`:
    - Baris lagu 2-baris di mobile `390px` sehingga judul lagu tampil utuh (tidak terpotong 1 kata).
    - `PlaylistPickerDrawer` memakai `aria-modal="true"`, `Escape` close, pemindahan fokus, dan pesan error/loading lokal (tidak melempar ke retry pemutar audio).
    - *Stale-while-revalidate* (`cached_library`, `cached_playlist`) mencegah kedipan skeleton saat favorit/reorder; `HomePage` tidak lagi reload penuh saat toggle favorit.
    - Penambahan error state eksplisit pada form edit/aksi `PlaylistDetailPage`, konfirmasi 2-langkah untuk `"Bersihkan Riwayat"`, dan SPA `HTTP 200 OK`.

### Catatan Jujur / Hal yang Masih Terbuka
- Beberapa item polish non-blokir dari daftar critique (`F11` menyatukan `TrackList` ke baris reorder `PlaylistDetailPage`/Riwayat, `F16` variasi visual placeholder Album vs Artis vs Playlist) dicatat untuk penyempurnaan di Fase 5.

---

## Fase 4 — Autentikasi & Unggah Audio *(Selesai di branch `feat/phase-4-auth-upload`)*

### Yang Sudah Selesai
- **Model & Validasi Bersama (`crates/shared`):**
  - Menambahkan `RegisterRequest`, `LoginRequest`, `AuthResponse`, `AuthSessionResponse`, dan `UploadTrackResponse` di `crates/shared/src/model.rs`.
  - Menambahkan `validate_username`, `validate_email`, `validate_display_name`, `validate_password`, `validate_artist_name`, dan `validate_album_title` beserta unit test di `crates/shared/src/validation.rs`.
- **Backend Autentikasi & Unggah Audio (`crates/server`):**
  - Menambahkan `argon2 = "0.6.0"` (Argon2id via `spawn_blocking`) dan `lofty = "0.22.3"` (resolusi kunci `0.22.4` pada `Cargo.lock`) untuk ekstraksi durasi/validasi file audio nyata.
  - Mengimplementasikan `crates/server/src/modules/auth/mod.rs`: `register_user`, `login_user`, `logout_session`, `resolve_session_user`, cookie sesi `HttpOnly` (`pita_session`, `SameSite=Lax`, flag `Secure` opsional via `PITA_COOKIE_SECURE`), serta extractor `AuthUser` dan `OptionalAuthUser`.
  - Melindungi rute mutasi/pribadi (`GET /api/library`, `POST/PATCH/DELETE /api/playlists*`, `GET /api/favorites/ids`, `POST/DELETE /api/favorites/{track_id}`, `DELETE /api/history`, `POST /api/tracks/upload`, `DELETE /api/tracks/{id}`) dengan `AuthUser` (`401 Unauthorized` untuk tamu) sambil menjaga katalog publik & streaming audio tetap dapat diakses.
  - Mengimplementasikan `crates/server/src/modules/library/upload.rs`: unggah multipart dengan batas ukuran (`PITA_MAX_UPLOAD_BYTES`), penyimpanan aman UUID di `audio_dir/uploads/`, pemeriksaan format dan durasi via `lofty`, penolakan file rusak/palsu, upsert artis/album, serta kewajiban atribusi kepemilikan (`user_upload`) atau lisensi Creative Commons (`creative_commons`).
  - Menambahkan test integrasi `crates/server/tests/auth_and_upload.rs` dan memperbarui `crates/server/tests/library_and_search.rs` agar menggunakan sesi autentikasi.
- **Frontend Auth, Upload & Polish (`crates/web`):**
  - Menambahkan `AuthState` (`crates/web/src/state/auth.rs`) untuk memuat `/api/auth/me`, menyegarkan `LibraryState` saat masuk/daftar, dan membersihkan state pengguna saat keluar.
  - Memperbarui `TopNavBar` (`nav.rs`) untuk menampilkan nama tampilan pengguna saat masuk, `AuthPage` (`/masuk`) untuk Masuk, Daftar Akun, dan Keluar, `UploadPage` (`/unggah`) dengan `FormData` upload nyata, pilihan sumber `user_upload` / `creative_commons`, auto-fill URL lisensi CC, dan tombol putar langsung setelah sukses.
  - Memperbarui `LibraryPage` (`/koleksi`) dan `PlaylistPickerDrawer` agar menampilkan ajakan masuk yang bersih bagi tamu, menambahkan debounce pencarian `250ms` di `SearchPage`, dan memformat waktu `played_at` di `LibraryPage`.
- **Verifikasi:**
  - `cargo fmt --check`, `cargo clippy --all-targets -- -D warnings`, `cargo test --offline` (**14 passed, 0 failed**), `trunk build --offline` (di `crates/web`), dan `cargo build -p pita-server --offline` seluruhnya lulus.
  - Smoke test HTTP langsung terhadap `http://127.0.0.1:3000` memverifikasi: `GET /api/health` (`200`), tamu `GET /api/library` (`401`), SPA `/masuk` & `/unggah` (`200`), registrasi (`201`), `GET /api/auth/me` (`200`), unggah WAV sintetis CC BY 4.0 (`201`, `duration_ms: 2000`), streaming `Range: bytes=0-63` (`206`, `64` byte), favorit (`200`), `GET /api/library` (`200`, `1` favorit), hapus lagu (`204`), logout (`204`), dan akses ulang `/api/library` pasca-logout (`401`).
  - Audit statis CSS/anti-slop: `0` literal hex/rgb, `0` `transition: all`, token `oklch` aktif, `prefers-reduced-motion`, `:focus-visible`, dan `overflow-x: clip` terpasang; satu `linear-gradient` hanya untuk track progres `seek-slider` memakai token aksen.

### Catatan Jujur / Hal yang Masih Terbuka
- Subagent otomatis untuk verifikasi visual browser dan `/impeccable critique` (`flash`) gagal karena batas kuota API (`429 RESOURCE_EXHAUSTED`). Verifikasi visual responsif manual di browser (`1440×900` dan `390×844`) pada tab `http://127.0.0.1:3000/masuk` dan `/unggah` disarankan sebelum merge ke `main`.

---

## Fitur Tambahan — Streaming Lagu Online Multi-Sumber *(Selesai di branch `feat/online-streaming`)*

- **Merge Fase 4:** `feat/phase-4-auth-upload` (termasuk `docs/SOURCES.md` dan `docs/features/online-streaming.md`) sudah di-merge ke `main` (`6f9ea98`).
- **Model & Migrasi (`crates/shared`, `crates/server/migrations`):**
  - Perluasan `SourceType` (`ExternalStream`, `YoutubeEmbed`), penambahan `ProviderId`, `PlaybackKind`, `TrackSourceLink`, `PlaybackDescriptor`, `ProviderStatus`, dan `MaterializeTrackRequest` di `crates/shared/src/model.rs`.
  - Migrasi `0002_online_sources.sql` (rebuild aman `tracks`, index unik `(provider, external_id)`, tabel `track_sources`, dan `provider_search_cache`).
- **Backend Providers (`crates/server/src/modules/providers/`):**
  - Trait dyn-compatible `MusicProvider` (`search`, `get_metadata`, `resolve_playback`).
  - Implementasi: `local.rs`, `audius.rs` (`api.audius.co/v1`), `jamendo.rs` (`api.jamendo.com/v3.0`), `internet_archive.rs` (filter ketat `licenseurl` + URL kanonis `archive.org/download/`), `youtube.rs` (Data API v3 + `videos.list` durasi ISO-8601), dan `registry.rs` (eksekusi paralel via `tokio::task::JoinSet`, cache SQLite, graceful degradation, dan deduplikasi yang mempertahankan seluruh `TrackSourceLink`).
  - Endpoint baru: `POST /api/tracks/materialize`, `GET /api/tracks/{id}/playback`, serta perluasan `GET /api/search?q=...&sources=...&include_youtube=...`.
  - Test baru `crates/server/tests/providers_online.rs`: filter lisensi Internet Archive, parser durasi YouTube, deduplikasi multi-sumber, cache SQLite, graceful degradation, dan alur materialize -> favorit -> library.
- **Frontend (`crates/web`):**
  - `PlayerState` mendukung `AudioStream` (lokal HTTP Range + stream eksternal/on-demand resolve) dan `YoutubeEmbed`.
  - `LibraryState` otomatis memanggil `POST /api/tracks/materialize` untuk lagu online sebelum favorit/playlist.
  - Komponen `YoutubePanel` terlihat minimal `200×200px` (`youtube-nocookie.com/embed/...`) di atas mini player sesuai ToS YouTube.
  - `TrackList` menampilkan badge sumber, tautan sumber asli, dan jumlah sumber duplikat gabungan (`+N sumber`); `SearchPage` menambahkan chip filter sumber dan memicu YouTube hanya saat tombol Cari/Enter.
- **Verifikasi:**
  - `cargo fmt --check`, `cargo clippy --all-targets -- -D warnings`, `cargo test --offline` (**16 passed, 0 failed**), `trunk build --offline`, dan `cargo build -p pita-server --offline` lulus.
  - Catatan jujur: pencarian langsung ke Jamendo dan YouTube memerlukan `PITA_JAMENDO_CLIENT_ID` / `PITA_YOUTUBE_API_KEY` di `.env` (saat kosong, keduanya nonaktif dengan elegan tanpa mengganggu sumber lain).
