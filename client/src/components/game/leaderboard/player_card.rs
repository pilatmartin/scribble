use common::models::player::PlayerLeaderboardModel;
use leptos::*;

#[component]
pub fn PlayerCard(player: PlayerLeaderboardModel, my_id: ReadSignal<String>) -> impl IntoView {
    let player_clone = player.clone();

    view! {
        <li
            class=("bg-accent", move || my_id.get() == player_clone.id)
            class="flex justify-between p-2 border-b"
        >
            <span class="text-lg"># {player.position}</span>
            <div>
                <p class="text-lg font-semibold">{player.name}</p>
                <p>{player.score} points</p>
            </div>
        </li>
    }
}
