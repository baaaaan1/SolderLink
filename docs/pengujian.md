# Pengujian SolderLink

[← Indeks dokumentasi](README.md) · [Panduan kontribusi](../CONTRIBUTING.md) · [Telemetri USB](telemetri-usb.md) · [Rilis Windows](rilis-windows.md)

🧪 **Tes otomatis** · [Perintah](#pemeriksaan-otomatis) · [Cuplikan telemetri](#fixture-telemetri)

🖥️ **Antarmuka** · [Diagnostics](#uji-tampilan-diagnostics) · [Catatan bilah judul](#catatan-verifikasi-bilah-judul)

🔌 **Perangkat** · [Live USB](#uji-live-usb-di-windows) · [Identitas firmware](#uji-identitas-firmware) · [Pembaruan firmware](#uji-pembaruan-firmware-di-windows)

## Pemeriksaan otomatis

Pasang dependensi dengan `npm ci` di akar repositori. Jalankan perintah berikut di PowerShell menggunakan Node.js 22.12 atau lebih baru dalam seri 22. [Prasyarat](../README.md#prasyarat)

| Bagian | Direktori | Perintah |
| --- | --- | --- |
| Pemeriksaan frontend | Akar repositori | `npm run check` |
| Identitas firmware dan pergantian stasiun | Akar repositori | `node --experimental-strip-types --test tests/firmware-identity.test.mjs` |
| Kompilasi frontend | Akar repositori | `npm run build` |
| Format Rust | `src-tauri/` | `cargo fmt --check` |
| Tes Rust | `src-tauri/` | `cargo test --locked` |

- **Frontend** menguji label firmware, versi cadangan, ID diagnostik, dan pengosongan identitas saat koneksi terputus. [Tes identitas](../tests/firmware-identity.test.mjs)
- **Monitor** menguji simulasi, pembacaan nol dan data kosong, frame terpotong, pasangan frame, sambung ulang, dan label port COM. Banner `device_info` dapat terus masuk saat telemetri kedaluwarsa. [Parser](../src-tauri/src/usb_frame.rs) · [Telemetri](../src-tauri/src/usb_telemetry.rs)
- **Updater** menguji paket v3, manifest, tanda tangan, citra, kunci yang hilang atau salah, penolakan paket v1/v2, batas versi jurnal, persetujuan pemanas OFF, serta pemulihan transfer HID dengan simulasi. [Tes pembaruan](../src-tauri/src/station_firmware.rs)
- **Jendela** menguji pemulihan ukuran dan posisi saat monitor atau skala DPI berubah. [Tes penempatan jendela](../src-tauri/src/window_placement.rs)

## Fixture telemetri

| Fixture | Asal dan cakupan |
| --- | --- |
| [`main_off_only.host.txt`](../src-tauri/tests/fixtures/main_off_only.host.txt) | Keluaran CDC dari tes host `test/app_measurements_test.cpp` pada firmware T210-High-End commit `f7fbac0`, memakai ADC dan USB mock. Tes parser mencakup frame yang terbagi antarbacaan, terpotong, bertanda `ABORTED`, atau memiliki `fresh=0`. |
| [`t210_ui.com4.txt`](../src-tauri/tests/fixtures/t210_ui.com4.txt) | Tangkapan COM4 dengan pasangan frame format lengkap, termasuk kolom ADC dan `tip_condition`. |
| [`t210_ui.compact.com4.txt`](../src-tauri/tests/fixtures/t210_ui.compact.com4.txt) | Tangkapan COM4 dengan pasangan frame format ringkas. |
| [`t210_usb_v2.com4.txt`](../src-tauri/tests/fixtures/t210_usb_v2.com4.txt) | Tangkapan COM4 dari firmware `bench_ref114` dengan identitas stasiun dan pasangan frame `t210_status` serta `t210_ui` v2. |
| [`legacy_usb_com4.txt`](../src-tauri/tests/fixtures/legacy_usb_com4.txt) | Cuplikan dari port COM4 fisik untuk menguji bahwa parser mengabaikan CSV T210 Connect lama. |

## Uji tampilan Diagnostics

1. Di **Tampilan → Ukuran Jendela**, coba **Mini**, **Ringkas**, **Bawaan**, dan **Besar**. Aktifkan **Mock** untuk pengujian tanpa perangkat. Gunakan **Live USB** jika stasiun tersedia untuk memeriksa lebih banyak kelompok metrik.
2. Buka dan tutup **Diagnostics** pada setiap ukuran. Pastikan jendela mempertahankan ukurannya dan label, angka, serta satuan terbaca tanpa perlu menggulir ke samping.
3. Saat isi panel melebihi tinggi yang tersedia, periksa bahwa seluruh isinya dapat digulir dengan roda tetikus dan keyboard. Ulangi dalam Bahasa Indonesia dan bahasa Inggris.

## Uji Live USB di Windows

1. Aktifkan **USB Monitoring** pada stasiun, sambungkan kabel, lalu pilih port dan sambungkan dari menu **Koneksi**.
2. Periksa indikator **Terhubung** dan pembacaan **Diagnostics**. Jika pembacaan belum tersedia, pastikan nilainya tampil sebagai `—`.
3. Cabut dan pasang kembali kabel dengan **Sambung Ulang Otomatis** nonaktif. Pilih **Segarkan**, pastikan nomor COM, lalu pilih **Sambungkan**.
4. Ulangi dengan **Sambung Ulang Otomatis** aktif pada nomor COM yang sama dan pada nomor berbeda. Periksa bahwa aplikasi kembali ke **Terhubung** dan menampilkan nomor COM yang aktif. Ulangi dengan membuka aplikasi saat stasiun belum dicolok.

Catat versi aplikasi, Windows, build firmware, dan nomor COM saat melaporkan hasil.

### Uji identitas firmware

1. Sambungkan stasiun yang mengirim `device_info`. Di **Monitor → Diagnostics → Station**, cocokkan model dan versi. Contoh `fw=11 cal=Nepto ver=1` harus tampil sebagai **Nepto v1**. Firmware lama dengan `fw=9` tampil sebagai **v9**, sedangkan `fw=bench` tampil sebagai **bench**.
2. Aktifkan **Sambung Ulang Otomatis**, lalu matikan **USB Monitoring** pada stasiun. Tunggu lebih dari tiga detik. Pastikan model dan versi masih tampil, grafik berhenti menerima sampel baru, dan aplikasi tidak membuka ulang port selama banner masih diterima.
3. Putuskan koneksi atau cabut kabel. Pastikan model dan versi hilang. Sambungkan kembali dan pastikan keduanya muncul dari banner sesi baru, termasuk saat **USB Monitoring** masih mati.
4. Hubungkan stasiun kedua. Pastikan identitas mengikuti banner perangkat kedua. Jika stasiun kedua tidak mengirim banner, periksa bahwa identitas sebelumnya sudah kosong.

[Format banner `device_info`](telemetri-usb.md#identitas-stasiun)

## Uji pembaruan firmware di Windows

Gunakan instalasi baru, stasiun dengan bootloader v3, dan paket resmi bertanda tangan. [Langkah pembaruan firmware](penggunaan.md#perbarui-firmware-stasiun)

| Skenario | Hasil yang diharapkan |
| --- | --- |
| Pilih `firmware.bin` jika pemilih berkas mendukung opsi semua berkas. | Panel meminta paket `.t210` bertanda tangan. Tombol pasang tetap nonaktif dan Monitor terus menerima data. Pesan hilang setelah memilih `.t210`. |
| Periksa paket resmi dan paket yang gagal diverifikasi. | Aplikasi menerima paket resmi dengan kunci tertanam. Paket yang gagal diverifikasi tidak memutus Monitor atau mengalihkan stasiun ke bootloader. |
| Uji **ATAS**, **BAWAH**, dan batas waktu persetujuan. | Transfer hanya dimulai setelah persetujuan dan konfirmasi pemanas OFF. Bootloader melaporkan nomor seri yang sama. |
| Selesaikan pemasangan dan tunggu stasiun kembali ke CDC. | Respons `GET_INFO` berisi `fw` yang cocok dengan nomor urut paket serta `rearm=1`. Panel menampilkan identitas firmware sesuai `cal` dan `ver` jika tersedia. |
| Ulangi dengan **Live USB** aktif, **Sambung Ulang Otomatis** nonaktif, atau nomor COM berubah. | Monitor melanjutkan telemetri setelah verifikasi. |
| Uji cabut dan pasang ulang kabel. Jika transfer terputus dan stasiun tetap di HID v3, gunakan **Pemulihan USB**. | Catat tahap saat transfer terputus dan hasil pemulihan. |
| Sambungkan stasiun pertama dua kali dan stasiun kedua sekali. Buka ulang aplikasi dan pilih **Firmware → Pemulihan USB**. | Setiap nomor seri muncul sekali. Pilihan mengisi kolom nomor seri yang masih bisa diedit. |

Catat hasil dan skenario yang belum diuji dalam laporan pengujian.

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
