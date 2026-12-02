# T210 Link

[![Platform Windows](https://img.shields.io/badge/Platform-Windows-0F6CBD?style=flat-square)](#mulai-cepat)
[![Tauri v2](https://img.shields.io/badge/Tauri-v2-087E8B?style=flat-square&logo=tauri&logoColor=white)](https://v2.tauri.app/)
[![Svelte 5](https://img.shields.io/badge/Svelte-5-C4380B?style=flat-square&logo=svelte&logoColor=white)](https://svelte.dev/docs/svelte/overview)
[![TypeScript](https://img.shields.io/badge/TypeScript-3178C6?style=flat-square&logo=typescript&logoColor=white)](https://www.typescriptlang.org/docs/)
[![Rust](https://img.shields.io/badge/Rust-854D2A?style=flat-square&logo=rust&logoColor=white)](https://doc.rust-lang.org/book/)

**T210 Link** adalah aplikasi desktop Windows untuk memantau dan membaca diagnostik stasiun solder **ABToolkit T210 High-End** melalui USB. Aplikasi ini juga menyediakan mode simulasi untuk mencoba monitor tanpa perangkat.

[Fitur](#fitur) · [Mulai cepat](#mulai-cepat) · [Penggunaan](#penggunaan) · [Build Windows](#build-windows) · [Arsitektur](#arsitektur) · [Pengujian](#pengujian)

## Fitur

| Fitur | Kemampuan saat ini |
| --- | --- |
| **Monitor · Mock** | Menyimulasikan **Actual Temp**, **Setpoint**, dan **Heater Duty** pada 5 Hz dengan sumbu waktu bersama. Simulasi mencakup pemanasan, standby, sleep, fault, data kedaluwarsa, dan koneksi terputus. |
| **Monitor · Live USB** | Membaca diagnostik firmware `main_off_only` melalui port COM. Grafik **Tip ADC** menampilkan `pa0_mean` dalam hitungan ADC. Panel **Diagnostics** juga menampilkan estimasi tegangan suplai dan suhu NTC jika tersedia. |
| **Riwayat dan Pause View** | Grafik menyimpan hingga 120 detik riwayat. **Pause View** membekukan grafik dan angka pembacaan. Indikator koneksi tetap diperbarui dan pengambilan sampel terus berjalan, termasuk saat tab **Firmware** terbuka. **Resume View** menampilkan data terbaru. |
| **Jendela Windows** | Bilah judul menyediakan menu ringkas saat jendela sempit. Aplikasi memulihkan ukuran dan posisi jendela saat dibuka kembali. |
| **Firmware** | Pembaruan firmware melalui USB belum tersedia. |

Di mode **Live USB**, **Actual Temp**, **Setpoint**, **Heater Duty**, dan **Status** tampil sebagai `—`. Indikator koneksi dan nama port tampil di bagian atas Monitor. Grafik menampilkan celah untuk sampel yang hilang atau kedaluwarsa. Saat tampilan berjalan, pembacaan USB dikosongkan jika data kedaluwarsa atau port terputus.

## Mulai cepat

### Prasyarat Windows

- Node.js 22.12 atau lebih baru dalam seri 22, beserta npm. Versi lain yang didukung tercantum di [package.json](package.json).
- Rust stable dengan toolchain MSVC dan komponen `rustfmt`.
- Microsoft C++ Build Tools dengan workload **Desktop development with C++**, serta Microsoft Edge WebView2 Runtime. [Panduan prasyarat Windows untuk Tauri](https://v2.tauri.app/start/prerequisites/#windows).

### Menjalankan aplikasi

Jalankan dari direktori proyek melalui PowerShell.

```powershell
npm ci
npm run tauri dev
```

## Penggunaan

### Simulasi tanpa stasiun

Aplikasi membuka **Monitor** dalam mode **Mock**. Untuk kembali dari Live USB ke simulasi, pilih **Connection → Mock**. Riwayat grafik dimulai ulang saat sumber data berubah.

### Menghubungkan stasiun melalui USB

1. Sambungkan stasiun yang menjalankan firmware `main_off_only` ke PC melalui USB.
2. Pilih **Connection → Live USB** untuk memindai port. Jika hanya ada satu port, aplikasi memilihnya secara otomatis.
3. Pilih port stasiun melalui **Connection → COM Ports**. Nama perangkat muncul di samping nomor COM jika tersedia. Gunakan **Connection → Refresh** untuk memindai ulang.
4. Pilih **Connection → Connect**, lalu buka **Monitor**. Indikator berubah dari **Waiting for Data** ke **Connected** setelah frame valid diterima. Buka **Diagnostics** untuk melihat pembacaan dan detail **USB Error** jika muncul.

Gunakan **Connection → Disconnect** sebelum mengganti port. Jika kabel dicabut, pasang kembali, pilih **Refresh**, verifikasi port, lalu pilih **Connect** lagi. Parser mengabaikan CSV dari T210 Connect lama. [Contoh frame USB](src-tauri/tests/fixtures).

### Navigasi, tema, dan jendela

Gunakan **Monitor** dan **Firmware** di bilah judul untuk berpindah tampilan. Saat jendela sempit, buka **⋯** untuk mengakses **Connection**, **View**, dan **Help**. Menu **View** menyediakan tema **System**, **Light**, dan **Dark**. Pilihan tema diingat saat aplikasi dibuka kembali. Buka **Help → About** untuk melihat versi aplikasi.

Tekan **Tab** untuk memfokuskan menu, tombol panah untuk berpindah, dan **Enter** untuk memilih. **Esc** kembali satu tingkat dan mengembalikan fokus ke tombol pemicu saat menu utama tertutup.

Saat ditutup, aplikasi menyimpan ukuran dan posisi normal jendela di `%LOCALAPPDATA%\id.abtoolkit.t210-link\window-placement.json`. Jika konfigurasi monitor berubah, aplikasi menyesuaikan posisi dan skala jendela dengan area kerja yang tersedia.

## Build Windows

Buat installer Windows (NSIS) dari direktori proyek. Hasil build tersedia di `src-tauri/target/release/bundle/nsis/`.

```powershell
npm run tauri build
```

Untuk membuat executable debug dengan aset frontend yang sudah tertanam, jalankan perintah berikut. Hasilnya tersedia di `src-tauri/target/debug/t210-link.exe`.

```powershell
npm run tauri build -- --debug --no-bundle
```

### Artefak lokal

Git mengabaikan hasil build frontend di `dist/`, hasil build Rust dan installer di `src-tauri/target/`, serta skema Tauri yang dihasilkan di `src-tauri/gen/`. Gunakan `captures/` bila perlu menyimpan rekaman USB mentah secara lokal. Salinan berkas posisi jendela di akar proyek juga diabaikan. [Aturan Git](.gitignore).

## Arsitektur

Backend Rust mengelola port COM, pembacaan serial, parsing frame, dan status koneksi. Frontend Svelte dan TypeScript mengelola grafik, riwayat, dan interaksi. Frontend memanggil perintah Tauri untuk mengelola koneksi dan menerima telemetri melalui Tauri Channels.

| Lokasi | Isi |
| --- | --- |
| [src/](src/) | Tampilan Monitor dan Firmware, grafik responsif, bilah judul, dan sprite ikon SVG. |
| [src/telemetry.ts](src/telemetry.ts) | Tipe data dan langganan telemetri di frontend. |
| [Backend Rust](src-tauri/src/) | Simulasi, enumerasi port COM, pembacaan serial di thread terpisah, dan parser frame diagnostik. |
| [window_placement.rs](src-tauri/src/window_placement.rs) | Penyimpanan posisi jendela dan penyesuaian terhadap perubahan monitor dan DPI. |
| [Konfigurasi Tauri](src-tauri/tauri.conf.json) · [Capability jendela utama](src-tauri/capabilities/main-window.json) | Pengaturan jendela dan build NSIS serta izin untuk menu dan kontrol jendela. |
| [AGENTS.md](AGENTS.md) | Panduan arsitektur, kompatibilitas telemetri, dan verifikasi perangkat. |

## Pengujian

Jalankan dari direktori proyek melalui PowerShell.

```powershell
npm run check
npm run build
Push-Location src-tauri
cargo fmt --check
cargo test --locked
Pop-Location
```

### Fixture telemetri

Tes Rust mencakup status simulasi, perbedaan antara daya 0% dan data yang tidak tersedia, frame USB yang terbagi antarbacaan, frame terpotong, `ABORTED`, dan `fresh=0`.

- `main_off_only.host.txt` berasal dari keluaran CDC yang direkam saat menjalankan `test/app_measurements_test.cpp` di host pada firmware T210-High-End commit `f7fbac0`. Tes host memakai ADC dan USB mock untuk menjalankan formatter firmware. [Lihat fixture](src-tauri/tests/fixtures/main_off_only.host.txt).
- `legacy_usb_com4.txt` berisi cuplikan dari port COM4 fisik untuk menguji bahwa parser mengabaikan CSV lama. [Lihat fixture](src-tauri/tests/fixtures/legacy_usb_com4.txt).

Tes Rust juga mencakup label port COM dan pemulihan posisi jendela saat monitor dilepas, DPI berubah, atau area kerja mengecil.

<details>
<summary>Catatan verifikasi bilah judul · Task 03A</summary>

Pengujian desktop 1 Desember 2026 dilakukan di Windows 10 Pro 22H2, build 19045.6456.

| Uji | Hasil |
| --- | --- |
| Seret bilah judul | Uji awal melalui mekanisme seret Tauri belum memindahkan jendela. Area seret kemudian memakai penanganan native WebView2. Uji ulang tertunda karena sesi kontrol desktop dihentikan. [Dokumentasi area seret WebView2](https://learn.microsoft.com/en-us/dotnet/api/microsoft.web.webview2.core.corewebview2settings.isnonclientregionsupportenabled?view=webview2-dotnet-1.0.4129.50) |
| Klik ganda area seret | Lulus. Jendela beralih antara ukuran maksimal dan ukuran sebelumnya. |
| Resize dari tepi | Lulus di tepi kiri. Lebar berubah dari 1122 ke 652 piksel dan menu beralih ke **⋯**. |
| Navigasi keyboard dan **Esc** | Lulus. **Tab** memfokuskan pemicu, panah membuka submenu, dan **Esc** kembali ke menu induk lalu menutup menu dengan fokus pada pemicu. |
| **Win** + tombol panah | Lulus pada uji manual pengguna. **Win** + **Kiri/Kanan/Atas/Bawah** bekerja. |
| Snap Layouts saat kursor berada di atas tombol Maksimalkan | Belum terverifikasi. Host memakai Windows 10 dan flyout ini tersedia di Windows 11. Uji pada Windows 11 dengan fitur Snap windows aktif. Tombol HTML pada build ini belum memiliki hit test Win32 `HTMAXBUTTON`. [Panduan Snap Layouts](https://learn.microsoft.com/en-us/windows/apps/desktop/modernize/ui/apply-snap-layout-menu) |

</details>
