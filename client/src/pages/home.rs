use leptos::*;

use crate::components::home::{footer::Footer, header::Header, home_form::HomeForm};

#[component]
pub fn HomePage() -> impl IntoView {
    // THIS IS ONLY A PREVIEW, HOMEPAGE IS PART OF ANOTHER TASK
    view! {
        <div class="flex flex-col content-between items-center h-full">
            <Header/>
            <HomeForm/>
            <Footer/>
        </div>
    }
}
