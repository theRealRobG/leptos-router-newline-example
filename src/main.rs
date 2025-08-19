use leptos::prelude::*;
use leptos_router::{components::*, path};

fn main() {
    mount_to_body(App);
}

#[component]
pub fn App() -> impl IntoView {
    view! {
        <Router>
            <main>
                <Routes fallback=NotFound>
                    <Route path=path!("/") view=Home />
                </Routes>
            </main>
        </Router>
    }
}

#[component]
pub fn Home() -> impl IntoView {
    view! {
        <a href="?test=hello%0Aworld">"Click me!"</a>
    }
}

#[component]
pub fn NotFound() -> impl IntoView {
    view! {
        <p>"404 Not Found"</p>
    }
}
