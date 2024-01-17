use crate::websocket::web_socket_connection::WebSocketConnection;
use crate::{constants::DEFAULT_GAME_CODE, websocket::server::Server};
use actix::Addr;
use actix_web::{get, web::Data, web::Payload, Error, HttpRequest, HttpResponse};
use actix_web_actors::ws;

#[get("/game/create/")]
pub async fn create_game(
    req: HttpRequest,
    stream: Payload,
    srv: Data<Addr<Server>>,
) -> Result<HttpResponse, Error> {
    let web_socket_connection = WebSocketConnection::new(DEFAULT_GAME_CODE, srv.get_ref().clone());

    let resp = ws::start(web_socket_connection, &req, stream)?;
    Ok(resp)
}
