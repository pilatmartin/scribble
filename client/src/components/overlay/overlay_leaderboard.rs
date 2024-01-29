use common::models::player::PlayerLeaderboardModel;
use leptos::*;

#[component]
pub fn OverlayLeaderboard(players: Vec<PlayerLeaderboardModel>) -> impl IntoView {
    view! {
        <For
            each=move || players.clone()
            key=|player| player.clone().id
            children=move |player| {
                view! {
                    <div class="flex gap-2 mb-4 justify-center">
                        <div class="text-lg"># {player.position}</div>
                        <div>{player.name}</div>
                        <div class="font-semibold">{player.score} points</div>
                    </div>
                }
            }
        />
    }
}
