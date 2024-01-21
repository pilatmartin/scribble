use crate::websocket::web_socket_connection::WebSocketConnection;
use crate::{constants::DEFAULT_GAME_CODE, websocket::server::Server};
use actix::Addr;
use actix_web::error::{ErrorConflict, ErrorNotFound};
use actix_web::web::{Path, Query};
use actix_web::{get, web::Data, web::Payload, Error, HttpRequest, HttpResponse};
use actix_web_actors::ws;
use serde::Deserialize;

#[derive(Debug, Deserialize, Clone)]
struct CreateQueryParams {
    username: String,
}

#[get("/game/create")]
pub async fn create_game(
    req: HttpRequest,
    stream: Payload,
    srv: Data<Addr<Server>>,
    query_params: Query<CreateQueryParams>
) -> Result<HttpResponse, Error> {    
    let web_socket_connection = WebSocketConnection::new(DEFAULT_GAME_CODE, srv.get_ref().clone(), query_params.username.clone());

    let resp = ws::start(web_socket_connection, &req, stream)?;
    Ok(resp)
}

#[derive(Debug, Deserialize, Clone)]
struct JoinQueryParams {
    username: String,
    game_code: u16
}

#[get("/game/join")]
pub async fn join_game(
    req: HttpRequest,
    stream: Payload,
    srv: Data<Addr<Server>>,
    query_params: Query<JoinQueryParams>
) -> Result<HttpResponse, Error> {
    let web_socket_connection = WebSocketConnection::new(query_params.game_code, srv.get_ref().clone(), query_params.username.clone());

    let resp = ws::start(web_socket_connection, &req, stream)?;
    Ok(resp)
}
