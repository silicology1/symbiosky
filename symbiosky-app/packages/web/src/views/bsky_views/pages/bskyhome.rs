use crate::views::bsky_views::pages::feedpanel::FeedPanel;
use crate::views::bsky_views::pages::leftpanel::LeftPanel;
use crate::views::bsky_views::pages::rightpanel::RightPanel;
use dioxus::prelude::*;

#[component]
pub fn BskyHome() -> Element {
    rsx! {
        main {


            div { class: "max-w-6xl mx-auto px-4 py-6",
                div { class: "grid grid-cols-1 md:grid-cols-12 gap-6",

                    // Left Panel
                    div { class: "md:col-span-3",
                        div { class: "sticky top-20", LeftPanel {} }
                    }

                    // Middle Feed
                    div { class: "md:col-span-6", FeedPanel {} }

                    // Right Panel
                    div { class: "md:col-span-3",
                        div { class: "sticky top-20", RightPanel {} }
                    }
                }
            }
        }
    }
}
