use futures_util::sink::SinkExt;
use futures_util::stream::StreamExt;
use std::error::Error;
use std::net::SocketAddr;
use tokio::net::{TcpListener, TcpStream};
use tokio::sync::broadcast::{channel, Sender};
use tokio_websockets::{Message, ServerBuilder, WebSocketStream};

async fn handle_connection(
    addr: SocketAddr,
    mut ws_stream: WebSocketStream<TcpStream>,
    bcast_tx: Sender<String>,
) -> Result<(), Box<dyn Error + Send + Sync>> {
    // mendaftarkan receiver baru ke broadcast channel
    let mut bcast_rx = bcast_tx.subscribe();

    loop {
        tokio::select! {
            //Menerima pesan dari client
            incoming = ws_stream.next() => {
                let msg = match incoming {
                    Some(Ok(msg)) => msg,
                    Some(Err(e)) => return Err(e.into()),
                    None => return Ok(()),
                };
                
                if let Some(text) = msg.as_text() {
                    println!("From client {addr} \"{text}\"");
                    // Kirim pesan ke semua client yang terhubung
                    let _ = bcast_tx.send(format!("{addr}: {text}"));
                }
            }
            //Menerima pesan dari channel broadcast dan kirim ke client ini
            msg = bcast_rx.recv() => {
                ws_stream.send(Message::text(msg?)).await?;
            }
        }
    }
}

#[tokio::main]
async fn main() -> Result<(), Box<dyn Error + Send + Sync>> {
    let (bcast_tx, _) = channel(16);

    let listener = TcpListener::bind("127.0.0.1:8080").await?;
    println!("Server is listening on port 8080...");

    loop {
        let (socket, addr) = listener.accept().await?;
        println!("New connection from Andi's Computer{addr}");
        let bcast_tx = bcast_tx.clone();
        
        tokio::spawn(async move {
            match ServerBuilder::new().accept(socket).await {
                Ok((_req, ws_stream)) => {
                    if let Err(e) = handle_connection(addr, ws_stream, bcast_tx).await {
                        println!("Error processing connection {addr}: {e}");
                    }
                }
                Err(e) => println!("Failed to accept connection: {e}"),
            }
        });
    }
}