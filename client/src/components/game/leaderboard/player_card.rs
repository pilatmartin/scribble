use crate::models::player::PlayerLeaderboardModel;
use leptos::*;

#[component]
pub fn PlayerCard(player: PlayerLeaderboardModel) -> impl IntoView {
    view! {
        <li class="flex justify-between p-2 border-b">
            <span class="text-lg"># {player.position}</span>
            <div>
                <p class="text-lg font-semibold">{player.name}</p>
                <p>{player.score} points</p>
            </div>
        </li>
    }
}
