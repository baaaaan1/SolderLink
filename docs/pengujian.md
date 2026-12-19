# Pengujian SolderLink

[← Indeks dokumentasi](README.md) · [Panduan kontribusi](../CONTRIBUTING.md) · [Telemetri USB](telemetri-usb.md) · [Rilis Windows](rilis-windows.md)

[Pemeriksaan otomatis](#pemeriksaan-otomatis) · [Fixture](#fixture-telemetri) · [Uji Diagnostics](#uji-tampilan-diagnostics) · [Uji Live USB](#uji-live-usb-di-windows) · [Uji identitas firmware](#uji-identitas-firmware) · [Uji pembaruan firmware](#uji-pembaruan-firmware-di-windows) · [Catatan bilah judul](#catatan-verifikasi-bilah-judul)

## Pemeriksaan otomatis

Jalankan perintah berikut di PowerShell dari direktori yang tercantum setelah memasang dependensi.

| Bagian | Direktori | Perintah |
| --- | --- | --- |
| Pemeriksaan frontend | Akar repositori | `npm run check` |
| Kompilasi frontend | Akar repositori | `npm run build` |
| Format Rust | `src-tauri/` | `cargo fmt --check` |
| Tes Rust | `src-tauri/` | `cargo test --locked` |

Tes Rust mencakup status **Mock**, pembacaan 0% dan data kosong, parser USB, pemasangan frame, logika sambung ulang, label port COM, serta pemulihan ukuran dan posisi jendela. Tes banner `device_info` mencakup data yang terbagi antarbacaan USB, versi numerik, ID profil, dan telemetri yang kedaluwarsa meski banner masih diterima.

Tes updater memeriksa paket v3, perubahan manifest, tanda tangan atau citra, kunci yang hilang atau salah, penolakan paket v1/v2, batas versi jurnal, ACK CDC setelah persetujuan dan konfirmasi pemanas OFF, serta pemulihan transfer HID dengan transport simulasi.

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

1. Sambungkan stasiun yang mengirim `device_info`. Di **Monitor → Diagnostics → Station**, cocokkan model dan versi dengan firmware yang dipasang. Periksa awalan `v` untuk versi numerik dan tampilan ID profil apa adanya.
2. Aktifkan **Sambung Ulang Otomatis**, lalu matikan **USB Monitoring** pada stasiun. Tunggu lebih dari tiga detik. Pastikan model dan versi masih tampil, grafik berhenti menerima sampel baru, dan aplikasi tidak membuka ulang port selama banner masih diterima.
3. Putuskan koneksi atau cabut kabel. Pastikan model dan versi hilang. Sambungkan kembali dan pastikan keduanya muncul dari banner sesi baru, termasuk saat **USB Monitoring** masih mati.

[Format banner `device_info`](telemetri-usb.md#identitas-stasiun)

## Uji pembaruan firmware di Windows

Dengan Live USB tersambung, coba pilih `firmware.bin` melalui opsi semua file jika pemilih file menyediakannya. Pastikan panel menjelaskan bahwa file perlu dikemas dan ditandatangani sebagai `.t210`, tombol pasang tetap nonaktif, dan monitor terus menerima data. Pilih paket `.t210` untuk memastikan pesan pemilihan sebelumnya hilang.

Untuk memverifikasi rilis, gunakan instalasi baru dan ikuti [langkah pembaruan firmware](penggunaan.md#perbarui-firmware-stasiun) dengan stasiun v3 dan paket resmi bertanda tangan. Pastikan aplikasi menerima paket resmi tanpa file `t210-public.key` di folder data pengguna. Pastikan paket yang gagal diverifikasi tidak memutus monitor atau memindahkan stasiun ke bootloader. Uji persetujuan melalui **ATAS**, pembatalan melalui **BAWAH**, dan waktu persetujuan habis. Untuk paket valid dan persetujuan yang berhasil, periksa bahwa aplikasi menemukan bootloader dengan nomor seri yang sama dan stasiun melaporkan versi yang sesuai serta `rearm=1` setelah tersambung kembali. Dengan **Live USB** dipilih, periksa bahwa monitor melanjutkan telemetri setelah verifikasi, termasuk saat **Sambung Ulang Otomatis** nonaktif atau nomor COM berubah.

Uji cabut dan pasang ulang kabel serta alur **Pemulihan USB** jika transfer terputus dan stasiun masih berada dalam bootloader. Catat tahap yang dilaporkan, hasil pemulihan, dan skenario yang belum dijalankan.

Untuk memeriksa riwayat, buat koneksi Live USB ke stasiun pertama dua kali dan ke stasiun kedua sekali. Buka ulang aplikasi, lalu buka **Firmware → Pemulihan USB**. Pastikan setiap nomor seri muncul sekali dan setiap pilihan mengisi kolom nomor seri yang masih bisa diedit.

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
