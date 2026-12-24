# Panduan penggunaan SolderLink

[← Indeks dokumentasi](README.md) · [Referensi telemetri USB](telemetri-usb.md)

🧪 **Mulai** · [Simulasi](#coba-simulasi) · [Koneksi USB](#hubungkan-stasiun-melalui-usb) · [Sambungkan kembali](#sambungkan-kembali)

📈 **Monitor** · [Grafik dan diagnostik](#baca-grafik-dan-diagnostik) · [Versi firmware](#lihat-versi-firmware-stasiun) · [Tampilan](#atur-tampilan) · [Pintasan keyboard](#pintasan-keyboard)

🔄 **Pembaruan** · [Aplikasi desktop](#perbarui-aplikasi) · [Firmware stasiun](#perbarui-firmware-stasiun) · [Pemulihan USB](#pemulihan-usb) · [Batas versi](#batas-versi-firmware)

Bahasa antarmuka bawaan adalah bahasa Inggris. Untuk mengikuti nama menu di panduan ini, pilih **View → Language → Bahasa Indonesia**. Pilihan bahasa tersimpan dan langsung berlaku.

## Coba simulasi

Aplikasi membuka **Monitor** dalam mode **Live USB**. Pilih **Koneksi → Mock** untuk mencoba simulasi **Actual**, **Setpoint**, dan **Power** pada 5 Hz. Simulasi mencakup pemanasan, siaga, tidur, gangguan, data kedaluwarsa, dan putus koneksi. Riwayat grafik dimulai ulang saat sumber data berubah.

## Hubungkan stasiun melalui USB

1. **Siapkan stasiun.** Sambungkan T210 High-End melalui USB. Untuk melihat grafik, aktifkan **USB Monitoring** di halaman **General** pada stasiun.
2. **Pilih port.** Buka **Koneksi → Live USB**, lalu pilih port di **Koneksi → COM Ports**. Pilih **Segarkan** jika port belum muncul.
3. **Periksa koneksi.** Pilih **Koneksi → Sambungkan** dan buka **Monitor**. Jika firmware mengirim identitas, status menampilkan model dan port, misalnya **Terhubung · T210 · COM4**. Jika koneksi bermasalah, periksa **USB Error** di **Diagnostics**.

SolderLink memilih port secara otomatis jika hanya satu port terdeteksi. Setelah menerima telemetri valid dari stasiun yang memiliki nomor seri USB, aplikasi mengingat stasiun tersebut dan memilih portnya saat tersedia. [Format telemetri yang didukung](telemetri-usb.md#format-yang-didukung)

### Sambungkan kembali

- Setelah memasang ulang kabel, pilih **Segarkan**, periksa nomor COM, lalu pilih **Sambungkan**.
- Aktifkan **Koneksi → Sambung Ulang Otomatis** agar Live USB mencari unit tersimpan saat aplikasi dibuka atau setelah kabel terlepas. Aplikasi mencari VID, PID, dan serial USB yang sama meskipun nomor COM berubah. Untuk perangkat tanpa serial USB, sesi aktif mencoba kembali port COM semula. Opsi ini nonaktif secara bawaan dan pilihannya tersimpan.
- Pilih **Putuskan Koneksi** sebelum mengganti port atau untuk menghentikan percobaan sambung ulang.

## Baca grafik dan diagnostik

- Grafik **Actual**, **Setpoint**, dan **Power** menampilkan hingga 120 detik pada sumbu waktu yang sama. Pilih **Jeda** untuk membekukan grafik dan angka pembacaan. Status koneksi dan perekaman tetap berjalan, termasuk saat tab **Firmware** terbuka. Pilih **Lanjutkan** untuk kembali ke data terbaru.
- Buka **Diagnostics** dari tombol di sebelah **Jeda**. Panel tampil di kanan grafik pada semua ukuran jendela. Tombol **×** menutup panel dan mengembalikan fokus ke tombol **Diagnostics**.
- Pada panel sempit, pilih grup bacaan yang ingin dilihat atau pilih **Semua grup**. SolderLink mengingat pilihan terakhir saat dibuka ulang. Jika isi melebihi ruang yang tersedia, gulir di dalam panel agar grafik tetap terlihat. Dengan keyboard, gunakan **Tab** untuk memfokuskan isi panel, lalu gunakan tombol panah untuk menggulir.
- Pada **Mock**, grup **Capture** menampilkan durasi riwayat dan laju sampel. Pada **Live USB**, panel dapat menampilkan estimasi tegangan suplai. Frame pasangan `t210_ui` menyediakan pembacaan **Power** dan informasi baca-saja seperti pengaturan standby, buzzer, mode daya, dan memori M1–M5.
- Pembacaan yang belum tersedia tampil sebagai `—`. Grafik menampilkan celah saat sampel hilang atau kedaluwarsa. Lihat sumber pengukuran dan format yang didukung di [referensi telemetri USB](telemetri-usb.md).

### Lihat versi firmware stasiun

Buka **Monitor → Diagnostics → Station** dan lihat **Versi firmware**. Jika stasiun mengirim nama kalibrasi dan versi, keduanya tampil bersama, misalnya **Nepto v1**. Tanpa nama kalibrasi, hanya versi yang tampil, misalnya **v9**. ID profil seperti `bench`, `bench_service`, dan `diagnostic_off` tampil apa adanya.

Pada firmware yang mengirim `device_info`, versi tetap tersedia saat **USB Monitoring** dimatikan. Saat koneksi terputus, model dan versi dikosongkan. Firmware lama tanpa banner masih bisa mengirim telemetri yang didukung. [Format banner `device_info`](telemetri-usb.md#identitas-stasiun)

## Atur tampilan

- Buka **Tampilan → Tema** untuk memilih **Sistem**, **Terang**, atau **Gelap**. Pilih **Ukuran Jendela** untuk memakai **Mini** (420 × 320), **Ringkas** (640 × 480), **Bawaan** (1120 × 800), atau **Besar** (1440 × 900). Ukuran memakai piksel logis dan menyesuaikan area kerja serta skala DPI monitor.
- Saat jendela sempit, gunakan ikon **USB** untuk membuka **Koneksi**. Ikon **Menu Aplikasi** (tiga garis) membuka **Tampilan** dan **Bantuan**. Gunakan **Tab** untuk memfokuskan menu, tombol panah untuk berpindah, **Enter** untuk memilih, dan **Esc** untuk kembali satu tingkat. Saat menu utama tertutup, fokus kembali ke tombol pembuka.
- Menu tetap terbuka saat memilih port, menyegarkan koneksi, atau mengubah tema, bahasa, dan ukuran jendela. Klik di luar menu untuk menutupnya, atau gunakan **Esc** untuk kembali satu tingkat.
- Aplikasi menyimpan ukuran dan posisi normal jendela di `%LOCALAPPDATA%\id.abtoolkit.t210-link\window-placement.json` saat ditutup.

### Pintasan keyboard

Tekan **F1** atau buka **Bantuan → Pintasan Keyboard** untuk melihat daftar pintasan. Tekan **Esc** untuk menutup daftar. Pintasan tindakan mengikuti ketersediaan tombol dan menu. Saat fokus berada di kolom input atau daftar pilihan, kombinasi Ctrl tetap mengikuti perilaku kontrol tersebut.

| Pintasan | Tindakan |
| --- | --- |
| `F1` | Buka daftar pintasan keyboard |
| `F10` | Fokus ke menu aplikasi, lalu gunakan tombol panah untuk berpindah |
| `Ctrl+1` | Buka Monitor |
| `Ctrl+2` | Buka Firmware |
| `Ctrl+Shift+1` | Ubah ukuran jendela ke Mini (420 × 320) |
| `Ctrl+Shift+2` | Ubah ukuran jendela ke Ringkas (640 × 480) |
| `Ctrl+Shift+3` | Ubah ukuran jendela ke Bawaan (1120 × 800) |
| `Ctrl+Shift+4` | Ubah ukuran jendela ke Besar (1440 × 900) |
| `Ctrl+Shift+L` | Segarkan daftar COM Ports |
| `Ctrl+Shift+K` | Sambungkan port yang dipilih |
| `Ctrl+Shift+X` | Putuskan koneksi USB |
| `Ctrl+Shift+P` | Jeda atau lanjutkan tampilan Monitor |
| `Ctrl+Shift+D` | Buka atau tutup panel Diagnostics di Monitor |
| `Ctrl+Shift+U` | Buka dialog Periksa Update |

## Perbarui aplikasi

Pada rilis yang mendukung pembaruan aplikasi desktop, buka **Bantuan → Periksa Update…** untuk melihat versi baru dan catatan rilis. Pilih **Download**, lalu **Install dan Restart** saat siap. Pemasangan menghentikan perekaman telemetri dan membuka kembali aplikasi.

Jika Anda memakai versi `0.1.0`, unduh dan jalankan installer terbaru secara manual untuk mendapatkan fitur pembaruan. Lihat versi yang terpasang di **Bantuan → Tentang**. [GitHub Releases](https://github.com/baaaaan1/SolderLink/releases)

Saat beralih dari T210 Link ke SolderLink, Windows mencatat keduanya sebagai instalasi terpisah. Setelah SolderLink berjalan, hapus instalasi T210 Link melalui **Settings → Apps → Installed apps**. Biarkan opsi hapus data aplikasi tidak dicentang agar pengaturan dan data lokal tetap tersedia di SolderLink.

## Perbarui firmware stasiun

Gunakan bootloader USB T210 v3 dan pilih paket firmware resmi `.t210` v3. Rilis Windows SolderLink dengan kunci firmware tertanam memverifikasi tanda tangan Ed25519 paket secara otomatis sebelum menghubungi bootloader. Aplikasi menghentikan pembaruan jika tanda tangan, panjang, atau SHA-512 citra gagal diverifikasi.

> [!IMPORTANT]
> Migrasi dari bootloader v1 atau v2 memerlukan pemasangan ulang satu kali melalui ST-Link. Gunakan HEX gabungan bootloader dan aplikasi v3. Setelah itu, pembaruan berikutnya bisa dilakukan lewat USB. [Panduan migrasi T210 High-End](https://github.com/baaaaan1/T210-High-End/blob/main/wiki/usb-update.md)

### Pasang paket lewat USB

1. Di tab **Firmware**, klik **Pilih .t210** dan buka paket resmi.
2. Pilih mode **USB serial** dan port COM stasiun, lalu klik **Pasang Firmware**. Setelah paket lolos pemeriksaan, Monitor melepas koneksi dan aplikasi memeriksa protokol serta nomor urut USB stasiun.
3. Saat diminta konfirmasi, lepas tombol **ATAS** minimal 100 ms, tahan minimal satu detik, lalu lepaskan lagi dalam 30 detik. Tombol **BAWAH** membatalkan. SolderLink mengirim ACK setelah stasiun mengonfirmasi pemanas OFF, lalu menunggu bootloader HID dengan nomor seri yang sama.
4. Biarkan USB tetap tersambung hingga **Firmware terverifikasi**. Setelah stasiun kembali ke CDC, aplikasi memeriksa nomor urut USB `fw` dan status `rearm=1`, lalu membuka kembali monitor jika sumbernya **Live USB**.
5. Tahan lalu lepaskan tombol **OK** pada stasiun untuk mengaktifkan pemanas kembali. Jika persetujuan dibatalkan atau kedaluwarsa, konfirmasi **OK** juga diperlukan untuk membuka kunci pemanas.

### Pemulihan USB

Gunakan **Pemulihan USB** jika transfer terputus dan stasiun masih berada dalam bootloader HID v3.

1. Jika perlu masuk ke HID secara manual, tahan **OK** saat menyalakan stasiun. Lepaskan setelah perangkat masuk HID.
2. Buka **Firmware → Pemulihan USB**. Pilih nomor seri dari daftar **Nomor seri USB tersimpan** atau ketik secara manual.
3. Pilih paket `.t210` v3 yang sesuai, lalu pilih **Pasang lewat Pemulihan**.

### Nomor seri USB

Jika aplikasi gagal menyimpan nomor seri saat memeriksa pembaruan, klik **Salin nomor seri** dan catat nomornya. Setelah itu, coba simpan lagi atau lanjutkan pemasangan.

Salinan lokal juga bisa dibuka dari bilah alamat File Explorer dengan menempel `%LOCALAPPDATA%\id.abtoolkit.t210-link\station-usb-serials.txt`. File ini berisi satu nomor seri USB unik per baris. Aplikasi mencatatnya setelah menerima laporan Live USB yang valid atau saat mengenali stasiun pada alur pembaruan firmware.

### Batas versi firmware

Bootloader di MCU mengizinkan pemasangan ulang versi yang sama. Paket di bawah batas versi yang tersimpan di stasiun ditolak, termasuk lewat **Pemulihan USB**. SolderLink juga memeriksa nomor urut USB `fw` sebelum transfer. Jika batasnya 11, paket dengan nomor urut 10 ditolak dan paket 11 bisa dipasang ulang, meskipun versi yang tampil adalah **Nepto v1**.

Jurnal versi yang tidak valid atau sudah penuh saat perlu menaikkan versi memerlukan servis melalui ST-Link.

### Format paket firmware

Di repositori T210-High-End, `pio run -e t210_usb_app` menghasilkan `firmware.bin`. Tim rilis mengemas dan menandatangani citra tersebut dengan `scripts/usb_update.py sign`. Kunci privat tetap di sistem rilis. Jika Anda memilih berkas `.bin`, panel **Firmware** akan meminta paket `.t210` yang sudah ditandatangani. [Panduan pengemasan firmware](https://github.com/baaaaan1/T210-High-End/blob/main/wiki/usb-update.md)
