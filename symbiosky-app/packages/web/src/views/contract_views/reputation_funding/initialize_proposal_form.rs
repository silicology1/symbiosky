use crate::views::contract_views::reputation_funding::initialize_proposal::InitializeProposal;
use dioxus::prelude::*;

#[component]
pub fn InitializeProposalForm() -> Element {
    let mut evidence = use_signal(|| "".to_string());
    let mut proposal_id = use_signal(|| 0u64);
    let mut submitted = use_signal(|| false);

    rsx! {
        div { class: "
                max-w-lg mx-auto mt-10 p-8 rounded-2xl
                shadow-xl border
                bg-white/70 backdrop-blur-sm
                dark:bg-gray-900/60 dark:border-gray-700
            ",

            h2 { class: "text-2xl font-bold mb-6 dark:text-white", "Initialize Proposal" }

            // Evidence Input
            div { class: "space-y-1 mb-4",
                label { class: "font-medium text-gray-700 dark:text-gray-300", "Evidence" }
                input {
                    r#type: "text",
                    value: evidence(), // ✔ Dioxus 0.7 reactive value
                    class: "
                        w-full p-3 rounded-xl border
                        bg-gray-50 dark:bg-gray-800
                        text-gray-900 dark:text-gray-100
                        border-gray-300 dark:border-gray-700
                        focus:ring-2 focus:ring-blue-500/50
                        outline-none transition
                    ",
                    oninput: move |ev| *evidence.write() = ev.value(), // ✔ must mutate via .write()
                }
            }

            // Proposal ID input
            div { class: "space-y-1 mb-6",
                label { class: "font-medium text-gray-700 dark:text-gray-300", "Proposal ID" }
                input {
                    r#type: "number",
                    value: proposal_id(),
                    class: "
                        w-full p-3 rounded-xl border
                        bg-gray-50 dark:bg-gray-800
                        text-gray-900 dark:text-gray-100
                        border-gray-300 dark:border-gray-700
                        focus:ring-2 focus:ring-blue-500/50
                        outline-none transition
                    ",
                    oninput: move |ev| {
                        if let Ok(n) = ev.value().parse::<u64>() {
                            *proposal_id.write() = n;
                        }
                    },
                }
            }

            // Submit button
            button {
                class: "
                    w-full py-3 rounded-xl
                    font-semibold
                    bg-blue-600 hover:bg-blue-700
                    text-white
                    dark:bg-blue-500 dark:hover:bg-blue-600
                    transition
                ",
                onclick: move |_| *submitted.write() = true,
                "Initialize"
            }

            // Conditional rendering (Dioxus 0.7-style)

            if submitted() {
                div { class: "mt-8",
                    InitializeProposal { evidence: evidence(), proposal_id: proposal_id() }
                }
            }
        }
    }
}
