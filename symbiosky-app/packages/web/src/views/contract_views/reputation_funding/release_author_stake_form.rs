use crate::views::contract_views::reputation_funding::release_author_stake::ReleaseAuthorStake;
use dioxus::prelude::*;

#[component]
pub fn ReleaseAuthorStakeForm() -> Element {
    let mut proposal_id = use_signal(|| 0u64);
    let mut submitted = use_signal(|| false);

    rsx! {
        div { class: "
                max-w-xl mx-auto mt-10 p-8 rounded-2xl shadow-xl border
                bg-white/70 backdrop-blur-sm
                dark:bg-gray-900/60 dark:border-gray-700
            ",

            h2 { class: "text-2xl font-bold mb-6 dark:text-white", "Release Author Stake" }

            // -------- Proposal ID --------
            div { class: "space-y-1 mb-6",
                label { class: "font-medium dark:text-gray-300 text-gray-700", "Proposal ID" }
                input {
                    r#type: "number",
                    value: proposal_id(),
                    class: "
                        w-full p-3 rounded-xl border
                        bg-gray-50 dark:bg-gray-800
                        text-gray-900 dark:text-gray-100
                        border-gray-300 dark:border-gray-700
                        focus:ring-2 focus:ring-purple-500/50
                        outline-none transition
                    ",
                    oninput: move |ev| {
                        if let Ok(num) = ev.value().parse::<u64>() {
                            *proposal_id.write() = num;
                        }
                    },
                }
            }

            // Submit
            button {
                class: "
                    w-full py-3 rounded-xl font-semibold
                    bg-purple-600 hover:bg-purple-700
                    text-white
                    dark:bg-purple-500 dark:hover:bg-purple-600
                    transition
                ",
                onclick: move |_| {
                    *submitted.write() = true;
                },
                "Release Stake"
            }

            // ------ Render result ------
            if submitted() {
                div { class: "mt-8",
                    ReleaseAuthorStake { proposal_id: proposal_id() }
                }
            }
        }
    }
}
