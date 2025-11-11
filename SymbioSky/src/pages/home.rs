use crate::components::navigation::nav::Nav;

use leptos::prelude::*;

/// Default Home Page
#[component]
pub fn Home() -> impl IntoView {
    view! {
        <ErrorBoundary fallback=|errors| {
            view! {
                <h1>"Uh oh! Something went wrong!"</h1>

                <p>"Errors: "</p>
                // Render a list of errors as strings - good for development purposes
                <ul>
                    {move || {
                        errors
                            .get()
                            .into_iter()
                            .map(|(_, e)| view! { <li>{e.to_string()}</li> })
                            .collect_view()
                    }}

                </ul>
            }
        }>
            <Nav />
            <main class="min-h-screen bg-white dark:bg-gray-900 dark:text-white text-gray-900 p-4">
                <section class="text-center py-10">
                    <h1 class="text-4xl font-bold text-purple-600 dark:text-purple-400">
                        "SymbioSky"
                    </h1>
                    <p class="mt-4 text-lg text-gray-700 dark:text-gray-300">
                        "Monetizing News/Entertainment on Bluesky"
                    </p>
                </section>

                <section class="py-5">

                    <div class="grid grid-cols-1 md:grid-cols-2 lg:grid-cols-3 gap-6 px-4">
                        <div class="bg-purple-300 dark:bg-purple-700 p-6 rounded-2xl shadow-lg dark:hover:shadow-purple-500 hover:shadow-purple-300 transition-shadow">
                            <h2 class="text-2xl font-semibold">"Prediction Market"</h2>
                            <p class="mt-2 text-gray-800 dark:text-gray-200">
                                "" <br /><br /> "" <br /><br /> ""
                            </p>
                        </div>

                        <div class="bg-blue-300 dark:bg-blue-700 p-6 rounded-2xl shadow-lg dark:hover:shadow-blue-500 hover:shadow-blue-300 transition-shadow">
                            <h2 class="text-2xl font-semibold">"Conviction Voting"</h2>
                            <p class="mt-2 text-gray-800 dark:text-gray-200">
                                "" <br /><br /> "" <br /><br />""
                            </p>
                        </div>

                        <div class="bg-green-300 dark:bg-green-700 p-6 rounded-2xl shadow-lg dark:hover:shadow-green-500 hover:shadow-green-300 transition-shadow">
                            <h2 class="text-2xl font-semibold">"Reputation Based Voting"</h2>
                            <p class="mt-2 text-gray-800 dark:text-gray-200">
                                "" <br /> <br /> "" <br /> <br /> ""
                            </p>

                        </div>
                    </div>
                </section>

                <section class="py-5">
                    <div class="grid grid-cols-1 md:grid-cols-2 lg:grid-cols-3 gap-6 px-4">

                        // <!-- News -->
                        <div class="bg-purple-200 dark:bg-purple-800 p-6 rounded-2xl shadow-lg hover:shadow-purple-300 dark:hover:shadow-purple-500 transition-shadow">
                            <h2 class="text-2xl font-semibold text-purple-950 dark:text-rose-100">
                                News
                            </h2>
                            <p class="mt-2 text-gray-800 dark:text-gray-200">
                                "" <br /><br /> "" <br /><br /> ""
                            </p>
                        </div>

                        // <!-- Entertainment -->
                        <div class="bg-sky-200 dark:bg-sky-800 p-6 rounded-2xl shadow-lg hover:shadow-sky-300 dark:hover:shadow-sky-500 transition-shadow">
                            <h2 class="text-2xl font-semibold text-sky-950 dark:text-sky-100">
                                Entertainment
                            </h2>
                            <p class="mt-2 text-gray-800 dark:text-gray-200">
                                "" <br /><br /> "" <br /><br /> ""
                            </p>
                        </div>

                        // <!-- Academic Publishing -->
                        <div class="bg-emerald-200 dark:bg-emerald-800 p-6 rounded-2xl shadow-lg hover:shadow-emerald-300 dark:hover:shadow-emerald-500 transition-shadow">
                            <h2 class="text-2xl font-semibold text-emerald-950 dark:text-emerald-100">
                                Academic Publishing
                            </h2>
                            <p class="mt-2 text-gray-800 dark:text-gray-200">
                                "" <br /><br /> "" <br /><br /> ""
                            </p>
                        </div>

                    </div>
                </section>

            </main>
        </ErrorBoundary>
    }
}
