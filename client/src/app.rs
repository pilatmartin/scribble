use std::{cell::RefCell, rc::Rc};

use leptos::*;
use leptos_meta::*;
use leptos_router::*;

use crate::WS;

#[component]
pub fn App() -> impl IntoView {
    provide_meta_context();

    view! {

        <Stylesheet id="leptos" href="/pkg/tailwind.css"/>
        <Router>
            <Routes>
                <Route path="" view=  move || view! { <Home/> }/>
            </Routes>
        </Router>
    }
}

#[component]
fn Home() -> impl IntoView {
    let send_message = move |_| {
        let ws = use_context::<Rc<RefCell<Option<WS>>>>();

        if let Some(ws) = ws {
            spawn_local(async move {
                match Rc::clone(&ws).borrow_mut().as_mut() {
                    Some(ws) => {
                        let x = ws.send_message("Message from APP after click :)");
                        x.await;
                    }
                    None => logging::warn!("Websocket was not initialized"),
                }
            });
        }
    };

    view! {
        <div class="my-0 mx-auto max-w-3xl text-center">
            <h2 class="p-6 text-4xl">"Welcome to Leptos with Tailwind"</h2>
            <p class="px-10 pb-10 text-left">"Tailwind will scan your Rust files for Tailwind class names and compile them into a CSS file."</p>
            <button
                class="bg-amber-600 hover:bg-sky-700 px-5 py-3 text-white rounded-lg"
                on:click=send_message
            >
                "Send message"
            </button>
        </div>
    }
}
