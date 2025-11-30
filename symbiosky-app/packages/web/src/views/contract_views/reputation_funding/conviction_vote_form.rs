use crate::common::constants::MINT_DECIMALS;
use crate::views::contract_views::reputation_funding::conviction_vote::ConvictionVote;
use crate::views::contract_views::reputation_funding::score_form::{
    civic_issues_score::CivicIssuesScore, education_score::LongFormEducationScore,
    journalism_score::JournalismScoreForm, open_source_score::OpenSourceDevlogScore,
    research_academia_score::ResearchAcademiaScore,
};
use dioxus::prelude::*;
use solana_sdk::pubkey::Pubkey;
use std::str::FromStr;

#[component]
pub fn ConvictionVoteForm() -> Element {
    let mut author = use_signal(|| "".to_string());
    let mut proposal_id = use_signal(|| 0u64);
    let mut score = use_signal(|| 0u8);
    let mut conviction = use_signal(|| 1u8);
    let mut stake_amount = use_signal(|| 0u64);
    let mut stake_amount_scaled_value = use_signal(|| 0u64);
    let mut selected = use_signal(|| "Journalism".to_string());

    let mut parsed_pubkey = use_signal(|| None as Option<Pubkey>);
    let mut author_error = use_signal(|| "".to_string());
    let mut submitted = use_signal(|| false);

    rsx! {
        div { class: "
                max-w-xl mx-auto mt-10 p-8 rounded-2xl shadow-xl border
                bg-white/70 backdrop-blur-sm
                dark:bg-gray-900/60 dark:border-gray-700
            ",

            h2 { class: "text-2xl font-bold mb-6 dark:text-white", "Conviction Voting" }
            div { class: "max-w-2xl mx-auto mt-8 mb-8 space-y-6",

                // ----- Category Selector -----
                div { class: "flex flex-col space-y-2",
                    label { class: "font-semibold", "Choose Evaluation Category" }

                    select {
                        class: "p-2 rounded-lg bg-gray-200 dark:bg-gray-800 text-gray-900 dark:text-gray-200",
                        value: "{selected()}",
                        oninput: move |evt| {
                            selected.set(evt.value().to_string());
                        },

                        option { value: "Journalism", "Journalism" }
                        option { value: "Research", "Research & Academia" }
                        option { value: "Civic", "Civic Issues" }
                        option { value: "Education", "Education" }
                        option { value: "Devlog", "Open-source Devlogs" }
                    }
                }

                // ----- Conditional Rendering -----
                match selected().as_str() {
                    "Journalism" => rsx! {
                        JournalismScoreForm {}
                    },
                    "Research" => rsx! {
                        ResearchAcademiaScore {}
                    },
                    "Civic" => rsx! {
                        CivicIssuesScore {}
                    },
                    "Education" => rsx! {
                        LongFormEducationScore {}
                    },
                    "Devlog" => rsx! {
                        OpenSourceDevlogScore {}
                    },
                    _ => rsx! {
                        div { "Invalid selection" }
                    },
                }
            }

            // ------- Author Pubkey -------
            div { class: "space-y-1 mb-4",

                label { class: "font-medium text-gray-700 dark:text-gray-300", "Author Pubkey" }

                input {
                    r#type: "text",
                    value: author(),
                    class: "
                        w-full p-3 rounded-xl border
                        bg-gray-50 dark:bg-gray-800
                        text-gray-900 dark:text-gray-100
                        border-gray-300 dark:border-gray-700
                        focus:ring-2 focus:ring-blue-500/50
                        outline-none transition
                    ",
                    oninput: move |ev| {
                        *author.write() = ev.value();
                        *author_error.write() = "".into();
                        *parsed_pubkey.write() = None;
                    },
                }

                // Error box
                if !author_error().is_empty() {
                    div { class: "
                            mt-2 p-3 rounded-xl border border-red-600
                            bg-red-600/10 text-red-700
                            dark:text-red-400 dark:border-red-500
                            dark:bg-red-900/30
                        ",
                        "{author_error()}"
                    }
                }
            }

            // ------- Proposal ID -------
            div { class: "space-y-1 mb-4",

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
                        if let Ok(v) = ev.value().parse::<u64>() {
                            *proposal_id.write() = v;
                        }
                    },
                }
            }

            // ------- Score -------
            div { class: "space-y-1 mb-4",

                label { class: "font-medium text-gray-700 dark:text-gray-300", "Score (0–10)" }

                input {
                    r#type: "number",
                    min: "0",
                    max: "10",
                    value: score(),
                    class: "
                        w-full p-3 rounded-xl border
                        bg-gray-50 dark:bg-gray-800
                        text-gray-900 dark:text-gray-100
                        border-gray-300 dark:border-gray-700
                        focus:ring-2 focus:ring-blue-500/50
                        outline-none transition
                    ",
                    oninput: move |ev| {
                        if let Ok(v) = ev.value().parse::<u8>() {
                            if v <= 5 {
                                *score.write() = v;
                            }
                        }
                    },
                }
            }

            // ------- Conviction multiplier -------
            div { class: "space-y-1 mb-4",

                label { class: "font-medium text-gray-700 dark:text-gray-300", "Conviction Level (1–6)" }

                select {
                    value: conviction(),
                    class: "
                        w-full p-3 rounded-xl border
                        bg-gray-50 dark:bg-gray-800
                        text-gray-900 dark:text-gray-100
                        border-gray-300 dark:border-gray-700
                        focus:ring-2 focus:ring-blue-500/50
                        outline-none transition
                    ",
                    oninput: move |ev| {
                        if let Ok(v) = ev.value().parse::<u8>() {
                            *conviction.write() = v;
                        }
                    },

                    for level in 1..=6 {
                        option { value: "{level}", "{level}x" }
                    }
                }
            }

            // ------- Stake amount -------
            div { class: "space-y-1 mb-6",

                label { class: "font-medium text-gray-700 dark:text-gray-300", "Stake Amount" }

                input {
                    r#type: "number",
                    value: stake_amount(),
                    class: "
                        w-full p-3 rounded-xl border
                        bg-gray-50 dark:bg-gray-800
                        text-gray-900 dark:text-gray-100
                        border-gray-300 dark:border-gray-700
                        focus:ring-2 focus:ring-blue-500/50
                        outline-none transition
                    ",
                    oninput: move |ev| {
                        if let Ok(v) = ev.value().parse::<u64>() {
                            *stake_amount.write() = v;
                        }
                    },
                }
            }

            // ------- Submit button -------
            button {
                class: "
                    w-full py-3 rounded-xl font-semibold
                    bg-green-600 hover:bg-green-700
                    text-white dark:bg-green-500 dark:hover:bg-green-600
                    transition
                ",
                onclick: move |_| {
                    match Pubkey::from_str(&author()) {
                        Ok(pk) => {

                            // convert stake to base units
                            let decimals = 10u64.pow(MINT_DECIMALS as u32);
                            let converted_stake = stake_amount() * decimals;

                            // overwrite the signal so ConvictionVote receives proper scaled value
                            *stake_amount_scaled_value.write() = converted_stake;

                            *parsed_pubkey.write() = Some(pk);
                            *submitted.write() = true;

                        }
                        Err(_) => {
                            *author_error.write() = "❌ Invalid Pubkey format".into();
                            *submitted.write() = false;
                            *parsed_pubkey.write() = None;
                        }
                    }
                },
                "Submit Vote"
            }

            // ------- Render ConvictionVote component -------
            if submitted() {
                if let Some(pubkey) = parsed_pubkey() {
                    div { class: "mt-8",
                        ConvictionVote {
                            author: pubkey,
                            proposal_id: proposal_id(),
                            score: score(),
                            conviction: conviction(),
                            stake_amount: stake_amount_scaled_value(),
                        }
                    }
                }
            }
        }
    }
}
