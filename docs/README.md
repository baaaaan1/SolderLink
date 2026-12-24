# Dokumentasi SolderLink

[← README proyek](../README.md) · [🤝 Panduan kontribusi](../CONTRIBUTING.md) · [🐛 Laporkan masalah](https://github.com/baaaaan1/SolderLink/issues/new/choose)

[Untuk pengguna](#untuk-pengguna) · [Untuk pengembang](#untuk-pengembang) · [Alur data](#alur-data)

## Untuk pengguna

| Kebutuhan | Panduan |
| --- | --- |
| 📦 Mulai di Windows | [Pasang SolderLink](../README.md#instalasi) · [Coba tanpa stasiun](penggunaan.md#coba-simulasi) |
| 🔌 Hubungkan T210 High-End | [Pilih port dan sambungkan](penggunaan.md#hubungkan-stasiun-melalui-usb) · [Sambungkan kembali](penggunaan.md#sambungkan-kembali) |
| 📈 Pantau stasiun | [Grafik dan Diagnostics](penggunaan.md#baca-grafik-dan-diagnostik) · [Versi firmware](penggunaan.md#lihat-versi-firmware-stasiun) |
| ⌨️ Atur antarmuka | [Tema dan ukuran jendela](penggunaan.md#atur-tampilan) · [Pintasan keyboard](penggunaan.md#pintasan-keyboard) |
| 🔄 Perbarui aplikasi | [Pembaruan desktop dan migrasi dari T210 Link](penggunaan.md#perbarui-aplikasi) |
| 🛠️ Perbarui stasiun | [Pasang firmware](penggunaan.md#perbarui-firmware-stasiun) · [Pemulihan USB](penggunaan.md#pemulihan-usb) · [Batas versi](penggunaan.md#batas-versi-firmware) |

[Baca panduan penggunaan lengkap](penggunaan.md)

## Untuk pengembang

| Kebutuhan | Panduan |
| --- | --- |
| 💻 Jalankan dari kode sumber | [Prasyarat](../README.md#prasyarat) · [Mulai cepat](../README.md#mulai-cepat) · [Struktur proyek](../README.md#struktur-proyek) |
| 🔎 Baca protokol CDC | [Format telemetri](telemetri-usb.md#format-yang-didukung) · [Identitas stasiun](telemetri-usb.md#identitas-stasiun) · [Contoh frame](telemetri-usb.md#contoh-frame) |
| 🧪 Uji perubahan | [Pemeriksaan otomatis](pengujian.md#pemeriksaan-otomatis) · [Cuplikan telemetri](pengujian.md#fixture-telemetri) · [Uji Diagnostics](pengujian.md#uji-tampilan-diagnostics) |
| 🔌 Uji perangkat di Windows | [Live USB](pengujian.md#uji-live-usb-di-windows) · [Identitas firmware](pengujian.md#uji-identitas-firmware) · [Pembaruan firmware](pengujian.md#uji-pembaruan-firmware-di-windows) |
| 📦 Siapkan rilis | [Kompilasi lokal](rilis-windows.md#kompilasi-lokal) · [Kunci updater](rilis-windows.md#updater-aplikasi-desktop) · [Kunci firmware](rilis-windows.md#verifikasi-firmware-t210) · [Penerbitan](rilis-windows.md#terbitkan-rilis) |

## Alur data

1. **Rust** membuka port serial di thread terpisah dan memvalidasi setiap frame. [Pembaca USB](../src-tauri/src/usb_telemetry.rs) · [Parser CDC](../src-tauri/src/usb_frame.rs)
2. **Tauri Channels** mengirim telemetri, identitas perangkat, dan status koneksi ke antarmuka. [Kontrak telemetri](../src/telemetry.ts) · [Konfigurasi Tauri](../src-tauri/tauri.conf.json)
3. **Svelte** menampilkan status dan grafik dengan riwayat hingga 120 detik. [Monitor](../src/App.svelte) · [Grafik](../src/TelemetryChart.svelte) · [Aturan tampilan data](telemetri-usb.md#kapan-data-muncul-di-monitor)

Pembaruan firmware stasiun memakai USB. Pembaruan aplikasi desktop memakai GitHub Releases. [Updater stasiun](../src-tauri/src/station_firmware.rs) · [Updater aplikasi](../src-tauri/src/app_update.rs)
