# Sumber Audio Online & Batasan API — Pita

Dokumen ini mencatat ketentuan penggunaan, batas kuota/rate limit, aturan lisensi, serta implikasi teknis untuk setiap sumber katalog audio legal yang direncanakan pada fitur **Streaming Lagu Online** Pita.

> Terakhir diperiksa: **29 Desember 2026** dari dokumentasi resmi & kebijakan API masing-masing penyedia.

---

## Ringkasan Cepat

| Sumber | Peran | Auth / Kunci | Rate Limit / Kuota Utama | Aturan Pemutaran & Lisensi |
| --- | --- | --- | --- | --- |
| **Unggahan Pengguna (Pita)** | Katalog lokal & pribadi | Sesi cookie `HttpOnly` | Sesuai `PITA_MAX_UPLOAD_BYTES` | File milik pengguna atau CC; wajib atribusi. Streaming HTTP Range (`206`). |
| **Audius API** | Streaming penuh | Opsional API Key (`api.audius.co/v1`); OAuth untuk aksi akun | Gratis: **10 req/detik**, **500.000 req/bulan** | Diatur *Open Music License (OML)* / pilihan lisensi artis; hormati flag opt-out/akses API artis. |
| **Jamendo API (v3.0)** | Musik berlisensi Creative Commons | Wajib `client_id` (gratis non-komersial) | Non-komersial: hingga **35.000 req/bulan**; maks `limit=200`/panggilan | Seluruh lagu berlisensi CC; wajib tampilkan atribusi. Penggunaan komersial wajib paket berbayar/pro. |
| **Internet Archive** | Audio publik / CC yang jelas | Tanpa API key untuk baca metadata publik | Tanpa kuota kaku tertulis; wajib sopan (*backoff*) & hindari *hammering* node | Wajib periksa field `licenseurl` agar hanya mengembalikan audio yang jelas mengizinkan streaming. |
| **YouTube (Data API v3 + IFrame Player)** | Pencarian + pemutar resmi tersemat | Wajib API Key untuk `search.list`; IFrame tanpa kuota Data API | `search.list` = **100 unit/panggilan** (default ~**100 pencarian/hari**); pool umum 10.000 unit/hari | **Dilarang keras** audio-only tersembunyi / pemutaran latar belakang / ripping. IFrame wajib terlihat (`>= 200×200px`). |

---

## 1. Audius API

- **Dokumentasi resmi:** `https://api.audius.co/` (base URL produksi: `https://api.audius.co/v1`).
- **Lisensi konten:** Diatur oleh *Open Music License (OML)* atau varian Creative Commons yang dipilih artis. Artis dapat mengubah visibilitas atau menonaktifkan akses API (*opt-out*) dari dashboard; aplikasi wajib menghormati status tersebut secara terprogram.
- **Autentikasi:** Operasi baca publik (pencarian & streaming lagu publik) bisa dilakukan dengan overhead minimal; menyertakan API key direkomendasikan agar kuota dan pelacakan stabil sesuai tier.
- **Rate limit (Free Tier):**
  - **10 request/detik**
  - **500.000 request/bulan**
  - Tier *Unlimited* untuk aplikasi komersial besar memerlukan kontak langsung ke `api@audius.co`.
- **Implikasi arsitektur Pita:**
  - Server Pita memanggil `api.audius.co/v1` melalui HTTP client Rust (`reqwest`) dengan timeout dan cache hasil pencarian singkat untuk menghemat rate limit.
  - Streaming audio menggunakan URL stream resmi dari API (tidak di-mirror atau diunduh permanen ke disk lokal).
  - Wajib menampilkan sumber `Audius`, atribusi artis/lisensi, dan tautan ke halaman lagu asli.

---

## 2. Jamendo API (v3.0)

- **Dokumentasi resmi:** `https://developer.jamendo.com` (base URL: `https://api.jamendo.com/v3.0/`).
- **Autentikasi:** Wajib registrasi aplikasi di Jamendo Developer Portal untuk mendapatkan `client_id` (`PITA_JAMENDO_CLIENT_ID`).
- **Komersial vs. Non-Komersial:**
  - Paket gratis (*Non-Commercial Apps*) hanya diizinkan untuk aplikasi **non-komersial**.
  - Aplikasi dengan monetisasi atau penggunaan bisnis wajib memiliki lisensi komersial/paket *Pro* dari Jamendo.
- **Rate limit & pagination:**
  - Paket gratis dibatasi hingga **35.000 request/bulan**.
  - Respons akan mengembalikan error *Rate Limit Exceeded* jika melewati batas.
  - Default `limit=10`, maksimum `limit=200` per panggilan (gunakan `offset` untuk pagination).
