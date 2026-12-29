# Rencana Fitur: Streaming Lagu Online Multi-Sumber

> **Status:** Diimplementasikan di branch `feat/online-streaming` (teruji unit, integrasi mock, clippy, dan build WASM).
> **Dokumen terkait:** [docs/SOURCES.md](../SOURCES.md), [docs/DECISIONS.md](../DECISIONS.md), [DESIGN.md](../../DESIGN.md).

---

## 1. Tujuan & Prinsip Desain

Menambahkan **satu kotak pencarian terpadu** di Pita yang menggabungkan hasil dari 5 sumber audio legal tanpa merombak modul yang sudah berjalan:

1. **File unggahan pengguna** (katalog lokal SQLite yang sudah ada).
2. **Audius API** (streaming penuh).
3. **Jamendo API v3.0** (musik berlisensi Creative Commons).
4. **Internet Archive** (hanya audio dengan `licenseurl` yang jelas mengizinkan).
5. **YouTube** (Data API v3 untuk pencarian + IFrame Player API resmi untuk pemutaran).

Prinsip kompatibilitas:
- **Additive, bukan rewrite:** Semua fitur Fase 1–4 (`HtmlAudioElement`, antrean, playlist, favorit, riwayat, auth, unggah) tetap berjalan.
- **Graceful degradation:** Sumber yang belum memiliki API key (Jamendo, YouTube) atau sedang timeout tidak memblokir sumber lain; respons pencarian tetap mengembalikan hasil dari sumber yang tersedia plus status ringkas per sumber (`warnings` / `provider_status`).
- **Transparansi sumber:** Setiap hasil wajib menampilkan badge sumber, atribusi lisensi/pencipta, dan tautan ke halaman asli. Penggabungan duplikat mempertahankan **seluruh** sumber alternatifnya (`sources: Vec<TrackSourceLink>`).

---

## 2. Desain Trait Rust `MusicProvider`

Ditempatkan di modul baru `crates/server/src/modules/providers/mod.rs`:

```rust
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ProviderId {
    Local,
    Audius,
    Jamendo,
    InternetArchive,
    Youtube,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(tag = "kind", rename_all = "snake_case")]
pub enum PlaybackDescriptor {
    /// Audio langsung diputar di HtmlAudioElement (lokal HTTP Range, Audius, Jamendo, Internet Archive).
    AudioStream { url: String, mime_type: Option<String> },
    /// Pemutaran resmi YouTube via IFrame terlihat (>= 200x200px) sesuai ToS.
    YoutubeEmbed { video_id: String, watch_url: String },
}

pub trait MusicProvider: Send + Sync {
    fn id(&self) -> ProviderId;
    fn is_enabled(&self) -> bool;

    async fn search(
        &self,
        query: &str,
        limit: usize,
    ) -> Result<Vec<NormalizedTrack>, ProviderError>;

    async fn get_metadata(
        &self,
        external_id: &str,
    ) -> Result<Option<NormalizedTrack>, ProviderError>;

    async fn resolve_playback(
        &self,
        external_id: &str,
    ) -> Result<PlaybackDescriptor, ProviderError>;
}
```

Implementasi konkret (masing-masing file terpisah):
- `providers/local.rs` — membungkus query `library::search_catalog` dan `player::fetch_track_detail` yang sudah ada.
- `providers/audius.rs` — gateway `https://api.audius.co/v1` (opsional `PITA_AUDIUS_API_KEY`).
- `providers/jamendo.rs` — `https://api.jamendo.com/v3.0/tracks/` (memerlukan `PITA_JAMENDO_CLIENT_ID`).
- `providers/internet_archive.rs` — `advancedsearch.php` (`mediatype:audio`) + `/metadata/{id}`, memfilter ketat `licenseurl` yang mengizinkan (CC0/PDM/CC BY/BY-SA/BY-NC/BY-ND).
- `providers/youtube.rs` — `search.list` (`type=video`, `videoEmbeddable=true`, `videoCategoryId=10`) + `videos.list` untuk durasi; **hanya dipanggil bila `PITA_YOUTUBE_API_KEY` ada dan tidak sedang di-cache**.
- `providers/registry.rs` — menjalankan pencarian lintas provider secara paralel (`tokio::join!` / `futures::join_all` dengan timeout per provider, mis. 4–5 detik) lalu menjalankan **deduplikasi**.

