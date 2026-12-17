# Panduan Build APK Android (AURORA Akuntansi Utama - Full Rust + Slint)

## 1. Struktur Workspace (`E:\Aurora_Android`)
- `crates\aurora_core`: Logic akuntansi murni (tanpa `axum`/`tokio`/UI), memakai `rusqlite (bundled)` + `rust_decimal` dengan skema SQLite identik `E:\Aurora\src\db.rs`.
- `crates\aurora_android`: UI native Android memakai **Slint** (`ui\app.slint`, tanpa WebView) dengan layout ponsel 1 kolom & **Bottom Navigation Bar** 4 tab (**Beranda**, **Jurnal**, **Kas/Bank**, **Laporan**).

## 2. Prasyarat Toolchain (Belum terpasang di perangkat `Dharu`)
Berdasarkan audit langsung pada `Dharu`, jalankan langkah berikut satu kali:
1. Tambah target Android di Rust:
   ```powershell
   rustup target add aarch64-linux-android
   ```
2. Pasang JDK (`javac`), Android SDK, dan Android NDK (bisa via Android Studio atau Command Line Tools), lalu set variabel environment:
   - `ANDROID_HOME` (contoh: `C:\Users\<user>\AppData\Local\Android\Sdk`)
   - `ANDROID_NDK_ROOT` (contoh: `C:\Users\<user>\AppData\Local\Android\Sdk\ndk\<versi>`)
   - `JAVA_HOME` (contoh: path folder `jbr` atau JDK)
3. Pasang tool pembungkus APK untuk Slint:
   ```powershell
   cargo install cargo-apk2
   ```

## 3. Build & Jalankan
- Uji logic akuntansi (di Windows):
  ```powershell
  cargo test -p aurora_core
  ```
- Preview UI ponsel di desktop Windows:
  ```powershell
  cargo run -p aurora_android
  ```
- Build APK release untuk HP Android (`arm64-v8a`):
  ```powershell
  cargo apk2 build --manifest-path crates\aurora_android\Cargo.toml --target aarch64-linux-android --lib --release
  ```
  File APK dihasilkan di `target\release\apk\`.

## 4. Catatan Lisensi Slint
Slint memakai lisensi ganda (**GPLv3** untuk open-source, atau lisensi komersial jika didistribusikan *closed-source*).
