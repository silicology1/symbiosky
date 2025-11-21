use dioxus::prelude::*;

#[component]
pub fn CivicIssuesScore() -> Element {
    #[derive(Clone)]
    struct Criterion {
        label: &'static str,
        description: &'static str,
        weight: f32,
    }

    let criteria = vec![
        Criterion {
            label: "Public Importance",
            description: "How relevant is the issue to community welfare and governance?",
            weight: 3.0,
        },
        Criterion {
            label: "Evidence Strength",
            description:
                "Is the claim supported by verifiable documents, data, and ground reporting?",
            weight: 2.0,
        },
        Criterion {
            label: "Fairness & Non-Partisanship",
            description: "Does the content avoid political propaganda or one-sided narratives?",
            weight: 1.5,
        },
        Criterion {
            label: "Risk Taken",
            description: "Does the author take personal/professional risk to report this issue?",
            weight: 3.5,
        },
    ];

    let mut scores = use_signal(|| vec![5.0; 4]);
    let cloned = criteria.clone();

    let final_score = use_memo(move || {
        let sc = scores();
        let tw: f32 = cloned.iter().map(|c| c.weight).sum();
        let ws: f32 = sc
            .iter()
            .zip(cloned.iter())
            .map(|(s, c)| s * c.weight)
            .sum();
        (ws / tw).round() as u8
    });

    rsx! {
        div { class: "max-w-2xl mx-auto p-6 rounded-xl shadow-xl space-y-6
                    transition-colors duration-300
                    bg-white text-gray-900
                    dark:bg-gray-900 dark:text-gray-200",
            h2 { class: "text-2xl font-bold mb-4 text-center", "Civic Issue Evaluation" }

            for (i , c) in criteria.iter().enumerate() {
                div { class: "p-4 rounded-lg shadow-md space-y-2
                               bg-gray-100 dark:bg-gray-800 transition-colors",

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
                        span { "{scores()[i]:.1}/10" }
                    }

                    p { class: "text-gray-600 dark:text-gray-400 text-sm leading-relaxed",
                        "{c.description}"
                    }

                    input {
                        r#type: "range",
                        min: "0",
                        max: "10",
                        step: "0.1",
                        value: "{scores()[i]}",
                        class: "w-full h-2 rounded-lg appearance-none cursor-pointer
                                bg-gray-300 dark:bg-gray-700",
                        oninput: move |e| {
                            let v = e.value().parse::<f32>().unwrap_or(0.0);
                            scores.with_mut(|s| s[i] = v);
                        },
                    }
                }
            }

            h3 { class: "text-xl font-bold text-center", "Final Score: {final_score}/10" }
        }
    }
}