### Strategi Deduplikasi
- Kunci normalisasi: `(lowercase_trim(title), lowercase_trim(artist_name))` dengan pembersihan suffix ringan seperti `(official audio)`, `[lyric video]`, dsb. hanya untuk pencocokan (judul asli tetap dipertahankan).
- Dua hasil dianggap duplikat jika kunci sama dan selisih durasi `<= 5 detik` (atau salah satu tidak punya durasi).
- Urutan prioritas sumber utama (*primary*): `Local` > `Audius` > `Jamendo` > `InternetArchive` > `Youtube`.
- Sumber lain yang tergabung **tidak dibuang**, melainkan disimpan di `sources: Vec<TrackSourceLink>` sehingga UI tetap menampilkan tautan asli & atribusi tiap sumber, dan pengguna bisa beralih sumber jika satu sumber gagal diputar.

---

## 3. Perubahan Database (Minimal & Aditif)

Migrasi baru: `crates/server/migrations/0002_online_sources.sql`.

Saat ini `tracks.source_type` memiliki constraint `CHECK (source_type IN ('user_upload', 'creative_commons'))`, sementara `playlist_tracks`, `favorites`, dan `play_history` memiliki `FOREIGN KEY (track_id) REFERENCES tracks(id) ON DELETE CASCADE`.

**Pendekatan paling aman tanpa merombak tabel playlist/favorit/riwayat:**
- Gunakan satu tabel `tracks` sebagai referensi tunggal (agar `playlist_tracks`, `favorites`, dan `play_history` langsung bisa memuat lagu dari **semua 5 sumber** tanpa mengubah relasi atau UI!).
- Tambahkan tabel `track_sources` untuk menyimpan daftar tautan sumber & atribusi saat terjadi deduplikasi atau saat lagu eksternal disimpan (*lazy materialize* ketika pengguna menekan Play, Tambah ke Playlist, atau Favorit).
- Tambahkan tabel `provider_search_cache` untuk menghemat kuota Jamendo (35.000/bulan) dan YouTube (100 `search.list`/hari).

Detail perubahan di `0002_online_sources.sql`:
1. Tambah kolom opsional pada `tracks` (`ALTER TABLE`):
   - `provider TEXT NOT NULL DEFAULT 'local'` (`'local' | 'audius' | 'jamendo' | 'internet_archive' | 'youtube'`)
   - `external_id TEXT` (ID asli dari provider; unik bersama `provider` melalui `CREATE UNIQUE INDEX IF NOT EXISTS idx_tracks_provider_external ON tracks(provider, external_id) WHERE external_id IS NOT NULL`)
   - `origin_url TEXT` (tautan ke halaman asli lagu)
   - `artwork_url TEXT` (opsional cover dari provider)
   - `playback_kind TEXT NOT NULL DEFAULT 'audio_stream'` (`'audio_stream' | 'youtube_embed'`)
   - `external_stream_url TEXT` (cache singkat URL stream bila diperlukan; dapat di-resolve ulang via API)
2. Catatan `source_type`: nilai `CHECK` lama (`'user_upload' | 'creative_commons'`) tetap dipertahankan untuk lagu lokal & CC (Jamendo, Internet Archive, Audius CC). Untuk Audius OML atau YouTube yang bukan file CC lokal, SQLite memerlukan rebuild tabel jika ingin memperluas `CHECK` — **atau** simpan `source_type` yang sudah diperluas (`'user_upload'`, `'creative_commons'`, `'external_stream'`, `'youtube_embed'`) melalui rebuild tabel aman dalam satu transaksi migrasi (`PRAGMA foreign_keys = OFF` -> buat `tracks_new` -> salin seluruh baris -> swap -> `PRAGMA foreign_keys = ON`).
   - *Alternatif yang lebih ringan:* tidak menyentuh constraint `tracks` lama melainkan membuat tabel `external_tracks` terpisah — namun ini memaksa perubahan join di semua query `playlist_tracks`, `favorites`, dan `play_history`. Karena itu **migrasi rebuild `tracks` satu kali yang rapi** jauh lebih bersih dan minim duplikasi kode.
3. Buat tabel `track_sources`:
   ```sql
   CREATE TABLE IF NOT EXISTS track_sources (
       id TEXT PRIMARY KEY NOT NULL,
       track_id TEXT NOT NULL REFERENCES tracks(id) ON DELETE CASCADE,
       provider TEXT NOT NULL,
       external_id TEXT NOT NULL,
       origin_url TEXT NOT NULL,
       license_name TEXT NOT NULL,
       license_url TEXT,
       attribution_text TEXT NOT NULL,
       UNIQUE(track_id, provider, external_id)
   );
   ```
