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
- Saat ini seluruh playlist, favorit, dan riwayat putar masih menggunakan akun lokal bawaan (`local-listener`) sampai sistem login multi-pengguna (Argon2 + sesi cookie `HttpOnly`) dan unggah audio diaktifkan pada **Fase 4**.
- Beberapa item polish non-blokir dari daftar critique (`F5` debounce ketik `SearchPage`, `F11` menyatukan `TrackList` ke baris reorder `PlaylistDetailPage`/Riwayat, `F15` pemformatan waktu relatif pada `played_at`, `F16` variasi visual placeholder Album vs Artis vs Playlist) dicatat untuk penyempurnaan di Fase 4/5.
