use dioxus::prelude::*;

#[component]
pub fn LeftPanel() -> Element {
    rsx! {
        aside { class: "h-full p-4 space-y-4 bg-gray-50 dark:bg-gray-900 text-gray-800 dark:text-gray-100 transition-colors duration-300",

            // Header
            div { class: "flex items-center justify-between border-b border-gray-200 dark:border-gray-700 pb-2",
                h1 { class: "text-xl font-bold text-indigo-600 dark:text-indigo-400",
                    "Sociate"
                }
                span { class: "text-sm text-gray-500 dark:text-gray-400" }
            }

            // Navigation
            nav { class: "space-y-2 mt-4",
                a {
                    href: "#",
                    class: "block px-3 py-2 rounded-lg hover:bg-gray-200 dark:hover:bg-gray-700 transition-colors duration-200",
                    "Home"
                }
                a {
                    href: "#",
                    class: "block px-3 py-2 rounded-lg hover:bg-gray-200 dark:hover:bg-gray-700 transition-colors duration-200",
                    "Explore"
                }
                a {
                    href: "#",
                    class: "block px-3 py-2 rounded-lg hover:bg-gray-200 dark:hover:bg-gray-700 transition-colors duration-200",
                    "Messages"
                }
            }

            // Profile
            div { class: "mt-6 border-t border-gray-200 dark:border-gray-700 pt-4",
                h3 { class: "text-sm text-gray-500 dark:text-gray-400", "Short profile" }

                div { class: "mt-3 flex items-center gap-3",
                    div { class: "w-10 h-10 rounded-full bg-gradient-to-br from-purple-400 to-indigo-500
                                flex items-center justify-center text-white font-semibold shadow-md",
                        "PH"
                    }

                    div {
                        div { class: "font-semibold text-gray-800 dark:text-gray-100",
                            "Paul Heggen"
                        }
                        div { class: "text-xs text-gray-500 dark:text-gray-400", "@paul" }
                    }
                }
            }
        }
    }
}
