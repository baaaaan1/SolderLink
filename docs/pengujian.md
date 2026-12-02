# Pengujian T210 Link

[← Kembali ke README](../README.md) · [Panduan kontribusi](../CONTRIBUTING.md)

## Pemeriksaan otomatis

Jalankan dari direktori proyek melalui PowerShell setelah memasang dependensi.

| Bagian | Direktori | Perintah |
| --- | --- | --- |
| Pemeriksaan frontend | Akar repositori | `npm run check` |
| Kompilasi frontend | Akar repositori | `npm run build` |
| Format Rust | `src-tauri/` | `cargo fmt --check` |
| Tes Rust | `src-tauri/` | `cargo test --locked` |

Tes Rust mencakup status **Mock**, nilai 0% dan data yang tidak tersedia, pemrosesan frame USB, label port COM, dan penyesuaian ukuran serta posisi jendela terhadap monitor dan DPI.

## Fixture telemetri

| Fixture | Asal dan cakupan |
| --- | --- |
| [`main_off_only.host.txt`](../src-tauri/tests/fixtures/main_off_only.host.txt) | Keluaran CDC dari tes host `test/app_measurements_test.cpp` pada firmware T210-High-End commit `f7fbac0`, memakai ADC dan USB mock. Tes parser mencakup frame yang terbagi antarbacaan, terpotong, bertanda `ABORTED`, atau memiliki `fresh=0`. |
| [`legacy_usb_com4.txt`](../src-tauri/tests/fixtures/legacy_usb_com4.txt) | Cuplikan dari port COM4 fisik untuk menguji bahwa parser mengabaikan CSV T210 Connect lama. |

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
