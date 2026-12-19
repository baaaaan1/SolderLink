# SolderLink

[![Rilis terbaru](https://img.shields.io/github/v/release/baaaaan1/SolderLink?display_name=tag&logo=github&label=Rilis)](https://github.com/baaaaan1/SolderLink/releases/latest)
[![Status workflow rilis Windows](https://github.com/baaaaan1/SolderLink/actions/workflows/release-windows.yml/badge.svg?event=push)](https://github.com/baaaaan1/SolderLink/actions/workflows/release-windows.yml)
[![Tauri 2](https://img.shields.io/badge/Tauri-2-087E8B?logo=tauri&logoColor=white)](https://v2.tauri.app/)
[![Svelte 5](https://img.shields.io/badge/Svelte-5-C4380B?logo=svelte&logoColor=white)](https://svelte.dev/docs/svelte/overview)

SolderLink adalah aplikasi desktop Windows untuk memantau dan mendiagnosis stasiun solder ABToolkit. Aplikasi ini ditujukan untuk lini **T210, T115, T245, dan T12**. Dukungan **Live USB** saat ini tersedia untuk **T210 High-End**.

[⬇️ Unduh installer Windows x64](https://github.com/baaaaan1/SolderLink/releases/latest)

[📦 Instalasi](#instalasi) · [🔌 Penggunaan](#penggunaan) · [📚 Dokumentasi](#dokumentasi) · [🛠️ Pengembangan](#pengembangan) · [🤝 Kontribusi](#kontribusi)

## Instalasi

1. Buka rilis terbaru, lalu unduh dan jalankan installer `.exe` di bagian **Assets**. [Rilis terbaru di GitHub](https://github.com/baaaaan1/SolderLink/releases/latest)
2. Buka **SolderLink** dari menu Start. Untuk memakai bahasa panduan ini, pilih **View → Language → Bahasa Indonesia**.

[Semua rilis](https://github.com/baaaaan1/SolderLink/releases) · [Perbarui aplikasi atau beralih dari T210 Link](docs/penggunaan.md#perbarui-aplikasi)

## Penggunaan

- 🧪 **Coba tanpa stasiun.** Pilih **Koneksi → Mock** untuk mencoba grafik suhu dan daya pemanas. [Panduan simulasi](docs/penggunaan.md#coba-simulasi)
- 🔌 **Hubungkan T210 High-End.** Pilih **Koneksi → Live USB**, pilih port di **COM Ports**, lalu pilih **Sambungkan**. Aktifkan **USB Monitoring** pada stasiun untuk mengisi grafik. [Koneksi USB dan sambung ulang](docs/penggunaan.md#hubungkan-stasiun-melalui-usb)
- 📈 **Baca grafik dan versi firmware.** Di **Monitor**, buka **Diagnostics → Station** untuk melihat identitas yang dilaporkan stasiun. Pilih **Jeda** untuk menahan grafik saat perekaman berlanjut. [Grafik dan diagnostik](docs/penggunaan.md#baca-grafik-dan-diagnostik) · [Identitas firmware](docs/penggunaan.md#lihat-versi-firmware-stasiun)
- 🔄 **Perbarui firmware T210 High-End.** Pada stasiun dengan bootloader USB v3, pilih paket `.t210` resmi di tab **Firmware**. SolderLink memverifikasi paket sebelum pemasangan. [Panduan pembaruan dan pemulihan](docs/penggunaan.md#perbarui-firmware-stasiun)

## Dokumentasi

| Panduan | Isi |
| --- | --- |
| 📖 [Penggunaan](docs/penggunaan.md) | Koneksi stasiun, Monitor, pintasan keyboard, dan pembaruan. |
| 🔌 [Telemetri Live USB](docs/telemetri-usb.md) | Format frame, identitas stasiun, sumber pembacaan, dan data yang belum tersedia. |
| 🧪 [Pengujian](docs/pengujian.md) | Pemeriksaan otomatis, cuplikan telemetri, dan uji perangkat Windows. |
| 📦 [Kompilasi dan rilis Windows](docs/rilis-windows.md) | Pembuatan installer, penandatanganan, dan penerbitan rilis. |
| 🤝 [Kontribusi](CONTRIBUTING.md) | Laporan masalah, pull request, dan penyimpanan fixture. |

[Buka indeks dokumentasi](docs/README.md) untuk menuju bagian tertentu di setiap panduan.

## Pengembangan

### Prasyarat

- Git, npm, dan Node.js **22.12 atau lebih baru dalam seri 22** sesuai workflow rilis. [Rentang versi Node.js di `package.json`](package.json)
- Rust stabil dengan toolchain MSVC dan komponen `rustfmt`.
- Microsoft C++ Build Tools dengan workload **Desktop development with C++**, serta Microsoft Edge WebView2 Runtime. [Prasyarat Tauri di Windows](https://v2.tauri.app/start/prerequisites/#windows)

### Mulai cepat

Jalankan di PowerShell. Jika repositori sudah tersedia, mulai dari `npm ci` di akar proyek.

```powershell
git clone https://github.com/baaaaan1/SolderLink.git
Set-Location SolderLink
npm ci
npm run tauri dev
```

Jalankan `npm run check` dari akar proyek. Untuk Rust, jalankan `cargo fmt --check` dan `cargo test --locked` dari `src-tauri/`. [Panduan pengujian](docs/pengujian.md#pemeriksaan-otomatis) · [Buat installer lokal](docs/rilis-windows.md#kompilasi-lokal)

### Struktur proyek

| Lokasi | Isi |
| --- | --- |
| [`src/`](src/) | Antarmuka Svelte, grafik, font, dan terjemahan. |
| [`src-tauri/`](src-tauri/) | Konfigurasi Tauri dan kode Rust untuk telemetri, jendela, serta pembaruan. |
| [`src-tauri/tests/fixtures/`](src-tauri/tests/fixtures/) | Cuplikan telemetri untuk pengujian parser. |
| [`docs/`](docs/) | Dokumentasi pengguna dan pengembang. |
| [`.github/`](.github/) | Formulir issue, templat pull request, dan workflow rilis Windows. |

## Kontribusi

- 🐛 Cari laporan serupa sebelum membuka issue. [GitHub Issues](https://github.com/baaaaan1/SolderLink/issues) · [Buat laporan masalah](https://github.com/baaaaan1/SolderLink/issues/new/choose)
- 🔀 Siapkan perubahan dan catat hasil pengujian saat membuka pull request. [Panduan kontribusi](CONTRIBUTING.md)

## Lisensi aset

- Ikon Lucide dari Iconify memakai lisensi ISC. Ikon turunan Feather menyertakan lisensi MIT. [Pemberitahuan lisensi ikon](src/icons.svg).
- Roboto dan Roboto Mono memakai SIL Open Font License 1.1. [Lisensi Roboto](public/licenses/roboto-OFL.txt) · [Lisensi Roboto Mono](public/licenses/roboto-mono-OFL.txt).
