use leptos::prelude::*;
use leptos_router::{
    components::{Route, Router, Routes},
    StaticSegment,
};

fn main() {
    mount_to_body(App)
}

#[component]
fn App() -> impl IntoView {
    let error = RwSignal::new(String::new());
    provide_context(error);

    view! {
        <Router>
            <Nav />
            <main>
                <Routes fallback=|| view! { <NotFound /> }>
                    <Route path=StaticSegment("") view=web::Home />
                    <Route path=StaticSegment("todo") view=web::Todo />
                </Routes>
            </main>
        </Router>
    }
}

#[component]
fn NotFound() -> impl IntoView {
    view! {
        <div class="text-center mt-16">
            <h1 class="text-4xl font-bold">404 Not Found</h1>
        </div>
    }
}

#[component]
fn Nav() -> impl IntoView {
    let error = expect_context::<RwSignal<String>>();

    view! {
        <header class="bg-white text-black px-4">
            <div class="h-16 flex flex-1 items-center justify-end px-16">
                <ul class="flex items-center gap-6">
                    <li>
                        <a href="/">Home</a>
                    </li>
                    <li>
                        <a href="/todo">Todo</a>
                    </li>
                </ul>
            </div>
            <div class="h-px bg-black mb-5"></div>
        </header>
        <div class:hidden=move || error.read().trim().is_empty()>
            <div class="fixed top-20 right-4 z-10">
                <div
                    class="bg-red-100 border border-red-400 text-red-700 px-4 py-3 rounded relative"
                    role="alert"
                >
                    <span class="block sm:inline">{error}</span>
                </div>
            </div>
        </div>
    }
}


