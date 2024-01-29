use crate::models::notification::Notification;
use crate::pages::game::GamePage;
use crate::pages::home::HomePage;
use common::models::messages::bidirectional::CanvasUpdateMessage;
use common::models::messages::server_to_player::{
    EgressChatMessage, GameCreatedMessage, GameEndedMessage, GameJoinedMessage,
    LeaderboardUpdateMessage, PickWordMessage, PlayerJoinedMessage, PlayerLeftMessage,
    TurnStartMessage,
};
use leptos::*;
use leptos_meta::*;
use leptos_router::*;

#[component]
pub fn App() -> impl IntoView {
    provide_meta_context();

    provide_context(create_signal::<bool>(false));
    provide_context(create_signal::<Option<GameCreatedMessage>>(None));
    provide_context(create_signal::<Option<GameJoinedMessage>>(None));
    provide_context(create_signal::<Option<GameEndedMessage>>(None));
    provide_context(create_signal::<Option<PickWordMessage>>(None));
    provide_context(create_signal::<Option<TurnStartMessage>>(None));
    provide_context(create_signal::<Option<PlayerLeftMessage>>(None));
    provide_context(create_signal::<Option<PlayerJoinedMessage>>(None));
    provide_context(create_signal::<Option<LeaderboardUpdateMessage>>(None));
    provide_context(create_signal::<Option<CanvasUpdateMessage>>(None));
    provide_context(create_signal::<Option<EgressChatMessage>>(None));
    provide_context(create_signal::<Option<Notification>>(None));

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
