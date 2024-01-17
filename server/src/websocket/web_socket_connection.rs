use crate::constants::{CLIENT_TIMEOUT, HEARTBEAT_INTERVAL};
use crate::websocket::messages::{ClientActorMessage, Connect, Disconnect, WsMessage};
use crate::websocket::server::Server;
use actix::dev::ContextFutureSpawner;
use actix::{fut, ActorContext, ActorFuture, WrapFuture};
use actix::{Actor, Addr, Running, StreamHandler};
use actix::{AsyncContext, Handler};
use actix_web_actors::ws;
use actix_web_actors::ws::Message::Text;
use std::time::Instant;
use uuid::Uuid;

pub struct WebSocketConnection {
    player_id: Uuid,
    game_code: u16,
    server_addr: Addr<Server>,
    heartbeat: Instant,
}

impl WebSocketConnection {
    pub fn new(game_code: u16, server_addr: Addr<Server>) -> WebSocketConnection {
        WebSocketConnection {
            player_id: Uuid::new_v4(),
            game_code,
            server_addr,
            heartbeat: Instant::now(),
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

        let addr = ctx.address();
        self.server_addr
            .send(Connect {
                player_id: self.player_id,
                player_mailbox: addr.recipient(),
                game_code: self.game_code,
            })
            .into_actor(self)
            .then(|res, _, ctx| {
                match res {
                    Ok(_res) => (),
                    _ => ctx.stop(),
                }
                fut::ready(())
            })
            .wait(ctx);
    }

    fn stopping(&mut self, _: &mut Self::Context) -> Running {
        self.server_addr.do_send(Disconnect {
            player_id: self.player_id,
            game_code: self.game_code,
        });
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
            Ok(Text(s)) => self.server_addr.do_send(ClientActorMessage {
                player_id: self.player_id,
                game_code: self.game_code,
                msg: s,
            }),
            Err(e) => std::panic::panic_any(format!("Websocket error: {}", e)),
        }
    }
}

impl Handler<WsMessage> for WebSocketConnection {
    type Result = ();

    fn handle(&mut self, msg: WsMessage, ctx: &mut Self::Context) {
        ctx.text(msg.0);
    }
}
