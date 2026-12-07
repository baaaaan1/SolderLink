# Panduan kontribusi T210 Link

[← Kembali ke README](README.md) · [🐞 Laporan masalah](#laporkan-masalah) · [🔀 Pull request](#ajukan-pull-request) · [🧪 Berkas pengujian](#simpan-berkas-pengujian)

## Laporkan masalah

Cari laporan serupa di [GitHub Issues](https://github.com/baaaaan1/T210-Link/issues). Jika belum ada, pilih formulir **Laporan masalah** saat [membuat issue](https://github.com/baaaaan1/T210-Link/issues/new/choose).

- Tulis langkah untuk mengulang masalah, hasil yang muncul, dan hasil yang diharapkan.
- Cantumkan versi T210 Link dan Windows. Versi aplikasi tersedia di **Bantuan → Tentang** atau **Help → About**.
- Untuk **Live USB**, sertakan build firmware, nomor port COM, dan pesan **Diagnostics** yang relevan. Untuk pembaruan firmware, sertakan tahap terakhir yang ditampilkan aplikasi. Lampirkan tangkapan layar jika membantu menjelaskan masalah.

## Ajukan pull request

1. Buat branch dari `main` dan siapkan lingkungan dengan [panduan mulai cepat](README.md#mulai-cepat).
2. Jalankan [pemeriksaan otomatis](docs/pengujian.md#pemeriksaan-otomatis) yang sesuai dengan perubahan. Untuk perubahan yang melibatkan perangkat, catat hasil uji fisik atau bagian yang masih perlu diuji.
3. Buka pull request ke `main`. Isi [templat pull request](.github/pull_request_template.md) dengan ringkasan dan hasil pemeriksaan. Jika perubahan menyelesaikan issue, tautkan dengan `Closes #123`.

## Simpan berkas pengujian

Simpan rekaman USB mentah di `captures/` untuk pekerjaan lokal. Letakkan cuplikan yang dipakai dalam tes di `src-tauri/tests/fixtures/` dan catat asal serta cakupannya. [Daftar fixture](docs/pengujian.md#fixture-telemetri) · [Aturan `.gitignore`](.gitignore).

Pembagian tanggung jawab Rust dan Svelte serta aturan telemetri tercantum di [AGENTS.md](AGENTS.md).
