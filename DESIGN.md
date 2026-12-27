# Design: Pita

> **Dokumen ini adalah satu-satunya sumber kebenaran desain (*Single Source of Truth*) untuk Pita**, termasuk apabila terdapat perbedaan aturan antara skill `impeccable` dan `hallmark`.

**Status:** Draf Fase 0 — **Menunggu pengguna memilih 1 dari 3 Arah Visual** di bawah sebelum token final dikunci dan kode UI dibangun.

---

## 1. Sumber Acuan & Resolusi Konflik Skill

1. **UI Aplikasi (Mode `Operate`):** Mengacu utama pada **Impeccable** (`reference/operate.md`, `reference/craft-floor.md`). Prioritas pada keterbacaan (*scanability*), konsistensi kontrol antar halaman, kepadatan informasi yang tepat untuk daftar lagu/antrean, status lengkap tiap komponen (default, hover, focus-visible, active, disabled, loading, error, empty), serta struktur responsif yang tidak mengorbankan kejelasan tugas.
2. **Landing Page / Intro & Audit Anti-Slop:** Mengacu pada **Hallmark** (`SKILL.md` The Floor, `references/gates.md`, `references/craft.md`, `references/anatomy.md`).
3. **Aturan Penyelesaian Konflik:**
   - Pada layar kerja aplikasi (Player, Library, Queue, Search, Upload), aturan fungsional **Operate** (`impeccable`) menang atas aturan halaman pemasaran (*marketing page word budget*, *section gap 120px*, *hero viewport*) — sesuai pengecualian `--scope app` pada Hallmark sendiri.
   - Pada *Floor Rules* anti-slop (tidak ada gradasi ungu-biru, tidak ada kartu dalam kartu, tidak ada eyebrow/label kapital renggang di atas judul, tidak ada `transition: all`, tidak ada emoji sebagai ikon, wajib `:focus-visible` instan, wajib `prefers-reduced-motion`), keduanya sejalan dan berlaku mutlak di seluruh permukaan.

---

## 2. Aturan Desain Tidak Dapat Ditawar (The Floor)

- **Anti-Slop & Anti-Spotify:**
  - Dilarang memakai gradasi ungu-biru, ungu-merah muda, atau cyan menyala di latar gelap.
  - Dilarang menaruh kartu di dalam kartu (*nested cards*). Maksimal satu lapis kontainer yang jelas.
  - Dilarang memakai ikon hias di atas judul atau label *eyebrow* berjarak huruf lebar (`uppercase tracking-widest`) di atas heading.
  - Dilarang meniru palet hijau-hitam Spotify atau tata letak standar 3 kolom Spotify.
  - Dilarang memakai tanda titik tengah berturut-turut (`Artis · Album · 3:20`) sebagai pemisah universal; gunakan kolom, garis tipis, atau tata letak terstruktur.
  - Dilarang memakai emoji sebagai ikon UI. Gunakan satu set ikon SVG konsisten (mis. Lucide dengan ketebalan garis seragam).
  - Dilarang menampilkan metrik, testimoni, atau gambar palsu.
- **Warna & Kontras:**
  - Semua warna dideklarasikan di `:root` menggunakan format **OKLCH**. Dilarang menuliskan nilai warna literal (`#000`, `#fff`, hex acak) di luar blok token.
  - Kontras teks isi minimal **4.5:1**, teks besar/ikon/indikator fokus/tepi input minimal **3:1**.
  - Netral selalu diberi *tint* halus ke arah rona utama (chroma `0.005–0.015`), bukan abu-abu mati murni.
- **Tipografi:**
  - Maksimal 2 keluarga huruf utama (+ 1 keluarga *monospace* opsional khusus untuk angka durasi audio, posisi *seek*, dan kode lisensi).
  - Hindari font default generik (`Inter`, `Roboto`, `Poppins`, `DM Sans`, `Space Grotesk`, `Fraunces`).
  - Ukuran teks isi minimal `16px` (`1rem`), tombol & kontrol kerja di desktop `32–40px` dengan area sentuh minimal `44px` di perangkat sentuh.
  - Gunakan `font-variant-numeric: tabular-nums` untuk seluruh durasi lagu dan pencacah waktu agar angka tidak bergeser saat memutar.
- **Gerak & Aksesibilitas:**
  - Dilarang `transition: all` dan animasi properti tata letak (`width`, `height`, `top`, `left`). Hanya `transform` dan `opacity` (atau transisi warna mikro `120–220ms`).
  - `:focus-visible` wajib muncul instan (`transition: none` pada outline).
  - `@media (prefers-reduced-motion: reduce)` wajib menonaktifkan seluruh transisi/animasi non-esensial.
  - `overflow-x: clip` pada `html` dan `body`; tidak pernah `100vw` yang memicu gulir horizontal.
- **Responsivitas:**
  - Mendukung penuh lebar mobile (`360px–390px`), tablet (`768px`), hingga desktop lebar (`1280px–1920px` dengan kontainer terpusat & batas lebar maksimal agar tidak melebar tanpa kendali).

---

## 3. Kandidat 3 Arah Visual (Menunggu Pilihan Pengguna)

> **Catatan:** Sebelum menulis kode UI di Fase 1, pilih satu arah di bawah ini. Setelah dipilih, bagian **4. Sistem Terkunci** pada file ini akan diisi penuh sesuai pilihan Anda.

### Opsi A — *Kertas Katalog Rekaman* (Terang, Editorial Siang Hari)

