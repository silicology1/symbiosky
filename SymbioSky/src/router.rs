use crate::components::login::login_form::LoginForm;
use crate::pages::home::Home;
use crate::pages::homepage::Homepage;
use leptos::prelude::*;
use leptos_router::components::*;
use leptos_router::path;
#[component]
pub fn RouterApp() -> impl IntoView {
    view! {
        <Router>
            <Routes fallback=|| "Not Found.">
                <Route path=path!("/") view=Home />
                <Route path=path!("/homepage") view=Homepage />
                <Route path=path!("/login") view=LoginForm />
            </Routes>
        </Router>
    }
}
