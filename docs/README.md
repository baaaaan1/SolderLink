# Dokumentasi SolderLink

[← README proyek](../README.md) · [🤝 Panduan kontribusi](../CONTRIBUTING.md)

## Untuk pengguna

- 📦 [Pasang SolderLink di Windows](../README.md#instalasi)
- 🔌 [Hubungkan stasiun](penggunaan.md#hubungkan-stasiun-melalui-usb) atau [coba simulasi](penggunaan.md#coba-simulasi)
- 📈 [Baca grafik dan Diagnostics](penggunaan.md#baca-grafik-dan-diagnostik), [lihat versi firmware](penggunaan.md#lihat-versi-firmware-stasiun), atau [lihat pintasan keyboard](penggunaan.md#pintasan-keyboard)
- 🔄 [Perbarui aplikasi desktop](penggunaan.md#perbarui-aplikasi), [pasang firmware stasiun](penggunaan.md#perbarui-firmware-stasiun), atau [periksa batas versi USB](penggunaan.md#batas-versi-firmware)

## Untuk pengembang

- 🛠️ [Jalankan aplikasi dari kode sumber](../README.md#mulai-cepat)
- 🔎 [Baca referensi telemetri USB](telemetri-usb.md), termasuk [banner `device_info`](telemetri-usb.md#identitas-stasiun) dan [aturan tampilan data](telemetri-usb.md#kapan-data-muncul-di-monitor)
- 🧪 [Jalankan pemeriksaan otomatis](pengujian.md#pemeriksaan-otomatis), [lihat cuplikan telemetri](pengujian.md#fixture-telemetri), atau [uji identitas firmware di Windows](pengujian.md#uji-identitas-firmware)
- 📦 [Buat installer](rilis-windows.md#kompilasi-lokal), [siapkan updater aplikasi](rilis-windows.md#updater-aplikasi-desktop), [tanamkan kunci firmware](rilis-windows.md#verifikasi-firmware-t210), atau [terbitkan rilis Windows](rilis-windows.md#terbitkan-rilis)

## Alur data

Rust membaca data serial di thread terpisah, memvalidasi frame, dan mengirim telemetri melalui Tauri Channels. Svelte memakai data tersebut untuk menampilkan grafik serta status koneksi. [Pembaca serial](../src-tauri/src/usb_telemetry.rs) · [Parser frame](../src-tauri/src/usb_frame.rs)

Pengaturan build, jendela, dan updater aplikasi berada di konfigurasi Tauri. Izin API untuk jendela utama berada di berkas kapabilitas. [Konfigurasi Tauri](../src-tauri/tauri.conf.json) · [Kapabilitas jendela](../src-tauri/capabilities/main-window.json)
