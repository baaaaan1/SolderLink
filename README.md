# SolderLink

[![Rilis terbaru](https://img.shields.io/github/v/release/baaaaan1/SolderLink?display_name=tag&logo=github&label=Rilis)](https://github.com/baaaaan1/SolderLink/releases/latest)
[![Status pembuatan installer Windows](https://github.com/baaaaan1/SolderLink/actions/workflows/release-windows.yml/badge.svg?event=push)](https://github.com/baaaaan1/SolderLink/actions/workflows/release-windows.yml)
[![Tauri 2](https://img.shields.io/badge/Tauri-2-087E8B?logo=tauri&logoColor=white)](https://v2.tauri.app/)
[![Svelte 5](https://img.shields.io/badge/Svelte-5-C4380B?logo=svelte&logoColor=white)](https://svelte.dev/docs/svelte/overview)
[![Rust](https://img.shields.io/badge/Rust-stabil-343434?logo=rust&logoColor=white)](https://www.rust-lang.org/)

SolderLink adalah aplikasi desktop Windows untuk memantau suhu, daya pemanas, dan kondisi stasiun solder ABToolkit. Anda bisa meninjau grafik, memeriksa koneksi USB, dan memperbarui firmware stasiun yang kompatibel.

**Live USB** saat ini mendukung **T210 High-End**. SolderLink ditujukan untuk lini T210, T115, T245, dan T12. Gunakan **Mock** untuk mencoba Monitor tanpa perangkat.

[⬇️ **Unduh installer Windows x64**](https://github.com/baaaaan1/SolderLink/releases/latest) · [📖 Panduan penggunaan](docs/penggunaan.md) · [🐛 Laporkan masalah](https://github.com/baaaaan1/SolderLink/issues/new/choose)

[Instalasi](#instalasi) · [Penggunaan](#penggunaan) · [Dokumentasi](#dokumentasi) · [Pengembangan](#pengembangan) · [Kontribusi](#kontribusi) · [Lisensi aset](#lisensi-aset)

## Instalasi

1. Buka [rilis terbaru](https://github.com/baaaaan1/SolderLink/releases/latest) dan unduh berkas `SolderLink_<versi>_x64-setup.exe` dari bagian **Assets**.
2. Jalankan installer, lalu buka **SolderLink** dari menu Start.
3. Pilih **View → Language → Bahasa Indonesia**. Aplikasi menyimpan pilihan bahasa untuk sesi berikutnya.

[Semua rilis](https://github.com/baaaaan1/SolderLink/releases) · [Perbarui aplikasi atau beralih dari T210 Link](docs/penggunaan.md#perbarui-aplikasi)

## Penggunaan

| Tujuan | Langkah awal |
| --- | --- |
| 🧪 [Coba simulasi](docs/penggunaan.md#coba-simulasi) | Pilih **Koneksi → Mock** untuk melihat grafik suhu dan daya pemanas tanpa stasiun. |
| 🔌 [Hubungkan T210 High-End](docs/penggunaan.md#hubungkan-stasiun-melalui-usb) | Aktifkan **USB Monitoring** di stasiun. Di SolderLink, pilih **Koneksi → Live USB**, pilih port di **COM Ports**, lalu klik **Sambungkan**. |
| 📈 [Tinjau grafik](docs/penggunaan.md#baca-grafik-dan-diagnostik) | Grafik menampilkan hingga 120 detik riwayat. Pilih **Jeda** untuk membekukan tampilan sambil tetap merekam data. |
| 🏷️ [Lihat versi firmware](docs/penggunaan.md#lihat-versi-firmware-stasiun) | Buka **Monitor → Diagnostics → Station**. Jika stasiun mengirim nama kalibrasi dan versi, keduanya tampil bersama, misalnya **Nepto v1**. |
| 🔄 [Perbarui firmware stasiun](docs/penggunaan.md#perbarui-firmware-stasiun) | Untuk T210 High-End dengan bootloader USB v3, buka **Firmware** dan pilih paket resmi `.t210` v3 bertanda tangan. |

> [!TIP]
> Setelah memasang ulang kabel USB, pilih **Koneksi → Segarkan**, periksa nomor COM, lalu pilih **Sambungkan**. [Cara menyambungkan kembali](docs/penggunaan.md#sambungkan-kembali)

## Dokumentasi

- 📖 **Pengguna** · [Panduan penggunaan](docs/penggunaan.md) · [Pintasan keyboard](docs/penggunaan.md#pintasan-keyboard) · [Pemulihan USB](docs/penggunaan.md#pemulihan-usb)
- 🔌 **Telemetri** · [Format frame](docs/telemetri-usb.md#format-yang-didukung) · [Identitas stasiun](docs/telemetri-usb.md#identitas-stasiun) · [Status data di Monitor](docs/telemetri-usb.md#kapan-data-muncul-di-monitor)
- 🛠️ **Pengembang** · [Pengujian](docs/pengujian.md) · [Kompilasi dan rilis Windows](docs/rilis-windows.md) · [Indeks dokumentasi](docs/README.md)

## Pengembangan

### Prasyarat

- Git, npm, dan Node.js **22.12 atau lebih baru dalam seri 22** untuk mengikuti lingkungan rilis. [Versi Node.js yang didukung proyek](package.json)
- Rust stabil dengan toolchain MSVC dan komponen `rustfmt`.
- Microsoft C++ Build Tools dengan workload **Desktop development with C++** dan Microsoft Edge WebView2 Runtime. [Prasyarat Tauri di Windows](https://v2.tauri.app/start/prerequisites/#windows)

### Mulai cepat

Jalankan perintah berikut di PowerShell. Jika repositori sudah ada, buka direktori proyek dan mulai dari `npm ci`.

```powershell
git clone https://github.com/baaaaan1/SolderLink.git
Set-Location SolderLink
npm ci
npm run tauri dev
```

Perintah `npm run tauri dev` membuka aplikasi desktop. Di Windows, versi dev memakai profil WebView2 tersendiri untuk menyimpan pilihan bahasa dan tema.

| Tugas | Perintah | Direktori |
| --- | --- | --- |
| Periksa Svelte dan TypeScript | `npm run check` | Akar repositori |
| Uji identitas firmware dan pergantian stasiun | `node --experimental-strip-types --test tests/firmware-identity.test.mjs` | Akar repositori |
| Periksa format Rust | `cargo fmt --check` | `src-tauri/` |
| Jalankan tes Rust | `cargo test --locked` | `src-tauri/` |
| Buat installer Windows | `npm run tauri build` | Akar repositori |

Pemasangan firmware lewat USB pada build lokal memerlukan kunci publik firmware T210. [Konfigurasi build lokal](docs/rilis-windows.md#kompilasi-lokal)

### Struktur proyek

| Lokasi | Isi |
| --- | --- |
| [`src/`](src/) | Antarmuka Svelte, grafik, dan terjemahan. |
| [`src-tauri/src/`](src-tauri/src/) | Kode Rust untuk USB, telemetri, jendela, dan pembaruan. |
| [`src-tauri/tauri.conf.json`](src-tauri/tauri.conf.json) | Konfigurasi Tauri, jendela, dan installer. |
| [`tests/`](tests/) · [`src-tauri/tests/fixtures/`](src-tauri/tests/fixtures/) | Tes frontend dan cuplikan telemetri untuk pengujian parser. |
| [`docs/`](docs/) · [`.github/`](.github/) | Panduan, templat kontribusi, dan workflow rilis Windows. |

## Kontribusi

- 🐛 Cari laporan serupa, lalu sertakan langkah reproduksi dan versi aplikasi saat melaporkan masalah. [GitHub Issues](https://github.com/baaaaan1/SolderLink/issues) · [Formulir laporan](https://github.com/baaaaan1/SolderLink/issues/new/choose)
- 🔀 Buat branch dari `main`, uji perubahan, lalu sertakan hasilnya dalam pull request. [Panduan kontribusi](CONTRIBUTING.md)

## Lisensi aset

- Ikon Lucide dari Iconify memakai lisensi ISC. Ikon turunan Feather menyertakan lisensi MIT. [Pemberitahuan lisensi ikon](src/icons.svg)
- Roboto dan Roboto Mono memakai SIL Open Font License 1.1. [Lisensi Roboto](public/licenses/roboto-OFL.txt) · [Lisensi Roboto Mono](public/licenses/roboto-mono-OFL.txt)
