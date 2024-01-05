mod app;
mod components;
mod pages;

use app::App;
use leptos::*;

// use std::{env, sync::Arc};
// use common::{DbPoolHandler, DbRepository, PoolHandler};
// use dotenv::dotenv;
// use repositories::RoomCodeRepository;
// use sqlx::postgres::PgPoolOptions;

mod common;
mod models;
mod repositories;

// #[tokio::main()]
// async fn main() {
fn main() {
    // Not working example because there is problem with running assync functions in wasm -> google :/
    // dotenv().ok();

    // let database_url = env::var("DATABASE_URL").expect("DATABASE_URL not found in .env");

    // let arc_pool = Arc::new(
    //     PgPoolOptions::new()
    //         .max_connections(10)
    //         .connect(&database_url)
    //         .await
    //         .expect("Could not create database pool"),
    // );

    // let mut room_code_repository = RoomCodeRepository::new(PoolHandler::new(arc_pool));

    mount_to_body(|| view! { <App /> })
}
