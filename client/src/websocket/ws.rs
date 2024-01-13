use futures::{stream::SplitSink, SinkExt, StreamExt};
use leptos::{logging, spawn_local};
use reqwasm::websocket::{futures::WebSocket, Message};

pub struct WS {
    pub write: SplitSink<WebSocket, Message>,
}

impl Default for WS {
    fn default() -> Self {
        WS::new()
    }
}

impl WS {
    pub fn new() -> WS {
        let (write, mut read) =
            WebSocket::open("ws://127.0.0.1:8000/799377f7-8053-4043-b2d0-973ab81397f0")
                .unwrap()
                .split();

        spawn_local(async move {
            while let Some(msg) = read.next().await {
                match msg {
                    Ok(message) => match message {
                        Message::Text(content) => logging::log!("Received message: {}", content),
                        _ => panic!("WebSocket message is not in TEXT format"),
                    },
                    Err(err) => panic!("WebSocket error {}", err),
                }
            }
        });

        WS { write }
    }

    pub async fn send_message(&mut self, text: &str) {
        self.write
            .send(Message::Text(text.to_string()))
            .await
            .unwrap();
    }
}
