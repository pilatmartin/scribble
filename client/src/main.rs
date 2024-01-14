mod app;
mod components;
mod pages;
mod websocket;
use std::{cell::RefCell, rc::Rc};

use app::*;
use leptos::*;

use crate::websocket::ws::WS;

pub fn main() {
    _ = console_log::init_with_level(log::Level::Debug);
    console_error_panic_hook::set_once();

    let ws = Rc::new(RefCell::new(Some(WS::new())));

    provide_context(ws);

    logging::log!("csr mode - mounting to body");

    mount_to_body(|| {
        view! { <App /> }
    });
}
