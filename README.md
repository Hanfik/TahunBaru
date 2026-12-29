# Selamat Tahun Baru 🎆

Countdown realtime dan kembang api, ditulis dengan **Rust → WebAssembly** (tanpa framework).

## Deploy ke Vercel
Lewat GitHub: push folder ini ke repo, lalu di Vercel pilih **Add New → Project** dan impor repo tersebut.
Semua pengaturan sudah ada di `vercel.json`.

Lewat CLI:

    npm i -g vercel
    vercel --prod

Build pertama mengunduh toolchain Rust, jadi butuh waktu lebih lama daripada website statis biasa.

## Jalankan lokal (Linux, macOS, atau WSL; butuh rustup)

    bash build.sh
    python3 -m http.server 8000 -d dist

Buka http://localhost:8000. Tambahkan `?demo` di URL untuk melihat pergantian tahun dalam 10 detik.

## Perilaku
- Waktu mengikuti zona waktu perangkat pengunjung (WIB, WITA, WIT, dll.).
- Kembang api mulai pukul 23:59:59, lalu pesta besar 90 detik saat pergantian tahun, lalu countdown langsung ke tahun berikutnya.
- Tulisan "Selamat Tahun Baru" hanya tampil sepanjang Januari; di luar itu yang tampil hanya countdown.
- Berlaku terus setiap tahun tanpa perlu diubah.

## Struktur
    src/lib.rs        pintu masuk crate
    src/app.rs        countdown, DOM, event
    src/fireworks.rs  mesin partikel kembang api
    src/time.rs       logika waktu + unit test (cargo test)
    web/              HTML dan CSS
