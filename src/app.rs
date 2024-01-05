use leptos::*;
use leptos_meta::{provide_meta_context, Stylesheet};
use leptos_router::{Route, Router, Routes};

use crate::pages::home::HomePage;

#[component]
pub fn App() -> impl IntoView {
    provide_meta_context();

    view! {
      <Stylesheet id="leptos" href="/pkg/tailwind.css"/>
      <Router>
        <Routes>
          <Route path="" view= move || view! { <HomePage/> }/>
        </Routes>
      </Router>
    }
}
