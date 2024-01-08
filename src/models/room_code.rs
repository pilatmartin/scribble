use cfg_if::cfg_if;
use serde::{Deserialize, Serialize};

cfg_if! {
if #[cfg(feature = "ssr")] {

use uuid::Uuid;

#[derive(sqlx::FromRow, Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct RoomCode {
    pub id: Uuid,
    pub room_code: i16,
    pub ip_address: String,
}

#[derive(Debug, Clone)]
pub struct RoomCodeCreate {
    pub ip_address: String,
}

impl RoomCodeCreate {
    #[must_use]
    #[inline]
    pub fn new(ip_address: &str) -> Self {
        Self {
            ip_address: ip_address.to_owned(),
        }
    }
}

#[derive(Debug, Clone)]
pub struct RoomCodeDelete {
    pub id: Uuid,
}

impl RoomCodeDelete {
    #[must_use]
    #[inline]
    pub const fn new(id: &Uuid) -> Self {
        Self { id: *id }
    }
}

pub struct RoomCodeGetByCode {
    pub room_code: i16,
}

impl RoomCodeGetByCode {
    #[must_use]
    #[inline]
    pub const fn new(room_code: i16) -> Self {
        Self { room_code }
    }
}

}
}
