use crate::constants::{CLIENT_TIMEOUT, DEFAULT_GAME_CODE, HEARTBEAT_INTERVAL};
use crate::websocket::server::Server;
use actix::dev::ContextFutureSpawner;
use actix::{fut, ActorContext, ActorFuture, WrapFuture};
use actix::{Actor, Addr, Running, StreamHandler};
use actix::{AsyncContext, Handler};
use actix_web_actors::ws::{self, Message::Text};
use std::time::Instant;
use uuid::Uuid;

use super::models::connection_to_server_messages::{
    Connect, Disconnect, PlayerToServerMessageWrapper,
};
use super::models::messages::ServerToPlayerMessage;

pub struct WebSocketConnection {
    player_id: Uuid,
    username: String,
    game_code: u16,
    server_addr: Addr<Server>,
    heartbeat: Instant,
}

impl WebSocketConnection {
    pub fn new(game_code: u16, server_addr: Addr<Server>, username: String) -> WebSocketConnection {
        WebSocketConnection {
            player_id: Uuid::new_v4(),
            game_code,
            server_addr,
            heartbeat: Instant::now(),
            username,
        }
    }

    fn heartbeat(&self, ctx: &mut ws::WebsocketContext<Self>) {
        ctx.run_interval(HEARTBEAT_INTERVAL, |act, ctx| {
            if Instant::now().duration_since(act.heartbeat) > CLIENT_TIMEOUT {
                println!("Heartbeat failed, disconnecting player!");
                ctx.stop();
                return;
            }

            ctx.ping(b"Ping");
        });
    }
}

impl Actor for WebSocketConnection {
    type Context = ws::WebsocketContext<Self>;

    fn started(&mut self, ctx: &mut Self::Context) {
        self.heartbeat(ctx);

        let game_code = self.game_code;

        let addr = ctx.address();
        self.server_addr
            .send(Connect {
                player_id: self.player_id,
                player_mailbox: addr.recipient(),
                game_code,
                username: self.username.clone(),
            })
            .into_actor(self)
            .then(move |res, connection, ctx| {
                match res {
                    Ok(Ok(game_code)) => connection.game_code = game_code,
                    Ok(Err(reason)) => {
                        // Do not send message to room if connection not successful
                        connection.game_code = DEFAULT_GAME_CODE;

                        ctx.close(Some(reason));
                        ctx.stop()
                    }
                    _ => ctx.stop(),
                }
                fut::ready(())
            })
            .wait(ctx);
    }

    fn stopping(&mut self, _: &mut Self::Context) -> Running {
        // Send message only if connection was successful
        if self.game_code != DEFAULT_GAME_CODE {
            self.server_addr.do_send(Disconnect {
                player_id: self.player_id,
                game_code: self.game_code,
                username: self.username.clone(),
            });
        }

        Running::Stop
    }
}

impl StreamHandler<Result<ws::Message, ws::ProtocolError>> for WebSocketConnection {
    fn handle(&mut self, msg: Result<ws::Message, ws::ProtocolError>, ctx: &mut Self::Context) {
        match msg {
            Ok(ws::Message::Ping(msg)) => {
                self.heartbeat = Instant::now();
                ctx.pong(&msg);
            }
            Ok(ws::Message::Pong(_)) => {
                self.heartbeat = Instant::now();
            }
            Ok(ws::Message::Binary(bin)) => ctx.binary(bin),
            Ok(ws::Message::Close(reason)) => {
                ctx.close(reason);
                ctx.stop();
            }
            Ok(ws::Message::Continuation(_)) => ctx.stop(),
            Ok(ws::Message::Nop) => (),
            Ok(Text(player_message_str)) => {
                self.server_addr.do_send(PlayerToServerMessageWrapper {
                    player_id: self.player_id,
                    game_code: self.game_code,
                    player_message: serde_json::from_str(&player_message_str)
                        .expect("Could not deserialize message"), // TODO: Improve error handling
                })
            }
            Err(e) => std::panic::panic_any(format!("Websocket error: {}", e)),
        }
    }
}

impl Handler<ServerToPlayerMessage> for WebSocketConnection {
    type Result = ();

    fn handle(&mut self, server_message: ServerToPlayerMessage, ctx: &mut Self::Context) {
        let json = serde_json::to_string(&server_message).expect("Could not serialize message");
        ctx.text(json);
    }
}
