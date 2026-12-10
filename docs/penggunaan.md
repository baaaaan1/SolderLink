# Panduan penggunaan SolderLink

[← Kembali ke README](../README.md) · [Referensi telemetri USB](telemetri-usb.md)

[Simulasi](#coba-simulasi) · [Koneksi USB](#hubungkan-stasiun-melalui-usb) · [Grafik dan diagnostik](#baca-grafik-dan-diagnostik) · [Tampilan](#atur-tampilan) · [Pembaruan aplikasi](#perbarui-aplikasi) · [Pembaruan firmware](#perbarui-firmware-stasiun)

Bahasa antarmuka bawaan adalah bahasa Inggris. Untuk mengikuti nama menu di panduan ini, pilih **View → Language → Bahasa Indonesia**. Pilihan bahasa tersimpan dan langsung berlaku.

## Coba simulasi

Aplikasi membuka **Monitor** dalam mode **Live USB**. Pilih **Koneksi → Mock** untuk mencoba simulasi **Actual**, **Setpoint**, dan **Power** pada 5 Hz. Simulasi mencakup pemanasan, siaga, tidur, gangguan, data kedaluwarsa, dan putus koneksi. Riwayat grafik dimulai ulang saat sumber data berubah.

## Hubungkan stasiun melalui USB

1. Sambungkan stasiun dengan firmware yang mengirim telemetri `main_off_only`. Aktifkan **USB Monitoring** di halaman **General** pada stasiun.
2. Pilih **Koneksi → Live USB**, lalu pilih port stasiun di **Koneksi → COM Ports**. Aplikasi memilih port secara otomatis jika hanya satu port terdeteksi. Pilih **Segarkan** untuk memperbarui daftar port.
3. Pilih **Koneksi → Sambungkan** dan buka **Monitor**. Indikator berubah dari **Menunggu Data** ke **Terhubung** setelah frame valid diterima. Jika koneksi bermasalah, buka **Diagnostics** dan periksa **USB Error**.

### Sambungkan kembali

- Setelah memasang ulang kabel, pilih **Segarkan**, periksa nomor COM, lalu pilih **Sambungkan**.
- Untuk menyambung kembali secara otomatis ke nomor COM yang sama, aktifkan **Koneksi → Sambung Ulang Otomatis**. Opsi ini nonaktif secara bawaan dan pilihannya tersimpan.
- Pilih **Putuskan Koneksi** sebelum mengganti port atau untuk menghentikan percobaan sambung ulang.

## Baca grafik dan diagnostik

- Grafik **Actual**, **Setpoint**, dan **Power** menampilkan hingga 120 detik pada sumbu waktu yang sama. Pilih **Jeda** untuk membekukan grafik dan angka pembacaan. Status koneksi dan perekaman tetap berjalan, termasuk saat tab **Firmware** terbuka. Pilih **Lanjutkan** untuk kembali ke data terbaru.
- Buka **Diagnostics** dari tombol di sebelah **Jeda**. Panel di sisi kanan dapat digulir sendiri. Aplikasi melebarkan jendela kecil jika ruang layar cukup. Saat panel ditutup, lebar awal dipulihkan jika Anda belum mengubahnya.
- Pada **Mock**, grup **Capture** menampilkan durasi riwayat dan laju sampel. Pada **Live USB**, panel dapat menampilkan estimasi tegangan suplai. Frame pasangan `t210_ui` menyediakan pembacaan Nextion dan informasi baca-saja seperti pengaturan standby, buzzer, mode daya, dan memori M1–M5.
- Pembacaan yang belum tersedia tampil sebagai `—`. Grafik menampilkan celah saat sampel hilang atau kedaluwarsa. Lihat sumber pengukuran dan format yang didukung di [referensi telemetri USB](telemetri-usb.md).

## Atur tampilan

- Buka **Tampilan** untuk memilih tema **Sistem**, **Terang**, atau **Gelap**. Pilih **Ukuran Jendela** untuk memakai **Mini** (420 × 320), **Ringkas** (640 × 480), **Bawaan** (1120 × 800), atau **Besar** (1440 × 900). Ukuran memakai piksel logis dan menyesuaikan area kerja serta skala DPI monitor.
- Saat jendela sempit, buka menu **⋯** untuk mengakses **Koneksi**, **Tampilan**, dan **Bantuan**. Gunakan **Tab** untuk memfokuskan menu, tombol panah untuk berpindah, **Enter** untuk memilih, dan **Esc** untuk kembali satu tingkat. Saat menu utama tertutup, fokus kembali ke tombol pembuka.
- Aplikasi menyimpan ukuran dan posisi normal jendela di `%LOCALAPPDATA%\id.abtoolkit.t210-link\window-placement.json` saat ditutup.

## Perbarui aplikasi

Pada rilis yang mendukung pembaruan aplikasi desktop, buka **Bantuan → Periksa Update…** untuk melihat versi baru dan catatan rilis. Pilih **Download**, lalu **Install dan Restart** saat siap. Pemasangan menghentikan perekaman telemetri dan membuka kembali aplikasi.

Pengguna versi `0.1.0` perlu memasang installer yang mendukung pembaruan secara manual. Versi yang terpasang dapat dilihat di **Bantuan → Tentang**. [GitHub Releases](https://github.com/baaaaan1/SolderLink/releases).

Saat beralih dari T210 Link ke SolderLink, Windows mencatat keduanya sebagai instalasi terpisah. Setelah SolderLink berjalan, hapus instalasi T210 Link melalui **Settings → Apps → Installed apps**. Biarkan opsi hapus data aplikasi tidak dicentang agar pengaturan dan data lokal tetap tersedia di SolderLink.

## Perbarui firmware stasiun

Gunakan stasiun dengan bootloader USB T210 yang kompatibel dan paket firmware `.t210` untuk stasiun tersebut. Dalam mode **USB serial**, aplikasi menunggu konfirmasi bahwa pemanas sudah mati sebelum melanjutkan ke bootloader.

1. Buka tab **Firmware** dan pilih **Pilih .t210**.
2. Pilih mode **USB serial**, pilih port COM stasiun, lalu pilih **Pasang Firmware**. Monitor melepas koneksi saat proses dimulai.
3. Biarkan USB tetap tersambung hingga **Firmware terverifikasi**. Aplikasi mengonfirmasi versi setelah stasiun tersambung kembali. Tahan tombol **OK** pada stasiun untuk mengaktifkan pemanas kembali.

Jika pembaruan terputus dan stasiun masih berada dalam mode bootloader, pilih **Pemulihan USB**, masukkan nomor seri USB stasiun, lalu pilih **Pasang lewat Pemulihan** dengan paket yang sesuai.
