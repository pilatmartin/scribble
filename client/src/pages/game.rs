use leptos::*;

use crate::components::game::{
    canvas::drawing_board::DrawingBoard, chat::Chat, game_header::GameHeader,
    leaderboard::game_leaderboard::Leaderboard,
};

#[component]
pub fn GamePage() -> impl IntoView {
    view! {
        <div class="flex flex-col min-w-fit w-2/3 gap-1 mx-auto mt-5">
            <h1 class="text-4xl mb-5 mx-auto">Scribble</h1>
            <GameHeader/>
            <div class="flex flex-col xl:flex-row gap-1 justify-center">
                <Leaderboard/>
                <DrawingBoard/>
                <Chat/>
            </div>
        </div>
    }
}
