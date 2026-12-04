# T210 Link

**T210 Link** adalah aplikasi desktop Windows untuk memantau stasiun solder **ABToolkit T210 High-End**. Baca telemetri stasiun lewat **Live USB** atau coba **Mock** untuk melihat simulasi tanpa perangkat.

[![Unduhan Windows di GitHub Releases](https://img.shields.io/badge/Unduhan-Windows-0078D4?style=flat-square&logo=github&logoColor=white)](https://github.com/baaaaan1/T210-Link/releases)
[![Tauri 2](https://img.shields.io/badge/Tauri-2-087E8B?style=flat-square&logo=tauri&logoColor=white)](https://v2.tauri.app/)
[![Svelte 5](https://img.shields.io/badge/Svelte-5-C4380B?style=flat-square&logo=svelte&logoColor=white)](https://svelte.dev/docs/svelte/overview)
[![TypeScript](https://img.shields.io/badge/TypeScript-3178C6?style=flat-square&logo=typescript&logoColor=white)](https://www.typescriptlang.org/docs/)
[![Rust](https://img.shields.io/badge/Rust-854D2A?style=flat-square&logo=rust&logoColor=white)](https://doc.rust-lang.org/book/)

[📦 Instalasi](#instalasi) · [🔌 Penggunaan](#penggunaan) · [🛠️ Pengembangan](#pengembangan) · [📚 Dokumentasi](#dokumentasi) · [🤝 Kontribusi](#kontribusi)

## Instalasi

Buka [GitHub Releases](https://github.com/baaaaan1/T210-Link/releases) dan unduh installer **NSIS x64** dari bagian **Assets** pada rilis yang ingin dipasang. Jalankan berkas `.exe`, lalu buka **T210 Link** dari menu Start. Jika installer belum tersedia, ikuti [panduan menjalankan aplikasi dari sumber](#mulai-cepat).

> [!NOTE]
> Pembaruan melalui **Bantuan → Periksa Update…** berlaku untuk aplikasi desktop. Pembaruan firmware stasiun melalui USB masih dalam rencana.

## Penggunaan

Bahasa antarmuka bawaan adalah bahasa Inggris. Untuk mengikuti nama menu di panduan ini, pilih **View → Language → Bahasa Indonesia**. Pilihan bahasa tersimpan dan langsung berlaku.

### Coba simulasi

Aplikasi membuka **Monitor** dalam mode **Live USB**. Pilih **Koneksi → Mock** untuk mencoba simulasi **Actual**, **Setpoint**, dan **Power** pada 5 Hz. Simulasi mencakup pemanasan, siaga, tidur, gangguan, data kedaluwarsa, dan putus koneksi. Riwayat grafik dimulai ulang saat sumber data berubah.

### Hubungkan stasiun melalui USB

1. Sambungkan stasiun dengan firmware yang mengirim telemetri `main_off_only`. Pastikan **USB Monitoring** di halaman **General** pada stasiun aktif.
2. Pilih **Koneksi → Live USB**, lalu pilih port stasiun di **Koneksi → COM Ports**. Aplikasi memilih port secara otomatis jika hanya satu port terdeteksi. Pilih **Segarkan** jika daftar port perlu diperbarui.
3. Pilih **Koneksi → Sambungkan** dan buka **Monitor**. Indikator berubah dari **Menunggu Data** ke **Terhubung** setelah frame valid diterima. Jika koneksi bermasalah, buka **Diagnostics** dan periksa **USB Error**.

Setelah memasang ulang kabel, pilih **Segarkan**, periksa nomor COM, lalu pilih **Sambungkan**. Untuk menyambung kembali ke nomor COM yang sama secara otomatis, aktifkan **Koneksi → Sambung Ulang Otomatis**. Opsi ini nonaktif secara bawaan dan pilihannya tersimpan. Pilih **Putuskan Koneksi** sebelum mengganti port atau untuk menghentikan percobaan sambung ulang.

### Baca grafik dan diagnostik

- Grafik **Actual**, **Setpoint**, dan **Power** menampilkan hingga 120 detik pada sumbu waktu yang sama. Pilih **Jeda** untuk membekukan grafik dan angka pembacaan. Status koneksi dan perekaman tetap berjalan, termasuk saat tab **Firmware** terbuka. Pilih **Lanjutkan** untuk kembali ke data terbaru.
- Buka **Diagnostics** dari tombol di sebelah **Jeda**. Panel di sisi kanan dapat digulir sendiri. Aplikasi melebarkan jendela kecil jika ruang layar cukup. Saat panel ditutup, lebar awal dipulihkan jika Anda belum mengubahnya.
- Pada **Mock**, grup **Capture** menampilkan durasi riwayat dan laju sampel. Pada **Live USB**, panel dapat menampilkan estimasi tegangan suplai. Frame pasangan `t210_ui` menyediakan pembacaan Nextion dan informasi baca-saja seperti pengaturan standby, buzzer, mode daya, dan memori M1–M5.
- Pembacaan yang belum tersedia tampil sebagai `—`. Grafik menampilkan celah saat sampel hilang atau kedaluwarsa. Rincian status, sumber pengukuran, dan format yang didukung ada di [referensi telemetri USB](docs/telemetri-usb.md).

### Atur tampilan

- Buka **Tampilan** untuk memilih tema **Sistem**, **Terang**, atau **Gelap**. Pilih **Ukuran Jendela** untuk memakai **Mini** (420 × 320), **Ringkas** (640 × 480), **Bawaan** (1120 × 800), atau **Besar** (1440 × 900). Ukuran memakai piksel logis dan menyesuaikan area kerja serta skala DPI monitor.
- Saat jendela sempit, buka menu **⋯** untuk mengakses **Koneksi**, **Tampilan**, dan **Bantuan**. Gunakan **Tab** untuk memfokuskan menu, tombol panah untuk berpindah, **Enter** untuk memilih, dan **Esc** untuk kembali satu tingkat. Saat menu utama tertutup, fokus kembali ke tombol pembuka.
- Aplikasi menyimpan ukuran dan posisi normal jendela di `%LOCALAPPDATA%\id.abtoolkit.t210-link\window-placement.json` saat ditutup.

### Perbarui aplikasi

Jika memasang aplikasi dari rilis yang mendukung pembaruan, buka **Bantuan → Periksa Update…** untuk melihat versi baru dan catatan rilis. Pilih **Download**, lalu **Install dan Restart** saat siap. Pemasangan menghentikan perekaman telemetri dan membuka kembali aplikasi. Pengguna versi `0.1.0` perlu memasang installer yang mendukung fitur ini secara manual. Nomor versi yang terpasang ada di **Bantuan → Tentang**.

## Pengembangan

### Prasyarat

- Git dan Node.js **22.12 atau lebih baru dalam seri 22**, beserta npm. Rentang versi Node.js lain yang didukung tercantum di [package.json](package.json).
- Rust stable dengan toolchain MSVC dan komponen `rustfmt`.
- Microsoft C++ Build Tools dengan workload **Desktop development with C++**, serta Microsoft Edge WebView2 Runtime. [Prasyarat Tauri di Windows](https://v2.tauri.app/start/prerequisites/#windows).

### Mulai cepat

Jalankan perintah berikut di PowerShell. Jika repositori sudah tersedia, jalankan kedua perintah `npm` dari direktori proyek.

```powershell
git clone https://github.com/baaaaan1/T210-Link.git
Set-Location T210-Link
npm ci
npm run tauri dev
```

### Struktur proyek

| Lokasi | Isi |
| --- | --- |
| [`src/`](src/) | Antarmuka Svelte, grafik, pilihan bahasa, dan interaksi pengguna. |
| [`src-tauri/src/`](src-tauri/src/) | Simulasi, koneksi serial, parser telemetri, pengelolaan jendela, dan pembaruan aplikasi. |
| [`src-tauri/tests/fixtures/`](src-tauri/tests/fixtures/) | Contoh keluaran perangkat untuk tes parser. |
| [`docs/`](docs/) | Referensi telemetri, panduan pengujian, serta panduan kompilasi dan rilis. |
| [`.github/`](.github/) | Templat kolaborasi dan workflow rilis Windows. |

Rust membaca data serial di thread terpisah dan mengirim telemetri ke Svelte melalui Tauri Channels. Konfigurasi aplikasi dan izin jendela tersedia di [tauri.conf.json](src-tauri/tauri.conf.json) dan [main-window.json](src-tauri/capabilities/main-window.json).

## Dokumentasi

| Panduan | Isi |
| --- | --- |
| [Telemetri USB](docs/telemetri-usb.md) | Format `main_off_only` dan `t210_ui`, contoh frame, dan aturan pembacaan. |
| [Pengujian](docs/pengujian.md) | Perintah pemeriksaan, sumber fixture, dan catatan uji Windows. |
| [Kompilasi dan rilis Windows](docs/rilis-windows.md) | Build lokal, installer NSIS, dan penerbitan pembaruan lewat GitHub Releases. |

## Kontribusi

Gunakan [GitHub Issues](https://github.com/baaaaan1/T210-Link/issues) untuk melaporkan masalah. Ikuti [panduan kontribusi](CONTRIBUTING.md) untuk menyiapkan perubahan, menjalankan pemeriksaan, dan membuka pull request. Aturan arsitektur dan verifikasi perangkat tercantum di [AGENTS.md](AGENTS.md).

## Lisensi ikon

Antarmuka menggunakan ikon Lucide dari Iconify. Pemberitahuan hak cipta dan lisensi ISC, beserta lisensi MIT untuk ikon turunan Feather, tercantum di [aset ikon lokal](src/icons.svg). [Katalog Iconify](https://icon-sets.iconify.design/lucide/) · [Lisensi Lucide](https://lucide.dev/license/).
