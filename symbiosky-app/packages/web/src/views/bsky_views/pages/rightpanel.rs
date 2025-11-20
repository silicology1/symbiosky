use dioxus::prelude::*;

#[component]
pub fn RightPanel() -> Element {
    rsx! {
        aside { class: "h-full p-4 space-y-4 bg-gray-50 dark:bg-gray-900 text-gray-800 dark:text-gray-100 transition-colors duration-300",

            div { class: "sticky top-4 space-y-6",

                // Trends
                div {
                    h3 { class: "text-sm font-semibold text-gray-500 dark:text-gray-400 uppercase tracking-wide",
                        "Trends"
                    }

                    ul { class: "mt-3 space-y-2 text-sm",
                        li { class: "px-3 py-2 rounded-lg hover:bg-gray-200 dark:hover:bg-gray-700 cursor-pointer",
                            "#rustlang"
                        }
                        li { class: "px-3 py-2 rounded-lg hover:bg-gray-200 dark:hover:bg-gray-700 cursor-pointer",
                            "#leptos"
                        }
                        li { class: "px-3 py-2 rounded-lg hover:bg-gray-200 dark:hover:bg-gray-700 cursor-pointer",
                            "#webdev"
                        }
                    }
                }

                // Who to follow
                div {
                    h3 { class: "text-sm font-semibold text-gray-500 dark:text-gray-400 uppercase tracking-wide",
                        "Who to follow"
                    }

                    div { class: "mt-3 space-y-2",
                        div { class: "flex items-center justify-between px-3 py-2 rounded-lg hover:bg-gray-200 dark:hover:bg-gray-700 transition-colors duration-200",

                            // Profile
                            div { class: "flex items-center gap-3",
                                div { class: "w-8 h-8 rounded-full bg-gradient-to-br from-purple-400 to-indigo-500 text-white
                                            flex items-center justify-center font-bold text-xs shadow-sm",
                                    "L"
                                }

                                div { class: "text-sm",
                                    div { class: "font-semibold text-gray-800 dark:text-gray-100",
                                        "Leptos"
                                    }
                                    div { class: "text-xs text-gray-500 dark:text-gray-400",
                                        "@leptos"
                                    }
                                }
                            }

                            // Button
                            button { class: "text-sm px-3 py-1 rounded-lg border border-gray-300 dark:border-gray-700
                                        bg-gray-100 dark:bg-gray-800 hover:bg-gray-200 dark:hover:bg-gray-700",
                                "Follow"
                            }
                        }
                    }
                }
            }
        }
    }
}
