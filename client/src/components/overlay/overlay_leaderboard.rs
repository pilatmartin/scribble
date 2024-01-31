use common::models::player::PlayerLeaderboardModel;
use leptos::*;

use crate::components::game::leaderboard::player_card::PlayerCard;

#[component]
pub fn OverlayLeaderboard(players: Vec<PlayerLeaderboardModel>) -> impl IntoView {
    view! {
        <div class="max-h-[236px] w-[350px] overflow-scroll bg-base-100 shadow-tile p-5 rounded-md">
            <For
                each=move || players.clone()
                key=|player| player.clone().id
                children=move |player| {
                    view! { <PlayerCard player=player.clone() my_id=None/> }
                }
            />

        </div>
    }
}
