use crate::pages::game::GamePage;
use crate::pages::home::HomePage;
use leptos::*;
use leptos_meta::*;
use leptos_router::*;

#[component]
pub fn App() -> impl IntoView {
    provide_meta_context();

    view! {

        <Stylesheet id="leptos" href="/pkg/tailwind.css"/>
        <Router>
            <Routes>
                <Route path="" view=  move || view! { <HomePage/> }/>
                <Route path="/game" view=  move || view! { <GamePage/> }/>
            </Routes>
        </Router>
    }
}
