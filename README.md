# T210 Link

Aplikasi desktop Windows untuk stasiun solder ABToolkit T210 High-End, berbasis Tauri v2, Svelte 5, TypeScript, dan Rust.

- **Monitor** menampilkan telemetri simulasi berlabel **Mock** pada 5 Hz. Grafik menampilkan hingga dua menit riwayat suhu ujung, suhu target, dan daya pemanas, dengan celah saat data hilang. **Pause View** menjeda grafik dan pembacaan sementara pengambilan sampel tetap berjalan, termasuk saat tab Firmware terbuka.
- **Firmware** menampilkan pesan “USB firmware update not yet available.” Versi ini mendukung pemantauan simulasi tanpa stasiun yang terhubung.

## Prasyarat Windows

- Node.js 22.12 atau lebih baru dalam seri 22, beserta npm. `package.json` mencantumkan versi Node.js lain yang didukung oleh toolchain frontend.
- Rust stable dengan toolchain MSVC dan komponen `rustfmt`.
- Microsoft C++ Build Tools dengan workload **Desktop development with C++**, serta Microsoft Edge WebView2 Runtime. [Panduan prasyarat Windows untuk Tauri](https://v2.tauri.app/start/prerequisites/#windows).

## Menjalankan aplikasi

Jalankan dari direktori proyek melalui PowerShell.

```powershell
npm ci
npm run tauri dev
```

Untuk membuat executable debug dengan aset frontend yang sudah tertanam, jalankan perintah berikut. Hasilnya tersedia di `src-tauri/target/debug/t210-link.exe`.

```powershell
npm run tauri build -- --debug --no-bundle
```

Untuk membuat installer Windows (NSIS), jalankan `npm run tauri build`. Installer tersedia di `src-tauri/target/release/bundle/nsis/`.

## Pemeriksaan

```powershell
npm run check
npm run build
Push-Location src-tauri
cargo fmt --check
cargo test --locked
Pop-Location
```

Tes Rust mencakup urutan status simulasi dan perbedaan antara daya pemanas 0% dan data yang tidak tersedia. Panduan arsitektur dan verifikasi perangkat ada di [AGENTS.md](AGENTS.md).
