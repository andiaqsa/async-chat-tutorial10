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


## Experiment 2.2: Modifying port

![alt text](image-5.png)
![alt text](image-6.png)
![alt text](image-7.png)
![alt text](image-8.png)

Untuk mengubah port menjadi 8080, modifikasi dilakukan pada dua belah pihak agar bisa saling terhubung:
1. **Di sisi Server (`src/bin/server.rs`)**: Mengubah `TcpListener::bind("127.0.0.1:2000")` menjadi `TcpListener::bind("127.0.0.1:8080")`. Ini memberitahu server untuk mendengarkan koneksi masuk pada port 8080.
2. **Di sisi Client (`src/bin/client.rs`)**: Mengubah parameter URI menjadi `Uri::from_static("ws://127.0.0.1:8080")`. Ini mengarahkan client untuk mencoba terhubung ke alamat IP dan port yang sesuai dengan server.

**Is it also using the same websocket protocol? Where is it defined?**
Ya, aplikasi ini tetap menggunakan protokol WebSocket yang sama. 
Protokol ini didefinisikan secara eksplisit di sisi **Client** pada bagian string URI `"ws://..."` (ws adalah singkatan dari websocket). Sedangkan di sisi **Server**, protokolnya didefinisikan secara implisit ketika koneksi TCP biasa (`socket`) di- *upgrade* menjadi koneksi WebSocket melalui pemanggilan fungsi `ServerBuilder::new().accept(socket).await`.


## Experiment 2.3: Small changes, add IP and Port

![alt text](image-9.png)
![alt text](image-10.png)
![alt text](image-11.png)
![alt text](image-12.png)

**Penjelasan Modifikasi:**
Pada eksperimen ini, saya melakukan modifikasi format cetakan (`println!`) pada file `server.rs` dan `client.rs`. 
- **Di sisi Server (`server.rs`)**: Saya mengubah log saat ada koneksi masuk untuk menampilkan identitas nama komputer beserta IP dan Port klien (`New connection from Andi's Computer{addr}`). Saya juga mengubah format log pesan yang diterima server menjadi `From client {addr} "{text}"`. Informasi IP dan Port klien (`addr`) didapatkan langsung dari hasil pemanggilan `listener.accept()`.
- **Di sisi Client (`client.rs`)**: Saya menambahkan awalan `"Andi's Computer - From server: "` pada setiap pesan yang dicetak ke terminal (baik pesan selamat datang maupun pesan *broadcast*). 
- Adapun data berupa `{IP}:{Port}` pengirim yang tampil di terminal klien sebenarnya dirangkai di dalam server (`format!("{addr}: {text}")`) sebelum dikirimkan ke *broadcast channel*, sehingga klien hanya bertugas menerimanya saja dan mencetaknya ke layar.