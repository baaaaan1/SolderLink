# Panduan kontribusi T210 Link

Siapkan proyek dengan mengikuti [panduan mulai cepat](README.md#mulai-cepat).

## Laporkan masalah

Sertakan langkah untuk mengulang masalah, hasil yang muncul, hasil yang diharapkan, serta versi aplikasi dan Windows. Untuk masalah **Live USB**, cantumkan build firmware, port COM, dan pesan yang muncul di **Diagnostics**.

## Ajukan pull request

1. Buat branch dari `main` untuk perubahan Anda.
2. Jalankan pemeriksaan yang sesuai dengan perubahan. [Panduan pengujian](docs/pengujian.md).
3. Buka pull request ke `main`. Jelaskan perubahan, hasil uji, dan perilaku perangkat fisik yang masih perlu diverifikasi. Sertakan tangkapan layar jika membantu menjelaskan perubahan tampilan.

Pembagian tugas antara Rust dan Svelte serta aturan telemetri ada di [AGENTS.md](AGENTS.md).

## Simpan berkas pengujian

Simpan rekaman USB mentah untuk pekerjaan lokal di `captures/`. Contoh yang dipakai oleh tes parser tersedia di [fixture telemetri](src-tauri/tests/fixtures/). Git juga mengabaikan hasil kompilasi, installer, skema Tauri yang dihasilkan, serta salinan posisi jendela yang disimpan di akar proyek. [Aturan `.gitignore`](.gitignore).
