use dioxus::prelude::*;

#[component]
pub fn JournalismScoreForm() -> Element {
    #[derive(Clone)]
    struct Criterion {
        label: &'static str,
        description: &'static str,
        weight: f32,
    }

    // Criteria + Weights
    let criteria: Vec<Criterion> = vec![
        Criterion { label: "Accuracy", description: "How factually correct the article is — names, dates, claims, and data.", weight: 3.0 },
        Criterion { label: "Sources & Citations", description: "Quality, diversity, and credibility of sources — expert, primary, transparent?", weight: 1.0 },
        Criterion { label: "Transparency", description: "Does the article explain how information was gathered, limitations, and conflicts of interest?", weight: 1.0 },
        Criterion { label: "Headline Integrity", description: "Is the headline honest and non-sensational? Does it match the content?", weight: 1.0 },
        Criterion { label: "Depth & Context", description: "Does the article provide background, history, data, and multiple viewpoints?", weight: 1.0 },
        Criterion { label: "Bias & Fairness", description: "Does it avoid ideological bias and represent opposing views fairly?", weight: 1.0 },
        Criterion { label: "Clarity & Structure", description: "Is the writing clean, organized, readable, and free of ambiguity?", weight: 1.0 },
        Criterion { label: "Open Access", description: "Is the information openly accessible without paywalls, restrictive services, or dark patterns?", weight: 4.0 },
    ];

    let mut scores = use_signal(|| vec![5.0; 8]);

    // Clone criteria for memo
    let criteria_for_memo = criteria.clone();

    let average = use_memo(move || {
        let s = scores();
        let total_weight: f32 = criteria_for_memo.iter().map(|c| c.weight).sum();

        let weighted_sum: f32 = s
            .iter()
            .zip(criteria_for_memo.iter())
            .map(|(score, c)| score * c.weight)
            .sum();

        if total_weight == 0.0 {
            0u8
        } else {
            (weighted_sum / total_weight).round() as u8
        }
    });

    rsx! {
        div { class: "max-w-2xl mx-auto p-6 rounded-xl shadow-xl space-y-6
                    transition-colors duration-300
                    bg-white text-gray-900
                    dark:bg-gray-900 dark:text-gray-200",


            h2 { class: "text-2xl font-bold mb-4 text-center", "Journalism Quality Evaluation" }

            // Criteria list
            for (i , c) in criteria.iter().enumerate() {
                div { class: "p-4 rounded-lg shadow-md space-y-2
                               bg-gray-100 dark:bg-gray-800 transition-colors",

                    // Header Row
                    div { class: "flex justify-between items-center",
                        div {
                            span { class: "font-semibold text-lg", "{c.label}" }
                            if c.weight > 1.0 {
                                span { class: "ml-2 text-xs px-2 py-1 rounded
                                            bg-purple-600 text-white",
                                    "Weighted ×{c.weight}"
                                }
                            }
                        }

                        span { class: "text-sm text-gray-600 dark:text-gray-400", "{scores()[i]:.1}/10" }
                    }

                    // Explanation
                    p { class: "text-gray-600 dark:text-gray-400 text-sm leading-relaxed",
                        "{c.description}"
                    }

                    // Slider
                    input {
                        class: "w-full h-2 rounded-lg appearance-none cursor-pointer
                                bg-gray-300 dark:bg-gray-700",
                        r#type: "range",
                        min: "0",
                        max: "10",
                        step: "0.1",
                        value: "{scores()[i]}",
                        oninput: move |evt| {
                            let val = evt.value().parse::<f32>().unwrap_or(0.0);
                            scores.with_mut(|s| s[i] = val);
                        },
                    }
                }
            }

            // Final Score
            div { class: "text-center mt-6",
                h3 { class: "text-xl font-bold", "Final Score: {average}/10" }
            }
        }
    }
}
