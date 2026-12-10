# SolderLink

**SolderLink** adalah aplikasi desktop Windows untuk lini stasiun solder ABToolkit, yang mencakup **T210, T115, T245, dan T12**. **Live USB** saat ini mendukung **T210 High-End**. Pilih **Mock** untuk mencoba monitor tanpa perangkat.

[![Unduhan Windows](https://img.shields.io/badge/Unduhan-Windows-0078D4?style=flat-square&logo=github&logoColor=white)](https://github.com/baaaaan1/SolderLink/releases)
[![Tauri 2](https://img.shields.io/badge/Tauri-2-087E8B?style=flat-square&logo=tauri&logoColor=white)](https://v2.tauri.app/)
[![Svelte 5](https://img.shields.io/badge/Svelte-5-C4380B?style=flat-square&logo=svelte&logoColor=white)](https://svelte.dev/docs/svelte/overview)
[![TypeScript](https://img.shields.io/badge/TypeScript-3178C6?style=flat-square&logo=typescript&logoColor=white)](https://www.typescriptlang.org/docs/)
[![Rust](https://img.shields.io/badge/Rust-854D2A?style=flat-square&logo=rust&logoColor=white)](https://doc.rust-lang.org/book/)

[📦 Instalasi](#instalasi) · [🔌 Penggunaan](#penggunaan) · [🛠️ Pengembangan](#pengembangan) · [📚 Dokumentasi](#dokumentasi) · [🤝 Kontribusi](#kontribusi)

## Instalasi

1. Buka [GitHub Releases](https://github.com/baaaaan1/SolderLink/releases) dan pilih rilis yang ingin dipasang.
2. Di bagian **Assets**, unduh installer **NSIS x64** (`.exe`).
3. Jalankan installer, lalu buka **SolderLink** dari menu Start.

Rilis lama `v0.1.1` masih terpasang dengan nama **T210 Link**.

Jika installer SolderLink belum tersedia, ikuti langkah [menjalankan aplikasi dari sumber](#mulai-cepat).

## Penggunaan

Untuk menggunakan antarmuka berbahasa Indonesia, pilih **View → Language → Bahasa Indonesia**.

| Tujuan | Langkah awal |
| --- | --- |
| Coba monitor tanpa perangkat | Pilih **Koneksi → Mock** untuk melihat simulasi suhu dan daya pemanas. |
| Pantau stasiun melalui USB | Aktifkan **USB Monitoring** pada stasiun. Pilih **Koneksi → Live USB**, port di **COM Ports**, lalu **Sambungkan**. |
| Periksa pembacaan dan koneksi | Buka **Diagnostics** dari **Monitor**. Pembacaan yang belum tersedia ditampilkan sebagai `—`. |
| Perbarui aplikasi desktop | Pada rilis yang mendukung pembaruan aplikasi, pilih **Bantuan → Periksa Update…**. |
| Perbarui firmware stasiun | Buka **Firmware** jika stasiun memakai bootloader USB T210 yang kompatibel dan Anda memiliki paket `.t210` untuk stasiun tersebut. |

Langkah sambung ulang, pengaturan grafik, dan pemulihan pembaruan stasiun tersedia di [panduan penggunaan](docs/penggunaan.md).

## Pengembangan

### Prasyarat

- Git, npm, dan Node.js **22.12+ dalam seri 22** seperti yang dipakai workflow rilis. Rentang lain yang didukung tercantum di [package.json](package.json).
- Rust stable dengan toolchain MSVC dan komponen `rustfmt`.
- Microsoft C++ Build Tools dengan workload **Desktop development with C++**, serta Microsoft Edge WebView2 Runtime. [Prasyarat Tauri di Windows](https://v2.tauri.app/start/prerequisites/#windows).

### Mulai cepat

Jalankan perintah berikut di PowerShell. Jika repositori sudah tersedia, jalankan kedua perintah `npm` dari direktori proyek.

```powershell
git clone https://github.com/baaaaan1/SolderLink.git
Set-Location SolderLink
npm ci
npm run tauri dev
```

### Struktur proyek

| Lokasi | Isi |
| --- | --- |
| [`src/`](src/) | Antarmuka Svelte, grafik, dan pilihan bahasa. |
| [`src-tauri/src/`](src-tauri/src/) | Simulasi, koneksi serial, parser, pengelolaan jendela, serta pembaruan aplikasi dan firmware stasiun. |
| [`src-tauri/tests/fixtures/`](src-tauri/tests/fixtures/) | Contoh keluaran perangkat untuk tes parser. |
| [`docs/`](docs/) | Panduan penggunaan, referensi teknis, pengujian, dan rilis. |
| [`.github/`](.github/) | Formulir issue, templat pull request, dan workflow rilis Windows. |

Rust membaca data serial di thread terpisah dan mengirim telemetri ke Svelte melalui Tauri Channels. Lihat [konfigurasi aplikasi](src-tauri/tauri.conf.json) dan [izin jendela utama](src-tauri/capabilities/main-window.json).

## Dokumentasi

| Panduan | Isi |
| --- | --- |
| [📖 Penggunaan](docs/penggunaan.md) | Simulasi, koneksi USB, grafik, dan pembaruan. |
| [🔌 Telemetri USB](docs/telemetri-usb.md) | Format `main_off_only` dan `t210_ui`, contoh frame, dan aturan pembacaan. |
| [🧪 Pengujian](docs/pengujian.md) | Perintah pemeriksaan, sumber fixture, dan langkah uji Windows. |
| [📦 Kompilasi dan rilis Windows](docs/rilis-windows.md) | Build lokal, installer NSIS, dan penerbitan pembaruan melalui GitHub Releases. |

## Kontribusi

Cari atau laporkan masalah melalui [GitHub Issues](https://github.com/baaaaan1/SolderLink/issues). Untuk mengajukan perubahan, ikuti [panduan kontribusi](CONTRIBUTING.md).

## Lisensi ikon

Antarmuka memakai ikon Lucide dari Iconify. Pemberitahuan hak cipta dan lisensi ISC, beserta lisensi MIT untuk ikon turunan Feather, tercantum di [aset ikon lokal](src/icons.svg). [Katalog Iconify](https://icon-sets.iconify.design/lucide/) · [Lisensi Lucide](https://lucide.dev/license/).
