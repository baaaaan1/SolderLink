# Panduan kontribusi SolderLink

[← README proyek](README.md) · [📚 Dokumentasi](docs/README.md)

[🐛 Laporan masalah](#laporkan-masalah) · [🔀 Pull request](#ajukan-pull-request) · [🧪 Berkas pengujian](#simpan-berkas-pengujian)

## Laporkan masalah

Cari laporan serupa di [GitHub Issues](https://github.com/baaaaan1/SolderLink/issues). Jika belum ada, pilih formulir **Laporan masalah** saat [membuat issue](https://github.com/baaaaan1/SolderLink/issues/new/choose).

- Gunakan judul yang menyebut bagian aplikasi dan gejalanya. Tulis langkah untuk mengulang masalah, hasil yang muncul, dan hasil yang diharapkan.
- Cantumkan versi SolderLink dan Windows. Versi aplikasi tersedia di **Bantuan → Tentang** atau **Help → About**.
- Untuk **Live USB**, sertakan model stasiun, nomor port COM, kondisi **USB Monitoring**, dan pesan **Diagnostics** yang relevan. Jika tersedia, salin versi dari **Diagnostics → Station**. Untuk pembaruan firmware, sertakan tahap terakhir yang ditampilkan aplikasi. [Cara melihat versi firmware](docs/penggunaan.md#lihat-versi-firmware-stasiun)
- Samarkan nomor seri perangkat dan data pribadi dalam lampiran yang akan dipublikasikan.

## Ajukan pull request

1. **Siapkan branch.** Buat branch kerja dari `main` di repositori utama jika memiliki akses tulis, atau di fork Anda. [Panduan mulai cepat](README.md#mulai-cepat)
2. **Buat perubahan.** Usahakan setiap pull request membahas satu perubahan. Perbarui panduan saat langkah pengguna berubah. [Indeks dokumentasi](docs/README.md)
3. **Periksa hasil.** Jalankan `npm run check` untuk perubahan antarmuka. Untuk Rust, jalankan `cargo fmt --check` dan `cargo test --locked` dari `src-tauri/`. Jika perubahan terkait perangkat, catat hasil uji fisik dan skenario yang belum diuji. [Panduan pengujian](docs/pengujian.md)
4. **Buka pull request ke `main`.** Isi ringkasan dan hasil verifikasi. Jika perubahan menyelesaikan issue, gunakan `Closes #123` dengan nomor yang sesuai. [Templat pull request](.github/pull_request_template.md)

## Simpan berkas pengujian

- Simpan rekaman USB mentah di `captures/` untuk pekerjaan lokal. [Aturan `.gitignore`](.gitignore)
- Letakkan cuplikan yang dipakai dalam tes di `src-tauri/tests/fixtures/`. Catat asal, versi firmware jika diketahui, dan skenario yang dicakup. [Daftar fixture](docs/pengujian.md#fixture-telemetri)
