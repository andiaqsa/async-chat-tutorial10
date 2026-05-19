## Experiment 2.1: Original code of broadcast chat

![alt text](image.png)

![alt text](image-1.png)
![alt text](image-2.png)
![alt text](image-3.png)
![alt text](image-4.png)

**How to run it:**
1. Buka satu terminal dan jalankan `cargo run --bin server` untuk menyalakan WebSocket server di port 2000.
2. Buka empat terminal baru dan jalankan `cargo run --bin client` di masing-masing terminal. Program client akan otomatis terhubung ke IP `127.0.0.1:2000`.

**What happens when you type some text in the clients:**

Ketika teks saya ketikkan di salah satu client dan Enter ditekan:
1. `stdin.next_line()` menangkap teks tersebut lalu mengirimkannya ke server melalui websocket stream (`ws_stream.send`).
2. Server mendeteksi adanya pesan masuk dari fungsi `ws_stream.next()`.
3. Server memformat pesan tersebut menjadi `{IP_Address}: {Teks}` lalu menyebarkannya ke channel broadcast (`bcast_tx.send`).
4. Semua client terhubung yang berlangganan (termasuk pengirim asli) akan menerima pesan tersebut dari broadcast channel dan server meneruskannya kembali ke `ws_stream` masing-masing client untuk dicetak di terminal. Macro `tokio::select!` memungkinkan client dan server menunggu input dari jaringan dan keyboard secara bersamaan tanpa terblokir.