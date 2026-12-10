# Pengujian SolderLink

[← Kembali ke README](../README.md) · [Panduan kontribusi](../CONTRIBUTING.md) · [Telemetri USB](telemetri-usb.md) · [Rilis Windows](rilis-windows.md)

[Pemeriksaan otomatis](#pemeriksaan-otomatis) · [Fixture](#fixture-telemetri) · [Uji Live USB](#uji-live-usb-di-windows) · [Uji firmware](#uji-pembaruan-firmware-di-windows) · [Catatan bilah judul](#catatan-verifikasi-bilah-judul)

## Pemeriksaan otomatis

Jalankan perintah berikut di PowerShell dari direktori yang tercantum setelah memasang dependensi.

| Bagian | Direktori | Perintah |
| --- | --- | --- |
| Pemeriksaan frontend | Akar repositori | `npm run check` |
| Kompilasi frontend | Akar repositori | `npm run build` |
| Format Rust | `src-tauri/` | `cargo fmt --check` |
| Tes Rust | `src-tauri/` | `cargo test --locked` |

Tes Rust mencakup status **Mock**, pembacaan 0% dan data kosong, parser USB, pemasangan frame, logika sambung ulang, label port COM, pemulihan ukuran dan posisi jendela, serta validasi versi dalam paket pembaruan bertanda tangan.

## Fixture telemetri

| Fixture | Asal dan cakupan |
| --- | --- |
| [`main_off_only.host.txt`](../src-tauri/tests/fixtures/main_off_only.host.txt) | Keluaran CDC dari tes host `test/app_measurements_test.cpp` pada firmware T210-High-End commit `f7fbac0`, memakai ADC dan USB mock. Tes parser mencakup frame yang terbagi antarbacaan, terpotong, bertanda `ABORTED`, atau memiliki `fresh=0`. |
| [`t210_ui.com4.txt`](../src-tauri/tests/fixtures/t210_ui.com4.txt) | Tangkapan COM4 dengan pasangan frame format lengkap, termasuk kolom ADC dan `tip_condition`. |
| [`t210_ui.compact.com4.txt`](../src-tauri/tests/fixtures/t210_ui.compact.com4.txt) | Tangkapan COM4 dengan pasangan frame format ringkas. |
| [`legacy_usb_com4.txt`](../src-tauri/tests/fixtures/legacy_usb_com4.txt) | Cuplikan dari port COM4 fisik untuk menguji bahwa parser mengabaikan CSV T210 Connect lama. |

## Uji Live USB di Windows

1. Aktifkan **USB Monitoring** pada stasiun, sambungkan kabel, lalu pilih port dan sambungkan dari menu **Koneksi**.
2. Periksa indikator **Terhubung** dan pembacaan **Diagnostics**. Jika pembacaan belum tersedia, pastikan nilainya tampil sebagai `—`.
3. Cabut dan pasang kembali kabel dengan **Sambung Ulang Otomatis** nonaktif. Pilih **Segarkan**, pastikan nomor COM, lalu pilih **Sambungkan**.
4. Ulangi dengan **Sambung Ulang Otomatis** aktif. Jika nomor COM tetap sama, periksa apakah aplikasi tersambung kembali. Jika nomor COM berubah, pilih **Putuskan Koneksi**, segarkan daftar, lalu sambungkan ke port yang baru.

Catat versi aplikasi, Windows, build firmware, dan nomor COM saat melaporkan hasil.

## Uji pembaruan firmware di Windows

Untuk memverifikasi rilis yang mendukung pembaruan stasiun, ikuti [langkah pembaruan firmware](penggunaan.md#perbarui-firmware-stasiun) dengan perangkat dan paket yang kompatibel. Periksa bahwa monitor melepas port serial, aplikasi menemukan bootloader untuk stasiun yang sama, dan stasiun melaporkan versi yang sesuai setelah tersambung kembali.

Uji cabut dan pasang ulang kabel serta alur **Pemulihan USB** jika transfer terputus dan stasiun masih berada dalam bootloader. Catat tahap yang dilaporkan, hasil pemulihan, dan skenario yang belum dijalankan.

## Catatan verifikasi bilah judul

Hasil berikut berasal dari sesi 1 Desember 2026 pada Windows 10 Pro 22H2, build 19045.6456.

| Uji | Hasil sesi tersebut |
| --- | --- |
| Seret bilah judul | Uji awal melalui mekanisme seret Tauri belum memindahkan jendela. Area seret kemudian beralih ke penanganan bawaan WebView2. Uji ulang tertunda. [Dokumentasi area seret WebView2](https://learn.microsoft.com/en-us/dotnet/api/microsoft.web.webview2.core.corewebview2settings.isnonclientregionsupportenabled?view=webview2-dotnet-1.0.4129.50) |
| Klik ganda area seret | Lulus. Jendela beralih antara ukuran maksimal dan ukuran sebelumnya. |
| Ubah ukuran dari tepi | Lulus di tepi kiri. Lebar berubah dari 1122 ke 652 piksel dan menu beralih ke **⋯**. |
| Navigasi keyboard dan **Esc** | Lulus. **Tab** memfokuskan tombol pembuka, panah membuka submenu, dan **Esc** kembali ke menu induk lalu mengembalikan fokus ke tombol pembuka. |
| **Win** + tombol panah | Lulus pada uji manual pengguna dengan arah kiri, kanan, atas, dan bawah. |
| Snap Layouts saat kursor berada di tombol Maksimalkan | Belum terverifikasi. Pengujian flyout ini memerlukan Windows 11 dengan Snap windows aktif. Tombol HTML pada build yang diuji belum memiliki hit test Win32 `HTMAXBUTTON`. [Panduan Snap Layouts](https://learn.microsoft.com/en-us/windows/apps/desktop/modernize/ui/apply-snap-layout-menu) |
