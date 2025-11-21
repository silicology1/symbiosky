use dioxus::prelude::*;

#[component]
pub fn ResearchAcademiaScore() -> Element {
    #[derive(Clone)]
    struct Criterion {
        label: &'static str,
        description: &'static str,
        weight: f32,
    }

    let criteria = vec![
        Criterion {
            label: "Methodological Rigor",
            description: "Was the study conducted using sound scientific methodology and controls?",
            weight: 3.0,
        },
        Criterion {
            label: "Reproducibility",
            description:
                "Are methods and data described in a way that others could reproduce the work?",
            weight: 2.0,
        },
        Criterion {
            label: "Citation Quality",
            description: "Does the research cite credible, peer-reviewed, and relevant sources?",
            weight: 1.5,
        },
        Criterion {
            label: "Open Access",
            description: "Is the work freely accessible without paywalls or DRM?",
            weight: 4.0,
        },
    ];

    let mut scores = use_signal(|| vec![5.0; 4]);
    let criteria_clone = criteria.clone();

    let final_score = use_memo(move || {
        let sc = scores();
        let total_weight: f32 = criteria_clone.iter().map(|c| c.weight).sum();
        let weighted: f32 = sc
            .iter()
            .zip(criteria_clone.iter())
            .map(|(s, c)| s * c.weight)
            .sum();
        (weighted / total_weight).round() as u8
    });

    rsx! {
        div { class: "max-w-xl mx-auto p-6 rounded-xl shadow-xl bg-white dark:bg-gray-900 text-gray-900 dark:text-gray-200 space-y-6",
            h2 { class: "text-2xl font-bold text-center", "Research & Academia Evaluation" }

            for (i , c) in criteria.iter().enumerate() {
                div { class: "p-4 rounded-lg bg-gray-100 dark:bg-gray-800 shadow space-y-2",

                    div { class: "flex justify-between",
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

                    p { class: "text-sm text-gray-600 dark:text-gray-400", "{c.description}" }

                    input {
                        r#type: "range",
                        min: "0",
                        max: "10",
                        step: "0.1",
                        value: "{scores()[i]}",
                        class: "w-full cursor-pointer bg-gray-300 dark:bg-gray-700 h-2 rounded",
                        oninput: move |evt| {
                            let v = evt.value().parse::<f32>().unwrap_or(0.0);
                            scores.with_mut(|s| s[i] = v);
                        },
                    }
                }
            }

            h3 { class: "text-xl font-bold text-center mt-6", "Final Score: {final_score}/10" }
        }
    }
}
