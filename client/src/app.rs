use crate::models::messages::ServerToPlayerMessage;
use crate::pages::game::GamePage;
use crate::pages::home::HomePage;
use common::models::server_to_player_messages::ServerDebugMessage;
use leptos::*;
use leptos_meta::*;
use leptos_router::*;

#[component]
pub fn App() -> impl IntoView {
    provide_meta_context();

    let (message, set_message) = create_signal::<Option<ServerToPlayerMessage>>(None);
    let (dbg_message, set_dbg_message) = create_signal::<Option<ServerDebugMessage>>(None);
    provide_context(dbg_message);
    provide_context(set_dbg_message);
    provide_context(message);
    provide_context(set_message);

    view! {
        <Stylesheet id="leptos" href="/pkg/tailwind.css"/>
        <Router>
            <Routes>
                <Route path="" view=move || view! { <HomePage/> }/>
                <Route path="/game" view=move || view! { <GamePage/> }/>
            </Routes>
        </Router>
    }
}
