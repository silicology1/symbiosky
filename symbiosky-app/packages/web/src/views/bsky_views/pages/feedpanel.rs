use dioxus::prelude::*;

#[component]
pub fn FeedPanel() -> Element {
    let posts = vec![
        (
            "Hello from Leptos!",
            "This is a sample post to show layout.",
        ),
        (
            "Design tip:",
            "Use spacing, card shadows and clear typography.",
        ),
        (
            "Bluesky-like layout",
            "Three vertical planes with sticky sidebars.",
        ),
    ];

    rsx! {
        main { class: "p-4 space-y-4 bg-gray-50 dark:bg-gray-900 text-gray-800 dark:text-gray-100 transition-colors duration-300",

            // Header
            div { class: "flex items-center justify-between border-b border-gray-200 dark:border-gray-700 pb-2",
                h2 { class: "text-xl font-semibold text-indigo-600 dark:text-indigo-400",
                    "For you"
                }

                div { class: "flex items-center gap-2",
                    button { class: "px-3 py-1 rounded-lg text-sm bg-gray-100 dark:bg-gray-800
                                hover:bg-gray-200 dark:hover:bg-gray-700 transition-colors duration-200",
                        "Following"
                    }
                    button { class: "px-3 py-1 rounded-lg text-sm bg-gray-100 dark:bg-gray-800
                                hover:bg-gray-200 dark:hover:bg-gray-700 transition-colors duration-200",
                        "Newest"
                    }
                }
            }

            // Feed
            section { class: "space-y-4 mt-4",
                {

                    posts
                        .into_iter()
                        .map(|(title, body)| {
                            rsx! {
                                article {

                                    class: "bg-white dark:bg-gray-800 rounded-2xl p-4 shadow-sm hover:shadow-md
                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                        dark:shadow-none transition-all duration-200 border border-gray-100 dark:border-gray-700",
                                    h3 { class: "font-semibold text-gray-900 dark:text-gray-100", "{title}" }
                                    p { class: "mt-2 text-sm text-gray-700 dark:text-gray-300", "{body}" }
                                    div { class: "mt-3 flex items-center gap-4 text-xs text-gray-500 dark:text-gray-400",
                                        span { "• 1h" }
                                        span { "♥ 12" }
                                        span { "↻ 2" }
                                    }
                                }
                            }
                        })
                }
            }
        }
    }
}
