use crate::pages::home::HomePage;
use crate::types::ErrorMessage;
use crate::{pages::game::GamePage, types::ConnectionError};
use common::models::player_to_server_messages::CanvasUpdateMessage;
use common::models::server_to_player_messages::{
    GameCreatedMessage, GameJoinedMessage, GameStartedMessage, LeaderboardUpdateMessage,
    PlayerJoinedMessage, PlayerLeftMessage,
};
use leptos::*;
use leptos_meta::*;
use leptos_router::*;

#[component]
pub fn App() -> impl IntoView {
    provide_meta_context();

    provide_context(create_signal::<Option<GameCreatedMessage>>(None));
    provide_context(create_signal::<Option<GameJoinedMessage>>(None));
    provide_context(create_signal::<Option<GameStartedMessage>>(None));
    provide_context(create_signal::<Option<PlayerLeftMessage>>(None));
    provide_context(create_signal::<Option<PlayerJoinedMessage>>(None));
    provide_context(create_signal::<Option<LeaderboardUpdateMessage>>(None));
    provide_context(create_signal::<Option<CanvasUpdateMessage>>(None));
    provide_context(create_signal::<Option<ConnectionError>>(None));
    provide_context(create_signal::<Option<ErrorMessage>>(None));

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
