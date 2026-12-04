# Panduan kontribusi T210 Link

[← Kembali ke README](README.md) · [Panduan pengujian](docs/pengujian.md) · [Referensi telemetri USB](docs/telemetri-usb.md)

## Laporkan masalah

Cari laporan serupa di [GitHub Issues](https://github.com/baaaaan1/T210-Link/issues). Jika belum ada, buka issue dan pilih formulir **Laporan masalah**.

- Tulis langkah untuk mengulang masalah, hasil yang muncul, dan hasil yang diharapkan.
- Cantumkan versi T210 Link dan Windows. Versi aplikasi tersedia di **Bantuan → Tentang** atau **Help → About**.
- Untuk **Live USB**, sertakan build firmware, nomor port COM, dan pesan **Diagnostics** yang relevan. Lampirkan tangkapan layar jika membantu menjelaskan masalah.

## Ajukan pull request

1. Ikuti [panduan mulai cepat](README.md#mulai-cepat). Buat branch dari `main` untuk perubahan Anda.
2. Jalankan pemeriksaan yang sesuai dengan perubahan. [Panduan pengujian](docs/pengujian.md#pemeriksaan-otomatis).
3. Buka pull request ke `main`. Isi [templat pull request](.github/pull_request_template.md) dengan ringkasan, hasil pemeriksaan, dan pengujian perangkat fisik yang masih diperlukan. Jika perubahan menyelesaikan issue, tautkan dengan `Closes #123`.

## Simpan berkas pengujian

Simpan rekaman USB mentah di `captures/` untuk pekerjaan lokal. Letakkan cuplikan yang dipakai dalam tes di `src-tauri/tests/fixtures/` dan catat asal serta cakupannya. [Daftar fixture](docs/pengujian.md#fixture-telemetri) · [Aturan `.gitignore`](.gitignore).

Pembagian tanggung jawab Rust dan Svelte serta aturan telemetri tercantum di [AGENTS.md](AGENTS.md).