4. Buat tabel `provider_search_cache`:
   ```sql
   CREATE TABLE IF NOT EXISTS provider_search_cache (
       cache_key TEXT PRIMARY KEY NOT NULL,
       provider TEXT NOT NULL,
       response_json TEXT NOT NULL,
       expires_at TEXT NOT NULL
   );
   ```

---

## 4. Perubahan File yang Direncanakan

### Baru
- `crates/server/migrations/0002_online_sources.sql`
- `crates/server/src/modules/providers/mod.rs`
- `crates/server/src/modules/providers/registry.rs`
- `crates/server/src/modules/providers/local.rs`
- `crates/server/src/modules/providers/audius.rs`
- `crates/server/src/modules/providers/jamendo.rs`
- `crates/server/src/modules/providers/internet_archive.rs`
- `crates/server/src/modules/providers/youtube.rs`
- `crates/server/tests/providers_online.rs` (unit/mocked integration test untuk deduplikasi, filter lisensi Internet Archive, cache, dan graceful degradation)
- `crates/web/src/components/youtube_panel.rs` (panel pemutar IFrame resmi YouTube yang **terlihat >= 200×200px** sesuai ToS)

### Diubah (minimal & terfokus)
- `crates/server/Cargo.toml`: tambah `reqwest` (`rustls-tls`, `json`, tanpa OpenSSL agar build lokal/portabel bersih) dan `futures-util`.
- `crates/server/src/config.rs` & `.env.example`: tambah `PITA_AUDIUS_API_KEY`, `PITA_JAMENDO_CLIENT_ID`, `PITA_YOUTUBE_API_KEY`, `PITA_ONLINE_PROVIDERS_ENABLED` (default `true`).
- `crates/shared/src/model.rs`: perluas `SourceType` (`ExternalStream`, `YoutubeEmbed`), tambah `ProviderId`, `TrackSourceLink`, `PlaybackDescriptor`, `ProviderStatus`, dan field opsional `provider`, `external_id`, `origin_url`, `artwork_url`, `playback_kind`, `sources` pada `TrackSummary` serta `provider_statuses` pada `SearchResponse`.
- `crates/server/src/modules/mod.rs`: daftarkan `pub mod providers;`.
- `crates/server/src/modules/library/mod.rs`: helper `upsert_external_track` (dipanggil otomatis saat pengguna memutar/memfavoritkan/menambahkan hasil online ke playlist) dan sertakan `sources` saat membaca `TrackSummary`.
- `crates/server/src/modules/player/mod.rs` & `routes/mod.rs`:
  - `GET /api/search?q=...&sources=all|local,audius,...` (menggunakan `providers::registry`; jika parameter `q` diketik real-time, **YouTube hanya dipicu saat submit eksplisit** atau flag `include_youtube=true` untuk melindungi kuota 100 req/hari).
  - `GET /api/tracks/{id}/playback` (mengembalikan `PlaybackDescriptor`: URL stream lokal `/api/tracks/{id}/stream`, URL stream eksternal, atau `YoutubeEmbed`).
  - `POST /api/tracks/materialize` (menyimpan metadata lagu online ke tabel `tracks` + `track_sources` secara idempoten sebelum masuk playlist/favorit/riwayat).
- `crates/web/src/state/player.rs`:
  - Tetap memakai `HtmlAudioElement` untuk `AudioStream` (lokal, Audius, Jamendo, Internet Archive).
  - Saat track berupa `YoutubeEmbed`, jeda `HtmlAudioElement` dan aktifkan `youtube_video_id` pada `YoutubePanel` terlihat (`>= 200×200px`).
  - Menangani transisi antar-sumber di dalam **satu antrean yang sama** (mis. lagu lokal -> Audius -> YouTube -> Jamendo).
- `crates/web/src/components/track_list.rs` & `pages/search.rs`:
  - Tampilkan badge sumber (`Lokal`, `Audius`, `Jamendo`, `Archive`, `YouTube`), tautan halaman asli, dan indikator duplikat gabungan (mis. `+1 sumber lain`).
  - Tambahkan filter chip sumber di halaman pencarian (`Semua`, `Lokal`, `Audius`, `Jamendo`, `Archive`, `YouTube`).
  - Tombol cari eksplisit memicu YouTube (debounce 250ms hanya untuk lokal + sumber kuota longgar atau cache).

