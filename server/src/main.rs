mod websocket;
use actix::Actor;
use actix_web::{App, HttpServer};
use websocket::lobby::Lobby;
use websocket::start_connection::start_connection as start_connection_route;

#[actix_web::main]
async fn main() -> std::io::Result<()> {
    let server_addr = "127.0.0.1:8000";

    let chat_server = Lobby::default().start(); //create and spin up a lobby

    println!("Listening on: {}", server_addr);

    HttpServer::new(move || {
        App::new()
            .service(start_connection_route) //register our route. rename with "as" import or naming conflict
            .data(chat_server.clone()) //register the lobby
    })
    .bind(server_addr)?
    .run()
    .await
}