- **Konsep & Skena Fisik:** Rak piringan hitam dan catatan sampul (*liner notes*) kaset di ruang dengar siang hari. Permukaan terasa seperti kertas karton hangat tak mengilap dengan pembagian garis tipis presisi.
- **Palet OKLCH (Rencana):**
  - `--color-paper`: `oklch(96% 0.008 80)` (kertas batu hangat)
  - `--color-paper-2`: `oklch(92% 0.010 78)` (panel sekunder / bar bawah)
  - `--color-ink`: `oklch(18% 0.012 75)` (tinta arang hangat)
  - `--color-muted`: `oklch(46% 0.012 75)`
  - `--color-rule`: `oklch(84% 0.010 78)`
  - `--color-accent`: `oklch(56% 0.20 28)` (*vermilion* label sisi-A kaset)
  - `--color-accent-ink`: `oklch(98% 0.005 80)`
- **Tipografi:** `Hanken Grotesk` (UI & daftar lagu, skala ketat `1.15`), `Bricolage Grotesque` (judul halaman & landing), `JetBrains Mono` (khusus timecode `02:14 / 04:08` dan tag lisensi CC).
- **Tata Letak Khas:** Tanpa kartu berbayangan; daftar lagu tampil sebagai baris katalog bergaris tipis `1px`. Halaman album/artis menempatkan sampul besar di kiri dan indeks lagu di kanan. Mini player berupa *tape transport bar* datar di bawah dengan *scrubber* presisi tinggi.
- **Trade-off Jujur:** Nuansa terang terasa tidak lazim bagi pengguna yang terbiasa pemutar musik gelap di malam hari (mode gelap opsional dapat ditambahkan di Fase 5 jika diinginkan).

### Opsi B — *Ruang Dengar Studio Malam* (Gelap Hangat, Konsol Tape Deck)

- **Konsep & Skena Fisik:** Meja kontrol *reel-to-reel* dan perangkat audio studio di pencahayaan redup. Bukan hitam pekat `#000` dengan neon hijau/ungu, melainkan *slate-charcoal* hangat bertingkat dengan satu sinyal *amber* hangat seperti lampu VU-meter analog.
- **Palet OKLCH (Rencana):**
  - `--color-paper`: `oklch(16% 0.012 65)` (dasar konsol gelap hangat)
  - `--color-paper-2`: `oklch(20% 0.014 65)` (navigasi & panel antrean)
  - `--color-paper-3`: `oklch(25% 0.014 65)` (baris aktif / kontrol)
  - `--color-ink`: `oklch(93% 0.010 75)` (putih gading lembut, nyaman di mata)
  - `--color-muted`: `oklch(68% 0.012 70)`
  - `--color-rule`: `oklch(29% 0.014 65)`
  - `--color-accent`: `oklch(76% 0.16 72)` (amber phosphor hangat)
  - `--color-accent-ink`: `oklch(16% 0.015 65)`
- **Tipografi:** `Host Grotesk` (UI kerja yang bersih dan tegas), `JetBrains Mono` atau `Atkinson Hyperlegible Mono` (khusus pencacah waktu, *bitrate*, dan badge lisensi).
- **Tata Letak Khas:** Navigasi kiri ramping (menjadi *bottom nav* di mobile), ruang utama terbagi antara katalog dan laci antrean/atribusi lisensi di sisi kanan yang bisa dilipat (*collapsible*), serta bilah *transport* bawah dengan jalur *seek* selebar layar di tepi atas bar agar mudah digeser di desktop maupun sentuhan jari.
- **Trade-off Jujur:** Pada layar sempit (< 1024px) panel antrean wajib terlipat menjadi tab/laci terpisah agar area utama tidak sesak.

### Opsi C — *Arsip Kaset Indie* (Netral Sejuk *Putty* & Tinta *Deep Navy*)

- **Konsep & Skena Fisik:** Sampul kertas kaset rumahan dan arsip rilisan komunitas musik independen — permukaan *putty* biru-abu lembut, tinta *deep slate-navy*, dan aksen jingga bakar (*burnt cassette orange*).
- **Palet OKLCH (Rencana):**
  - `--color-paper`: `oklch(93.5% 0.010 215)` (*putty* lembut)
  - `--color-paper-2`: `oklch(89.5% 0.012 215)` (panel sekunder & bar)
  - `--color-ink`: `oklch(20% 0.025 240)` (*deep navy-slate*)
  - `--color-muted`: `oklch(45% 0.018 235)`
  - `--color-rule`: `oklch(81% 0.014 220)`
  - `--color-accent`: `oklch(62% 0.19 42)` (jingga kaset)
  - `--color-accent-ink`: `oklch(98% 0.005 80)`
- **Tipografi:** `Schibsted Grotesk` (UI & judul, jelas dan modern), `Red Hat Mono` (khusus timecode & kode lisensi CC).
- **Tata Letak Khas:** Meninggalkan pola sidebar kiri Spotify sama sekali — memakai **navigasi bilah atas** (*top navigation bar*) + strip tab halaman yang rapi di desktop (dan *bottom bar* di mobile), kotak sampul berbingkai `1px` tajam (1 lapis saja), serta mini player tertambat di bawah dengan tombol kontrol berjarak lega.
- **Trade-off Jujur:** Navigasi atas tidak cocok menampung daftar panjang puluhan playlist secara permanen di chrome utama, sehingga pengelolaan playlist dipusatkan di halaman Koleksi/Library.

---

## 4. Sistem Terkunci (Diisi Setelah Pilihan Pengguna)

- **Arah Terpilih:** *[Menunggu pilihan pengguna: Opsi A / Opsi B / Opsi C]*
- **Token CSS Final (`tokens.css`):** *[Akan dikunci pada awal Fase 1 setelah arah dipilih]*
- **Komponen Inti:** *[Transport Bar / Mini Player, Track Row, Queue Drawer, Search Bar, License Badge, Upload Form, Empty/Loading/Error States]*
