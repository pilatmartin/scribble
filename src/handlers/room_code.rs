use cfg_if::cfg_if;

cfg_if! {
if #[cfg(feature = "ssr")] {
use actix_web::{get, HttpResponse, Responder, web};
use crate::models::RoomCodeCreate;
use crate::common::DbCreate;
use crate::repositories::RoomCodeRepository;
#[get("/code")]
pub async fn create(
    room_code_repo: web::Data<RoomCodeRepository>,
) -> impl Responder {
    let code = room_code_repo.create(&RoomCodeCreate::new("123.123.123.123")).await.unwrap();
    HttpResponse::Ok().json(code)
}
}
}