use futures::{stream::SplitSink, SinkExt, StreamExt};
use leptos::{logging, spawn_local};
use reqwasm::websocket::{futures::WebSocket, Message};

pub struct WS {
    pub write: SplitSink<WebSocket, Message>,
}

impl Default for WS {
    fn default() -> Self {
        WS::new(None)
    }
}

impl WS {
    pub fn new(room_id: Option<String>) -> WS {
        let url = if let Some(room_id) = room_id {
            format!("ws://127.0.0.1:8000/room/join/{}", room_id)
        } else {
            "ws://127.0.0.1:8000/room/create/".to_string()
        };
        
        let (write, mut read) =
            WebSocket::open(&url)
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
