use futures::{stream::SplitSink, SinkExt, StreamExt};
use leptos::{logging, spawn_local};
use reqwasm::websocket::{futures::WebSocket, Message};

pub struct WebSocketConnection {
    pub writer: SplitSink<WebSocket, Message>,
}

impl Default for WebSocketConnection {
    fn default() -> Self {
        WebSocketConnection::new(None)
    }
}

impl WebSocketConnection {
    pub fn new(game_code: Option<String>) -> WebSocketConnection {
        let url = if let Some(game_code) = game_code {
            format!("ws://127.0.0.1:8000/game/join/{}", game_code)
        } else {
            "ws://127.0.0.1:8000/game/create/".to_string()
        };

        let (writer, mut reader) = WebSocket::open(&url).unwrap().split();

        spawn_local(async move {
            while let Some(msg) = reader.next().await {
                match msg {
                    Ok(message) => match message {
                        Message::Text(content) => logging::log!("Received message: {}", content),
                        _ => panic!("WebSocket message is not in TEXT format"),
                    },
                    Err(err) => panic!("WebSocket error {}", err),
                }
            }
        });

        WebSocketConnection { writer }
    }

    #[allow(dead_code)] // TODO: Remove once used
    pub async fn send_message(&mut self, text: &str) {
        self.writer
            .send(Message::Text(text.to_string()))
            .await
            .unwrap();
    }
}
