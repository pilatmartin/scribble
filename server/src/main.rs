use actix::Actor;
use actix_web::{App, HttpServer};
use websocket::handlers::{create_game as create_room_route, join_game as join_room_route};
use websocket::server::Server;

mod constants;
mod websocket;

#[actix_web::main]
async fn main() -> std::io::Result<()> {
    let server_addr = "127.0.0.1:8000";

    let server = Server::default().start();

    println!("Listening on: {}", server_addr);

    HttpServer::new(move || {
        App::new()
            .service(create_room_route)
            .service(join_room_route)
            .data(server.clone())
    })
    .bind(server_addr)?
    .run()
    .await
}
