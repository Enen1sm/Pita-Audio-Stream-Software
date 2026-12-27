# Design: Pita

> **Dokumen ini adalah satu-satunya sumber kebenaran desain (*Single Source of Truth*) untuk Pita**, termasuk apabila terdapat perbedaan aturan antara skill `impeccable` dan `hallmark`.

**Status:** Terkunci untuk Fase 1+ — **Opsi C: Arsip Kaset Indie** (dipilih pengguna).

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

## 4. Sistem Terkunci (Opsi C — *Arsip Kaset Indie*)

- **Arah Terpilih:** **Opsi C — *Arsip Kaset Indie*** (Netral Sejuk *Putty* & Tinta *Deep Navy*, aksen jingga kaset).
- **Skena Fisik & Struktur Utama:**
  - Terinspirasi label kertas kaset independen dan katalog arsip rilisan komunitas.
  - **Chrome Navigasi:** Meninggalkan pola sidebar kiri permanen ala Spotify; desktop memakai **bilah navigasi atas (*top bar*)** satu baris berisi wordmark Pita, tautan tujuan utama (Beranda, Pencarian, Koleksi), bilah cari ringkas, dan tautan Akun/Unggah; perangkat mobile memakai header atas ringkas + **bilah navigasi bawah (*bottom nav*)** di atas mini player (atau di bawah mini player agar mudah dijangkau ibu jari).
  - **Permukaan & Pembatas:** Permukaan bertingkat lewat perbedaan kecerahan (`--color-paper` -> `--color-paper-2` -> `--color-paper-3`) dan garis tipis `1px` (`--color-rule`). Tanpa kartu bersarang (*card-in-card*), tanpa bayangan mengambang besar (*wide soft shadow*), tanpa gradasi ungu-biru.
- **Token CSS Final (`crates/web/styles/tokens.css`):**
  ```css
  :root {
    /* Permukaan & Tinta (OKLCH) */
    --color-paper: oklch(93.5% 0.010 215);
    --color-paper-2: oklch(89.5% 0.012 215);
    --color-paper-3: oklch(85.5% 0.014 215);
    --color-surface-elevated: oklch(96.5% 0.008 215);
    --color-ink: oklch(20% 0.025 240);
    --color-ink-2: oklch(34% 0.020 238);
    --color-muted: oklch(45% 0.018 235);
    --color-rule: oklch(80% 0.014 220);
    --color-border-control: oklch(60% 0.016 225); /* >= 3:1 terhadap surface-elevated */

    /* Sinyal & Status */
    --color-accent: oklch(51% 0.18 40);       /* Jingga kaset teruji >= 4.5:1 dgn accent-ink putih, >= 3:1 di putty */
    --color-accent-hover: oklch(46% 0.18 40);
    --color-accent-ink: oklch(98.5% 0.005 80);
    --color-focus: oklch(48% 0.20 40);
    --color-danger: oklch(50% 0.19 25);
    --color-success: oklch(48% 0.14 155);

    /* Tipografi */
    --font-sans: "Schibsted Grotesk", system-ui, -apple-system, sans-serif;
    --font-mono: "Red Hat Mono", ui-monospace, monospace;

    /* Skala Tipe Operate (rasio ~1.18, fixed rem) */
    --text-xs: 0.8125rem;   /* 13px - metadata & badge lisensi */
    --text-sm: 0.875rem;    /* 14px - label kontrol & navigasi sekunder */
    --text-md: 1rem;        /* 16px - teks isi standar */
    --text-lg: 1.1875rem;   /* 19px - subjudul / judul blok */
    --text-xl: 1.5rem;      /* 24px - judul bagian */
    --text-2xl: 2rem;       /* 32px - judul halaman */

    /* Spasi (skala konsisten) */
    --space-2xs: 4px;
    --space-xs: 8px;
    --space-sm: 12px;
    --space-md: 16px;
    --space-lg: 24px;
    --space-xl: 36px;
    --space-2xl: 56px;

    /* Kontainer & Radius */
    --container-max: 1360px;
    --radius-sm: 4px;
    --radius-md: 6px;
    --radius-pill: 999px;
    --rule-hair: 1px;

    /* Z-Index & Gerak */
    --z-base: 1;
    --z-sticky-nav: 300;
    --z-player: 350;
    --z-drawer: 400;
    --dur-micro: 120ms;
    --dur-short: 200ms;
    --ease-out: cubic-bezier(0.22, 1, 0.36, 1);
  }
  ```
- **Catatan Kontras & Skala:**
  - `--color-ink` (`L 20%`) di atas `--color-paper` (`L 93.5%`) dan `--color-paper-2` (`L 89.5%`) menghasilkan rasio kontras > 10:1.
  - `--color-accent` disetel ke `oklch(51% 0.18 40)` agar baik teks putih `--color-accent-ink` di atas tombol aksen maupun ikon/teks aksen di atas `--color-paper` sama-sama memenuhi kontras aman (>= 4.5:1 untuk teks tombol dan >= 3:1 di atas putty).
- **Komponen Inti:** Top Nav Bar, Mobile Bottom Nav, Track Index Row (tanpa kartu bersarang), Album Sleeve Item (1px frame), Persistent Transport Bar / Mini Player, Queue Drawer, License Attribution Pill, Empty / Loading / Error States.
