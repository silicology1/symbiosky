use dioxus::prelude::*;

#[component]
pub fn Footer() -> Element {
    rsx! {
        footer { class: "flex p-3 items-center justify-center w-full ",
            div {
                "Copyright © 2025 Symbiosky"

            }
        }
    }
}
