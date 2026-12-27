# Product

<!-- impeccable:product-schema 1 -->

## Platform

web

## Stack

- **Bahasa utama:** Rust (backend & frontend).
- **Backend:** Axum + Tokio dengan dukungan HTTP Range request (`206 Partial Content`) untuk streaming dan seek presisi.
- **Database:** SQLite melalui SQLx.
- **Frontend:** Leptos (WebAssembly PWA) dengan HTML semantik dan CSS token murni (`DESIGN.md`).
- **Struktur:** Cargo workspace (`crates/server`, `crates/web`, `crates/shared`).
- **Status keputusan:** Mode build frontend (Leptos CSR via Trunk vs SSR via `leptos_axum`) dan daftar versi crate terverifikasi diusulkan di [docs/DECISIONS.md](docs/DECISIONS.md) untuk disetujui pengguna sebelum Fase 1.

## Users

- **Pengguna utama:** Pendengar dan kolektor audio independen yang mengelola rekaman pribadi atau katalog musik berlisensi bebas (Creative Commons / domain publik) dan menginginkan pengalaman streaming yang rapi, cepat, responsif di desktop maupun ponsel, serta bisa dipasang sebagai PWA.
- **Situasi penggunaan:** Mendengarkan musik sambil berpindah halaman aplikasi (beranda, pencarian, halaman album/artis, playlist, pustaka), mengontrol pemutaran lewat keyboard maupun tombol media/lock screen perangkat (Media Session API), dan mengunggah koleksi audio pribadi lengkap dengan atribusi lisensi.

## Product Purpose

Menghadirkan perangkat lunak streaming audio mandiri (*self-hostable*) yang setara dalam kelengkapan fungsi pemutar harian dengan Spotify atau YouTube Music, tetapi:
1. Sepenuhnya berada dalam kendali pengguna atas file dan pustakanya.
2. Memiliki identitas visual tersendiri (terinspirasi budaya pita/rekaman audio, bukan tiruan tata letak maupun warna Spotify).
3. Terstruktur secara modular agar fitur unik dapat ditambahkan bertahap di fase lanjutan tanpa merombak inti aplikasi.

## Positioning

- **Legal & Atributif sejak desain awal:** Setiap track mewajibkan keterangan sumber dan atribusi lisensi (milik pribadi, CC0, CC BY, CC BY-SA, dll.) yang tampil transparan di antarmuka.
- **End-to-End Rust:** Satu ekosistem bahasa untuk validasi domain bersama (`crates/shared`), streaming server (`crates/server`), dan antarmuka reaktif (`crates/web`).
- **Siap diekstensi:** Modul `player`, `library`, `auth`, dan `storage` dipisahkan secara tegas sehingga fitur unik baru masuk lewat dokumen rencana di `docs/features/` tanpa mengotori arsitektur dasar.

## Operating Context

- **Alur MVP:**
  - Pemutar inti: play/pause, next/prev, seek (HTTP Range), volume, shuffle, repeat (off / all / one), manajemen antrean (queue).
  - Mini player persisten saat bernavigasi antar halaman.
  - Eksplorasi & navigasi: Beranda, Pencarian, Halaman Album, Halaman Artis.
  - Pustaka pengguna: Library, Playlist (buat, ubah, hapus, atur urutan lagu), Lagu Favorit, Riwayat Putar.
  - Akun & Konten: Login/registrasi pengguna dan unggah file audio beserta metadata + lisensi.
  - Integrasi OS/perangkat: Media Session API untuk lock screen & tombol media hardware, plus dukungan PWA.

## Capabilities and Constraints

- **Konten audio:** Hanya file milik pengguna atau berlisensi bebas (CC). Dilarang mengambil/ripping audio dari Spotify, YouTube, atau layanan tertutup lainnya.
- **JavaScript minimal:** Hanya digunakan jika API browser (seperti sebagian integrasi Media Session / PWA Service Worker / kontrol `<audio>` tertentu) tidak praktis diakses lewat `wasm-bindgen` atau `web-sys`, dan setiap pemakaian wajib dicatat di [docs/DECISIONS.md](docs/DECISIONS.md).
- **Kualitas & Aksesibilitas:** Wajib responsif (mobile & desktop), kontras memadai, navigasi keyboard lengkap, dan menghormati `prefers-reduced-motion`.
- **Keputusan terbuka saat ini:** Pemilihan salah satu dari 3 arah visual di [DESIGN.md](DESIGN.md) dan persetujuan mode kompilasi Leptos + versi crate sebelum Fase 1 dimulai.

## Brand Commitments

- **Nama produk:** Pita.
- **Bahasa antarmuka & komunikasi proyek:** Bahasa Indonesia.
- **Larangan visual:** Tidak ada gradasi ungu-biru, tidak ada kartu bersarang (*card-in-card*), tidak ada ikon hias di atas setiap judul, dan tidak ada tiruan warna/tata letak Spotify.

## Evidence on Hand

- Repositori GitHub `https://github.com/Enen1sm/Pita-Audio-Stream-Software` masih kosong (0 commit) sebelum inisiasi Fase 0.
- Belum ada aset gambar sampul atau file audio sampel di repositori (karena itu setiap audio sampel pada fase uji nanti hanya menggunakan audio CC/domain publik yang diverifikasi atau audio uji sintetis).

## Product Principles

1. **Pemutaran Tidak Pernah Terputus:** Navigasi halaman, pencarian, atau pengelolaan playlist tidak boleh menghentikan audio yang sedang berjalan.
2. **Modularitas Lintas Batas:** Pemisahan tegas antara `player`, `library`, `auth`, dan `storage` di backend maupun frontend.
3. **Kepatuhan Lisensi sebagai Fitur Kelas Satu:** Informasi atribusi CC/kepemilikan melekat pada model data track sejak awal.
4. **Kejujuran Fungsional & Visual:** Tidak ada elemen dekoratif palsu atau metrik buatan; setiap kontrol mencerminkan state nyata.

## Accessibility & Inclusion

- Seluruh kontrol pemutar, daftar lagu, antrean, form unggah, dan navigasi wajib dapat dioperasikan penuh lewat keyboard (`Tab`, `Enter`, `Space`, pintasan pemutar yang tidak bertabrakan dengan input teks).
- Indikator fokus `:focus-visible` muncul instan dengan rasio kontras minimal 3:1.
- Rasio kontras teks utama >= 4.5:1 (teks besar/ikon >= 3:1).
- Menghormati `@media (prefers-reduced-motion: reduce)` untuk seluruh transisi dan animasi.
