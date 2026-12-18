# Product

<!-- impeccable:product-schema 1 -->

## Platform

web

## Users

SolderLink ditujukan untuk teknisi perbaikan ponsel, laptop, komputer desktop, dan perangkat elektronik lain, termasuk teknisi di pusat servis dan bengkel. Mereka memakai SolderLink di meja kerja untuk memantau ABToolkit T210 High-End dan menelusuri masalah stasiun atau koneksi USB.

## Product Purpose

SolderLink membantu pengguna memantau kondisi ABToolkit T210 High-End, memeriksa masalah perangkat atau koneksi, dan meninjau pembacaan terbaru. Pengguna dapat mengetahui sumber telemetri yang aktif, melihat apakah datanya masih segar, dan meninjau laporan stasiun saat terjadi perubahan kondisi atau gangguan.

## Positioning

SolderLink adalah aplikasi desktop pendamping untuk lini ABToolkit T210, T115, T245, dan T12. Live USB saat ini mendukung T210 High-End. Monitor membaca `main_off_only` dan `t210_status v=2`, lalu memakai frame `t210_ui` yang cocok untuk pembacaan tambahan dan pengaturan stasiun yang hanya dapat dibaca. Parser mengabaikan CSV T210 Connect lama. [Referensi telemetri](docs/telemetri-usb.md#format-yang-didukung)

## Operating Context

- Antarmuka Svelte berjalan di aplikasi desktop Windows berbasis Tauri v2 melalui Edge WebView2. Live USB dan pemeliharaan firmware stasiun memerlukan aplikasi desktop dan perangkat yang kompatibel.
- Pengguna mengaktifkan **USB Monitoring** pada stasiun, memilih port COM, lalu menyambungkan perangkat. Setelah kabel terlepas, pengguna dapat menyegarkan daftar port dan menyambungkan kembali dari menu **Koneksi**. **Sambung Ulang Otomatis** memakai identitas USB yang tersimpan jika tersedia.
- **Monitor** menampilkan suhu aktual, setpoint, dan duty pemanas pada sumbu waktu bersama ketika data tersedia. **Jeda** menahan angka dan grafik saat perekaman serta pemantauan koneksi berlanjut. **Diagnostics** menampilkan detail firmware dan koneksi USB.
- **Mock** memungkinkan pengguna mencoba Monitor tanpa perangkat, termasuk skenario pemanasan, siaga, tidur, gangguan, data kedaluwarsa, dan putus koneksi.

## Capabilities and Constraints

- Tampilkan pembacaan yang belum tersedia sebagai `—` dan pertahankan nilai nol yang valid. Buang frame yang dibatalkan, beri celah pada sampel yang tidak valid, kedaluwarsa, atau hilang, serta tandai pembacaan estimasi.
- Pembaruan firmware stasiun memerlukan bootloader USB v3 yang kompatibel, paket `.t210` v3 bertanda tangan, dan kunci publik rilis yang tepercaya. Pemasangan mensyaratkan protokol serta paket yang kompatibel dan konfirmasi dari stasiun bahwa pemanas mati. Updater mengelola koneksi selama peralihan ke bootloader dan memeriksa versi firmware setelah stasiun tersambung kembali. Jika gagal, tampilkan tahap yang gagal dan tindakan pemulihan yang didukung.
- Pembaruan firmware stasiun memakai USB. Pembaruan aplikasi desktop memakai GitHub Releases. Verifikasi rilis firmware mencakup uji fisik di Windows untuk cabut dan pasang ulang kabel, peralihan ke bootloader, dan pemulihan.

## Brand Commitments

- Nama aplikasi adalah **SolderLink**. Live USB saat ini mendukung **ABToolkit T210 High-End**.
- Pertahankan tata letak bergaya instrumen meja kerja saat menyempurnakan Monitor. Gunakan nama **Live USB**, **Mock**, **Monitor**, **Diagnostics**, dan **Firmware** secara konsisten di antarmuka serta dokumentasi.
- Antarmuka mendukung bahasa Inggris dan bahasa Indonesia. Bahasa Inggris menjadi pilihan bawaan, dan aplikasi menyimpan pilihan bahasa pengguna.

## Evidence on Hand

- Cara menyiapkan stasiun, mengontrol Monitor, menyambungkan ulang, dan memulihkan pembaruan. [Panduan penggunaan](docs/penggunaan.md)
- Kolom protokol, sumber data, estimasi, dan aturan ketersediaan pembacaan. [Referensi telemetri USB](docs/telemetri-usb.md)
- Keluaran `main_off_only` dari tes host firmware, rekaman COM4 untuk `t210_ui` lengkap dan ringkas, pasangan telemetri v2, serta CSV lama untuk menguji penolakan format. [Cuplikan pengujian](src-tauri/tests/fixtures/) · [Asal cuplikan dan uji Windows](docs/pengujian.md)

## Product Principles

- Tampilkan sumber telemetri, status kedaluwarsa, dan ketersediaan data di tempat pengguna membaca hasil.
- Bantu pengguna meninjau kejadian tanpa menghentikan perekaman.
- Tandai simulasi selama pemantauan berlangsung.
- Gunakan laporan stasiun untuk memastikan kesiapan dan keberhasilan pemasangan firmware. Tampilkan tindakan pemulihan yang didukung perangkat dan updater.

## Accessibility & Inclusion

Pastikan menu dapat dioperasikan dengan keyboard dan fokus kembali ke tombol pembuka saat menu ditutup. Pertahankan keterbacaan informasi koneksi dan status pada jendela ringkas.