---

## 5. Risiko & Mitigasi

| Risiko | Dampak | Mitigasi |
| --- | --- | --- |
| **Kuota YouTube `search.list` habis (100/hari)** | Pencarian YouTube berhenti sampai besok | Jangan panggil YouTube tiap keystroke; wajib submit eksplisit + cache SQLite 24 jam; tetap kembalikan hasil dari sumber lain. |
| **Pelanggaran ToS YouTube (hidden/audio-only/background)** | API key dicabut | Panel IFrame **selalu terlihat** minimal `200×200px` di layar saat video YouTube aktif; tidak ada fitur sembunyi/audio-only/download. |
| **Internet Archive mengembalikan audio tanpa lisensi jelas** | Ketidakpatuhan lisensi | Filter ketat pada `licenseurl` (wajib ada dan mengandung domain/pattern lisensi bebas yang diizinkan); tolak item tanpa `licenseurl`. |
| **URL stream eksternal kedaluwarsa / gagal CORS** | Lagu gagal diputar | Endpoint `/api/tracks/{id}/playback` melakukan *fresh resolve*; jika satu sumber gagal dan `sources` punya alternatif, tawarkan tombol "Coba sumber lain". |
| **Satu provider lambat / down** | Pencarian terasa macet | Eksekusi paralel dengan timeout `4–5s` per provider; hasil sumber lain tetap langsung tampil dengan catatan status sumber yang gagal. |
| **Migrasi rebuild tabel `tracks` di SQLite** | Risiko gagal bila FK aktif | Bungkus dalam satu transaksi, tes dengan database berisi data lokal/playlist/favorit dari Fase 4 sebelum dipakai di produksi. |

---

## 6. Rencana Pengujian

1. **Unit & Mock Integration Test (`cargo test`):**
   - Migrasi `0002_online_sources.sql` pada database yang sudah berisi user, track lokal, playlist, favorit, dan riwayat Fase 4.
   - Deduplikasi multi-sumber memastikan tidak ada tautan/atribusi yang hilang saat dua lagu identik digabung.
   - Filter lisensi Internet Archive menolak item tanpa `licenseurl` dan menerima `CC0`/`CC BY`.
   - `provider_search_cache` mencegah panggilan ulang API untuk query yang sama sebelum kedaluwarsa.
   - `materialize` lagu eksternal -> tambah ke playlist -> tandai favorit -> catat riwayat -> baca kembali `GET /api/library`.
   - Graceful degradation saat satu provider mengembalikan timeout / error / tidak dikonfigurasi.
2. **End-to-End Manual & HTTP Test:**
   - Cari lagu dari kotak pencarian tunggal: cek hasil gabungan, badge sumber, atribusi, tautan asli, dan filter chip sumber.
   - Putar antrean campuran (Lokal -> Audius/Jamendo/Archive -> YouTube terlihat `>= 200×200px`) dan pastikan `HtmlAudioElement` berhenti otomatis saat beralih ke YouTube.
   - Verifikasi `cargo fmt --check`, `cargo clippy --all-targets -- -D warnings`, `trunk build --offline`, dan audit responsif mobile (`390×844`) + desktop (`1440×900`).

---

## 7. Keputusan yang Perlu Dikonfirmasi Sebelum Eksekusi

1. **Strategi YouTube:** Setuju pencarian YouTube hanya dipicu saat tombol **Cari / Enter** (dengan cache 24 jam) agar kuota 100 panggilan/hari tidak habis oleh ketikan?
2. **Tampilan Panel IFrame YouTube:** Saat lagu YouTube diputar, panel IFrame resmi wajib tampil `>= 200×200px` (mis. pojok kanan bawah di atas mini player di desktop, atau panel atas mini player di mobile). Apakah tata letak tersebut sesuai dengan yang Anda inginkan?
3. **API Key:** Saat implementasi nanti, apakah Anda sudah memiliki `PITA_JAMENDO_CLIENT_ID` dan `PITA_YOUTUBE_API_KEY`, atau kita kerjakan dengan dukungan `.env` opsional + mock test terlebih dahulu?
4. **Cakupan Branch Git:** Mau kita merge dulu `feat/phase-4-auth-upload` ke `main` lalu buat branch `feat/online-streaming`, atau langsung bercabang dari `feat/phase-4-auth-upload`?
