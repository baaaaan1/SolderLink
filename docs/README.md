# Dokumentasi SolderLink

[← Kembali ke README](../README.md) · [Panduan kontribusi](../CONTRIBUTING.md)

| Panduan | Langsung ke |
| --- | --- |
| [📖 Penggunaan](penggunaan.md) | [Simulasi](penggunaan.md#coba-simulasi), [koneksi USB](penggunaan.md#hubungkan-stasiun-melalui-usb), [Diagnostics](penggunaan.md#baca-grafik-dan-diagnostik), [pembaruan firmware](penggunaan.md#perbarui-firmware-stasiun) |
| [🔌 Telemetri Live USB](telemetri-usb.md) | [Identitas stasiun](telemetri-usb.md#identitas-stasiun), [contoh frame](telemetri-usb.md#contoh-frame), [data di Monitor](telemetri-usb.md#kapan-data-muncul-di-monitor) |
| [🧪 Pengujian](pengujian.md) | [Pemeriksaan otomatis](pengujian.md#pemeriksaan-otomatis), [fixture telemetri](pengujian.md#fixture-telemetri), [uji perangkat](pengujian.md#uji-live-usb-di-windows) |
| [📦 Kompilasi dan rilis Windows](rilis-windows.md) | [Kompilasi lokal](rilis-windows.md#kompilasi-lokal), [penandatanganan](rilis-windows.md#siapkan-penandatanganan), [publikasi rilis](rilis-windows.md#terbitkan-rilis) |

## Alur data

Rust membaca data serial di thread terpisah dan mengirim telemetri ke antarmuka Svelte melalui Tauri Channels. Pengaturan build, jendela, dan updater desktop ada di [konfigurasi Tauri](../src-tauri/tauri.conf.json). Izin API untuk jendela utama ada di [kapabilitas jendela](../src-tauri/capabilities/main-window.json).
