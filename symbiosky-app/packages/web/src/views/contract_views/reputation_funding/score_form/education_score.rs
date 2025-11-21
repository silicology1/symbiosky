use dioxus::prelude::*;

#[component]
pub fn LongFormEducationScore() -> Element {
    #[derive(Clone)]
    struct Criterion {
        label: &'static str,
        description: &'static str,
        weight: f32,
    }

    let criteria = vec![
        Criterion {
            label: "Depth of Explanation",
            description: "Does the content explore the topic thoroughly with examples?",
            weight: 3.0,
        },
        Criterion {
            label: "Pedagogical Strength",
            description: "Is it structured for learning? Progressive steps, clarity, scaffolding?",
            weight: 2.5,
        },
        Criterion {
            label: "Beginner Accessibility",
            description: "Can new learners understand without prior knowledge?",
            weight: 2.0,
        },
        Criterion {
            label: "Open Access",
            description: "Is the learning material free and publicly usable?",
            weight: 3.5,
        },
    ];

    let mut scores = use_signal(|| vec![5.0; 4]);
    let cloned = criteria.clone();

    let final_score = use_memo(move || {
        let sc = scores();
        let tw = cloned.iter().map(|c| c.weight).sum::<f32>();
        let ws = sc
            .iter()
            .zip(cloned.iter())
            .map(|(s, c)| s * c.weight)
            .sum::<f32>();
        (ws / tw).round() as u8
    });

    rsx! {
        div { class: "max-w-xl mx-auto p-6 rounded-xl shadow-xl bg-white dark:bg-gray-900 space-y-6",
            h2 { class: "text-2xl font-bold text-center", "Education Evaluation" }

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

                    p { class: "text-gray-600 dark:text-gray-400 text-sm leading-relaxed",
                        "{c.description}"
                    }

                    input {
                        r#type: "range",
                        min: "0",
                        max: "10",
                        step: "0.1",
                        value: "{scores()[i]}",
                        class: "w-full h-2 bg-gray-300 dark:bg-gray-700 rounded",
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
