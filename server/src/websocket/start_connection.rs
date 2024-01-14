use crate::websocket::lobby::Lobby;
use crate::websocket::ws::WsConnection;
use actix::Addr;
use actix_web::{get, web::Data,  web::Payload, Error, HttpRequest, HttpResponse};
use actix_web_actors::ws;

#[get("/room/create/")]
pub async fn create_lobby(
    req: HttpRequest,
    stream: Payload,
    srv: Data<Addr<Lobby>>,
) -> Result<HttpResponse, Error> {
    let ws = WsConnection::new(-1, srv.get_ref().clone());

    let resp = ws::start(ws, &req, stream)?;
    Ok(resp)
}