- **Streaming & lisensi:**
  - Endpoint `/tracks` mengembalikan field `audio` (URL streaming langsung; default MP3 bitrate rendah, dapat diatur via `audioformat`) dan informasi lisensi Creative Commons tiap lagu.
  - Wajib menyertakan atribusi lisensi CC dan tautan asli ke Jamendo untuk setiap lagu.
- **Implikasi arsitektur Pita:**
  - Jika `PITA_JAMENDO_CLIENT_ID` tidak diisi di `.env`, provider Jamendo otomatis nonaktif secara elegan tanpa menggagalkan pencarian sumber lain.
  - Hasil pencarian di-cache di memori/SQLite (TTL singkat) agar 35.000 req/bulan tidak cepat habis.

---

## 3. Internet Archive

- **Dokumentasi resmi:** `https://archive.org/developers/` dan `https://archive.org/services/docs/api/index.html`.
- **Endpoint utama:**
  - Pencarian katalog (`advancedsearch.php`) dengan filter `mediatype:audio` (atau `etree`).
  - Metadata item: `https://archive.org/metadata/{identifier}`.
  - URL streaming/unduh kanonis: `https://archive.org/download/{identifier}/{filename}`.
- **Aturan penting & batasan:**
  - **Jangan hardcode node penyimpanan spesifik** (seperti `ia80xxxx.us.archive.org`) karena item dapat berpindah antar cluster. Selalu gunakan prefix kanonis `https://archive.org/download/`.
  - **Wajib filter lisensi (`licenseurl`):** Tidak semua item audio di Internet Archive bebas pakai; provider Pita **hanya** menampilkan dan memutar item yang memiliki field `licenseurl` jelas mengizinkan (mis. `creativecommons.org/publicdomain/`, `creativecommons.org/licenses/`). Item tanpa `licenseurl` atau berstatus terbatas harus disaring.
  - **Etika rate limit:** Gunakan timeout wajar, *exponential backoff* saat mendapat `429`/`5xx`, dan cache metadata item.
  - **Atribusi:** Wajib menyimpan dan menampilkan `creator`, `licenseurl`, serta tautan halaman item asli (`https://archive.org/details/{identifier}`).

---

## 4. YouTube (Data API v3 + IFrame Player API)

- **Dokumentasi resmi:** Google Developers — YouTube Data API v3 & YouTube IFrame Player API.
- **Autentikasi:** Pencarian memakai API Key Google Cloud (`PITA_YOUTUBE_API_KEY`). Pemutaran lewat IFrame Player API tidak memakan kuota Data API.
- **Biaya kuota (`search.list` sangat mahal):**
  - `search.list` memakan **100 unit kuota per panggilan**.
  - Proyek default Google Cloud memiliki batas ketat khusus pencarian (~**100 panggilan `search.list` per hari**) serta pool umum 10.000 unit/hari (mis. `videos.list` hanya 1 unit/panggilan untuk mengambil durasi & status *embeddable*).
- **Batasan keras Terms of Service (ToS):**
  1. **Dilarang audio-only & background playback:** Memisahkan audio dari video, menyembunyikan player (`0px`, `display:none`, di luar layar), atau terus memutar saat tab/aplikasi diminimalkan/layar mati **melanggar ToS YouTube** dan dapat menyebabkan API key diblokir.
  2. **Ukuran player minimum:** IFrame Player resmi **wajib terlihat** dengan ukuran minimal **200×200 piksel**.
  3. **Dilarang mengunduh / ripping / caching stream audio.**
- **Implikasi arsitektur Pita:**
  - Jika `PITA_YOUTUBE_API_KEY` tidak dikonfigurasi, provider YouTube otomatis nonaktif secara elegan.
  - Pencarian YouTube **tidak** dijalankan setiap keystroke (hanya saat submit eksplisit atau memakai cache SQLite TTL lebih panjang, mis. 24 jam) dan diikuti filter `videoEmbeddable=true` serta verifikasi durasi via `videos.list`.
  - Saat lagu YouTube dipilih untuk diputar, UI Pita membuka panel pemutar IFrame resmi yang **selalu terlihat (`>= 200×200px`)** berdampingan dengan mini player, serta tidak memaksa pemutaran di latar belakang.

---

## 5. File Unggahan Pengguna (Pita Lokal)

- Sudah selesai di Fase 4 (`crates/server/src/modules/library/upload.rs`).
- Mendukung HTTP Range (`206 Partial Content`), atribusi wajib (`user_upload` / `creative_commons`), serta isolasi kepemilikan untuk penghapusan file.
