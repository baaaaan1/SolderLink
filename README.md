# T210 Link

**T210 Link** adalah aplikasi desktop Windows untuk memantau stasiun solder **ABToolkit T210 High-End**. Gunakan **Live USB** untuk membaca diagnostik perangkat atau **Mock** untuk mencoba monitor tanpa stasiun.

[![Platform Windows](https://img.shields.io/badge/Platform-Windows-0F6CBD?style=flat-square)](#prasyarat)
[![Tauri v2](https://img.shields.io/badge/Tauri-v2-087E8B?style=flat-square&logo=tauri&logoColor=white)](https://v2.tauri.app/)
[![Svelte 5](https://img.shields.io/badge/Svelte-5-C4380B?style=flat-square&logo=svelte&logoColor=white)](https://svelte.dev/docs/svelte/overview)
[![TypeScript](https://img.shields.io/badge/TypeScript-3178C6?style=flat-square&logo=typescript&logoColor=white)](https://www.typescriptlang.org/docs/)
[![Rust](https://img.shields.io/badge/Rust-854D2A?style=flat-square&logo=rust&logoColor=white)](https://doc.rust-lang.org/book/)

[✨ Fitur](#fitur) · [🚀 Mulai cepat](#mulai-cepat) · [🔌 Penggunaan](#penggunaan) · [📦 Kompilasi Windows](#kompilasi-windows) · [🧩 Struktur proyek](#struktur-proyek) · [🧪 Pengujian](docs/pengujian.md) · [🤝 Kontribusi](#kontribusi)

## Fitur

| Fitur | Kemampuan |
| --- | --- |
| **Mock** | Simulasi **Tip Temp**, **Setpoint**, dan **Heater Duty** pada 5 Hz. Simulasi mencakup pemanasan, siaga, tidur, gangguan, data kedaluwarsa, dan putus koneksi. |
| **Live USB** | Grafik **Tip ADC** dari `pa0_mean` firmware `main_off_only`. Panel **Diagnostics** juga menampilkan estimasi tegangan suplai dan suhu NTC jika tersedia. |
| **Riwayat** | Grafik hingga 120 detik dengan sumbu waktu bersama. Interval penanda waktu menyesuaikan lebar grafik. |
| **Jendela** | Pilihan tema, empat pilihan ukuran jendela, dan pemulihan posisi saat aplikasi dibuka kembali. |

> [!NOTE]
> Pada mode **Live USB**, **Tip Temp**, **Setpoint**, **Heater Duty**, dan **Status** tampil sebagai `—`. Pembaruan firmware melalui USB belum tersedia.

## Mulai cepat

### Prasyarat

- Git untuk mengambil repositori.
- Node.js 22.12 atau lebih baru dalam seri 22, beserta npm. Versi lain yang didukung tercantum di [package.json](package.json).
- Rust stable dengan toolchain MSVC dan komponen `rustfmt`.
- Microsoft C++ Build Tools dengan workload **Desktop development with C++**, serta Microsoft Edge WebView2 Runtime. [Panduan prasyarat Windows untuk Tauri](https://v2.tauri.app/start/prerequisites/#windows).

### Jalankan dari sumber

Buka PowerShell untuk mengunduh repositori dan menjalankan aplikasi. Jika repositori sudah tersedia, jalankan dua perintah `npm` dari direktori proyek.

```powershell
git clone https://github.com/baaaaan1/T210-Link.git
Set-Location T210-Link
npm ci
npm run tauri dev
```

## Penggunaan

### Coba simulasi

Aplikasi membuka **Monitor** dalam mode **Mock**. Untuk kembali dari Live USB ke simulasi, pilih **Connection → Mock**. Riwayat grafik dimulai ulang saat sumber data berubah.

### Hubungkan stasiun melalui USB

1. Sambungkan stasiun yang menjalankan firmware `main_off_only` ke PC melalui USB.
2. Pilih **Connection → Live USB** untuk memindai port. Jika hanya ada satu port, aplikasi memilihnya secara otomatis.
3. Pilih port stasiun melalui **Connection → COM Ports**. Nama perangkat muncul di samping nomor COM jika tersedia. Gunakan **Connection → Refresh** untuk memindai ulang.
4. Pilih **Connection → Connect**, lalu buka **Monitor**. Indikator di samping nama port berubah dari **Waiting for Data** ke **Connected** setelah frame valid diterima. Buka **Diagnostics** untuk melihat pembacaan dan detail **USB Error** jika muncul.

Untuk mengganti port, pilih **Connection → Disconnect** terlebih dahulu. Setelah memasang kembali kabel yang tercabut, pilih **Refresh**, periksa port, lalu pilih **Connect** lagi. Parser mengabaikan CSV dari T210 Connect lama. [Contoh frame USB](src-tauri/tests/fixtures).

### Gunakan monitor

- Pilih **Pause View** untuk membekukan grafik dan angka pembacaan. Indikator koneksi dan pengambilan sampel tetap berjalan, termasuk saat tab **Firmware** terbuka. Pilih **Resume View** untuk kembali ke data terbaru.
- Buka atau tutup **Diagnostics** dari judul panel. Pada jendela lebar, panel yang terbuka berada di samping grafik. Pada jendela sempit, panel berada di bawah grafik.
- Grafik menampilkan celah saat sampel hilang atau kedaluwarsa. Saat tampilan berjalan, pembacaan **Live USB** dikosongkan jika data kedaluwarsa atau port terputus.

### Atur jendela dan tema

- Pilih **Monitor** atau **Firmware** di bilah judul untuk berpindah tampilan. Saat jendela sempit, buka **⋯** untuk mengakses **Connection**, **View**, dan **Help**.
- Pilih **System**, **Light**, atau **Dark** dari menu **View**. Aplikasi mengingat pilihan tema. Versi aplikasi tersedia di **Help → About**.
- Pilih **View → Window Size** untuk mengatur ukuran. Aplikasi menyesuaikan ukuran dengan area kerja dan skala DPI monitor.

| Pilihan | Ukuran (piksel logis) |
| --- | --- |
| **Mini** | 420 × 320 |
| **Compact** | 640 × 480 |
| **Default** | 1120 × 800 |
| **Large** | 1440 × 900 |

Tekan **Tab** untuk memfokuskan menu, tombol panah untuk berpindah, dan **Enter** untuk memilih. **Esc** kembali satu tingkat dan mengembalikan fokus ke tombol pembuka menu ketika menu utama tertutup.

Aplikasi menyimpan ukuran dan posisi normal jendela saat ditutup, di `%LOCALAPPDATA%\id.abtoolkit.t210-link\window-placement.json`.

## Kompilasi Windows

Jalankan dari direktori proyek setelah `npm ci`.

| Target | Perintah | Lokasi hasil |
| --- | --- | --- |
| Installer NSIS | `npm run tauri build` | `src-tauri/target/release/bundle/nsis/` |
| Aplikasi debug dengan aset tertanam | `npm run tauri build -- --debug --no-bundle` | `src-tauri/target/debug/t210-link.exe` |

## Struktur proyek

Rust mengelola pembacaan serial di thread terpisah dan mengirim telemetri melalui Tauri Channels. Svelte dan TypeScript mengelola grafik dan interaksi, serta memanggil perintah Tauri untuk mengatur koneksi dan jendela.

| Lokasi | Isi |
| --- | --- |
| [`src/`](src/) | Tampilan Monitor dan Firmware, grafik, bilah judul, dan ikon. |
| [`src-tauri/src/`](src-tauri/src/) | Simulasi, koneksi USB, parser frame, dan pengelolaan jendela. |
| [`src-tauri/tests/fixtures/`](src-tauri/tests/fixtures/) | Contoh keluaran USB untuk tes parser. |
| [Konfigurasi Tauri](src-tauri/tauri.conf.json) · [Izin jendela utama](src-tauri/capabilities/main-window.json) | Pengaturan jendela, installer NSIS, dan izin kontrol jendela. |

## Kontribusi

- [Panduan kontribusi](CONTRIBUTING.md) menjelaskan cara melaporkan masalah dan mengajukan pull request.
- [Pengujian](docs/pengujian.md) memuat perintah pemeriksaan, asal fixture telemetri, dan catatan verifikasi Windows.
- [Panduan arsitektur](AGENTS.md) memuat batas tanggung jawab backend dan frontend, kontrak telemetri, dan verifikasi perangkat.
