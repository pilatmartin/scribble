use leptos::*;

use crate::components::home::{footer::Footer, header::Header, home_form::HomeForm};

#[component]
pub fn HomePage() -> impl IntoView {
    // THIS IS ONLY A PREVIEW, HOMEPAGE IS PART OF ANOTHER TASK
    view! {
        <div class="grid content-center bg-white home-page h-dvh">
            // <Header/>
            <HomeForm/>
        // <Footer/>
        </div>
    }
}
