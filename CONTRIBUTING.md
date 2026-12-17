# Panduan kontribusi SolderLink

[← Kembali ke README](README.md) · [📚 Dokumentasi](docs/README.md) · [🐞 Laporan masalah](#laporkan-masalah) · [🔀 Pull request](#ajukan-pull-request) · [🧪 Berkas pengujian](#simpan-berkas-pengujian)

## Laporkan masalah

Cari laporan serupa di [GitHub Issues](https://github.com/baaaaan1/SolderLink/issues). Jika belum ada, pilih formulir **Laporan masalah** saat [membuat issue](https://github.com/baaaaan1/SolderLink/issues/new/choose).

- Gunakan judul yang menyebut bagian aplikasi dan gejalanya. Tulis langkah untuk mengulang masalah, hasil yang muncul, dan hasil yang diharapkan.
- Cantumkan versi SolderLink dan Windows. Versi aplikasi tersedia di **Bantuan → Tentang** atau **Help → About**.
- Untuk **Live USB**, sertakan build firmware, nomor port COM, dan pesan **Diagnostics** yang relevan. Untuk pembaruan firmware, sertakan tahap terakhir yang ditampilkan aplikasi. Lampirkan tangkapan layar jika membantu menjelaskan masalah.
- Samarkan nomor seri perangkat dan data pribadi dalam lampiran yang akan dipublikasikan.

## Ajukan pull request

1. Gunakan repositori utama jika memiliki akses tulis, atau buat fork. Buat branch kerja dari `main` dan siapkan lingkungan. [Panduan mulai cepat](README.md#mulai-cepat)
2. Ajukan satu perubahan yang fokus. Perbarui panduan terkait jika langkah pengguna berubah. [Indeks dokumentasi](docs/README.md)
3. Jalankan pemeriksaan yang relevan. Untuk perubahan terkait perangkat, catat hasil uji fisik dan skenario yang belum diuji. [Pemeriksaan otomatis](docs/pengujian.md#pemeriksaan-otomatis)
4. Buka pull request ke `main` dan isi templat. Jika perubahan menyelesaikan issue, gunakan `Closes #123` dengan nomor yang sesuai. [Templat pull request](.github/pull_request_template.md)

## Simpan berkas pengujian

Simpan rekaman USB mentah di `captures/` untuk pekerjaan lokal. Letakkan cuplikan yang dipakai dalam tes di `src-tauri/tests/fixtures/` dan catat sumber serta skenarionya. [Daftar fixture](docs/pengujian.md#fixture-telemetri) · [Aturan `.gitignore`](.gitignore).
