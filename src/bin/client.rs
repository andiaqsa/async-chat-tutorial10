use futures_util::stream::StreamExt;
use futures_util::SinkExt;
use http::Uri;
use tokio::io::{AsyncBufReadExt, BufReader};
use tokio_websockets::{ClientBuilder, Message};
use std::error::Error;

#[tokio::main]
async fn main() -> Result<(), Box<dyn Error + Send + Sync>> {
    let (mut ws_stream, _) =
        ClientBuilder::from_uri(Uri::from_static("ws://127.0.0.1:8080"))
            .connect()
            .await?;

    let stdin = tokio::io::stdin();
    let mut stdin = BufReader::new(stdin).lines();

    println!("Andi's Computer - From server: Welcome to chat! Type a message");

    loop {
        tokio::select! {
            // Menerima pesan dari server
            incoming = ws_stream.next() => {
                if let Some(Ok(msg)) = incoming {
                    if let Some(text) = msg.as_text() {
                        println!("Andi's Computer - From server: {text}");
                    }
                } else {
                    println!("Server disconnected.");
                    return Ok(());
                }
            }
            // Membaca input dari terminal (user)
            res = stdin.next_line() => {
                match res {
                    Ok(Some(line)) => ws_stream.send(Message::text(line)).await?,
                    Ok(None) => return Ok(()),
                    Err(e) => return Err(e.into()),
                }
            }
        }
    }
}