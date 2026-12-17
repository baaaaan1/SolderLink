# SolderLink

SolderLink adalah aplikasi desktop Windows untuk memantau dan mendiagnosis stasiun solder ABToolkit. Aplikasi ini ditujukan untuk lini **T210, T115, T245, dan T12**. **Live USB** saat ini mendukung **T210 High-End**.

[![Unduh untuk Windows x64](https://img.shields.io/badge/Unduh-Windows%20x64-0078D4?style=flat-square&logo=github&logoColor=white)](https://github.com/baaaaan1/SolderLink/releases/latest)
[![Tauri 2](https://img.shields.io/badge/Tauri-2-087E8B?style=flat-square&logo=tauri&logoColor=white)](https://v2.tauri.app/)
[![Svelte 5](https://img.shields.io/badge/Svelte-5-C4380B?style=flat-square&logo=svelte&logoColor=white)](https://svelte.dev/docs/svelte/overview)
[![Status workflow rilis Windows](https://github.com/baaaaan1/SolderLink/actions/workflows/release-windows.yml/badge.svg)](https://github.com/baaaaan1/SolderLink/actions/workflows/release-windows.yml)

[📦 Instalasi](#instalasi) · [🔌 Penggunaan](#penggunaan) · [🛠️ Pengembangan](#pengembangan) · [📚 Dokumentasi](#dokumentasi) · [🤝 Kontribusi](#kontribusi)

## Instalasi

1. Buka [rilis terbaru](https://github.com/baaaaan1/SolderLink/releases/latest) atau pilih versi lain dari [daftar rilis](https://github.com/baaaaan1/SolderLink/releases).
2. Di bagian **Assets**, unduh dan jalankan installer **NSIS x64** (`.exe`).
3. Buka **SolderLink** dari menu Start. Untuk mengganti bahasa, pilih **View → Language → Bahasa Indonesia**.

Jika installer belum tersedia, ikuti [langkah menjalankan aplikasi dari kode sumber](#mulai-cepat). Jika masih memakai T210 Link, lihat [panduan beralih ke SolderLink](docs/penggunaan.md#perbarui-aplikasi).

## Penggunaan

| Fitur | Langkah awal |
| --- | --- |
| **Mock** | Pilih **Koneksi → Mock** untuk mencoba grafik suhu dan daya pemanas tanpa perangkat. |
| **Live USB** | Aktifkan **USB Monitoring** pada T210 High-End. Pilih **Koneksi → Live USB**, pilih port di **COM Ports**, lalu pilih **Sambungkan**. |
| **Diagnostics** | Di tab **Monitor**, buka **Diagnostics** untuk melihat metrik stasiun dan pesan koneksi. Panel menyesuaikan tata letak dengan ukuran jendela. [Grafik dan diagnostik](docs/penggunaan.md#baca-grafik-dan-diagnostik) |
| **Pembaruan aplikasi** | Pada rilis yang mendukung pembaruan otomatis, pilih **Bantuan → Periksa Update…**. [Panduan pembaruan aplikasi](docs/penggunaan.md#perbarui-aplikasi) |
| **Firmware stasiun** | Siapkan bootloader USB v3, paket `.t210` v3 bertanda tangan, dan kunci publik yang sesuai. [Panduan pembaruan firmware](docs/penggunaan.md#perbarui-firmware-stasiun) |

## Pengembangan

### Prasyarat

- Git dan npm dengan Node.js **22.12 atau lebih baru dalam seri 22**, sesuai workflow rilis. [Versi Node.js lain yang didukung](package.json).
- Rust stabil dengan toolchain MSVC dan komponen `rustfmt`.
- Microsoft C++ Build Tools dengan workload **Desktop development with C++**, serta Microsoft Edge WebView2 Runtime. [Prasyarat Tauri di Windows](https://v2.tauri.app/start/prerequisites/#windows).

### Mulai cepat

Jalankan di PowerShell. Jika repositori sudah tersedia, mulai dari `npm ci` di akar proyek.

```powershell
git clone https://github.com/baaaaan1/SolderLink.git
Set-Location SolderLink
npm ci
npm run tauri dev
```

Sebelum mengajukan perubahan, jalankan [pemeriksaan otomatis](docs/pengujian.md#pemeriksaan-otomatis) yang sesuai.

### Struktur proyek

| Lokasi | Isi |
| --- | --- |
| [`src/`](src/) | Antarmuka Svelte, grafik, aset font, dan pilihan bahasa. |
| [`src-tauri/`](src-tauri/) | Kode Rust untuk simulasi, koneksi serial, jendela, pembaruan aplikasi, dan pembaruan firmware. |
| [`src-tauri/tests/fixtures/`](src-tauri/tests/fixtures/) | Cuplikan telemetri untuk tes parser. |
| [`public/licenses/`](public/licenses/) | Berkas lisensi font yang disertakan dalam build. |
| [`docs/`](docs/) | Panduan pengguna dan pengembang. |
| [`.github/`](.github/) | Formulir issue, templat pull request, dan workflow rilis Windows. |

## Dokumentasi

- 📖 [Panduan penggunaan](docs/penggunaan.md) untuk koneksi stasiun, tampilan, dan pembaruan.
- 🔌 [Referensi telemetri USB](docs/telemetri-usb.md) untuk format frame dan sumber pengukuran.
- 🧪 [Panduan pengujian](docs/pengujian.md) untuk tes otomatis dan verifikasi perangkat.
- 📦 [Panduan kompilasi dan rilis Windows](docs/rilis-windows.md) untuk membuat installer.

[Buka indeks dokumentasi](docs/README.md) untuk tautan ke bagian yang paling sering dipakai.

## Kontribusi

- 🐛 Cari laporan serupa di [GitHub Issues](https://github.com/baaaaan1/SolderLink/issues) atau [buat laporan baru](https://github.com/baaaaan1/SolderLink/issues/new/choose).
- 🔀 Ikuti [panduan kontribusi](CONTRIBUTING.md) untuk menyiapkan perubahan dan mengajukan pull request.

## Lisensi aset

- Ikon Lucide dari Iconify memakai lisensi ISC. Ikon turunan Feather menyertakan lisensi MIT. [Pemberitahuan lisensi ikon](src/icons.svg).
- Roboto dan Roboto Mono memakai SIL Open Font License 1.1. [Lisensi Roboto](public/licenses/roboto-OFL.txt) · [Lisensi Roboto Mono](public/licenses/roboto-mono-OFL.txt).
