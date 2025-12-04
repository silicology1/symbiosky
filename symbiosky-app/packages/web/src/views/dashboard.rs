use crate::Route;
use dioxus::prelude::*;

#[component]
pub fn Dashboard() -> Element {
    rsx! {
        div { class: "flex flex-col justify-around items-center w-full m-h-[100%] h-full p-5",
            h1 { class: "text-black dark:text-gray-300 text-6xl", "Symbiosky Navigation" }

            div { id: "config-details",
                Link { to: Route::ConfigDetails(),
                    p { class: "flex items-center px-4 py-2 rounded-lg hover:bg-gray-200 dark:hover:bg-gray-700 transition text-gray-800 dark:text-gray-200",
                        "🛠️ Config Details "
                    }
                }
            }

            div { id: "feed-timeline-view",
                Link {
                    to: Route::FeedView {
                        handle: "symbiosky.bsky.social".to_owned(),
                    },
                    p { class: "flex items-center px-4 py-2 rounded-lg hover:bg-gray-200 dark:hover:bg-gray-700 transition text-gray-800 dark:text-gray-200",
                        "👤 Profile View "
                    }
                }
            }

            div { id: "bsky-home-view",
                Link { to: Route::BskyHome {},
                    p { class: "flex items-center px-4 py-2 rounded-lg hover:bg-gray-200 dark:hover:bg-gray-700 transition text-gray-800 dark:text-gray-200",
                        "🏠 Bsky Home "
                    }
                }
            }

            div { id: "initialize-proposal-view",
                Link { to: Route::InitializeProposalForm {},
                    p { class: "flex items-center px-4 py-2 rounded-lg hover:bg-gray-200 dark:hover:bg-gray-700 transition text-gray-800 dark:text-gray-200",
                        "📝 Initialize Proposal"
                    }
                }
            }

            div { id: "conviction-vote-view",
                Link { to: Route::ConvictionVoteForm {},
                    p { class: "flex items-center px-4 py-2 rounded-lg hover:bg-gray-200 dark:hover:bg-gray-700 transition text-gray-800 dark:text-gray-200",
                        "🗳️ Conviction Vote"
                    }
                }
            }

            div { id: "reputation-score-view",
                Link { to: Route::ReputationScoreForm {},
                    p { class: "flex items-center px-4 py-2 rounded-lg hover:bg-gray-200 dark:hover:bg-gray-700 transition text-gray-800 dark:text-gray-200",
                        "🌟 Reputation Score"
                    }
                }
            }

            div { id: "release-author-stake-view",
                Link { to: Route::ReleaseAuthorStakeForm {},
                    p { class: "flex items-center px-4 py-2 rounded-lg hover:bg-gray-200 dark:hover:bg-gray-700 transition text-gray-800 dark:text-gray-200",
                        "🔓 Release Author Stake"
                    }
                }
            }

            div { id: "release-conviction-stake-view",
                Link {
                    to: Route::ReleaseConvictionStakeForm {
                    },
                    p { class: "flex items-center px-4 py-2 rounded-lg hover:bg-gray-200 dark:hover:bg-gray-700 transition text-gray-800 dark:text-gray-200",
                        "💰 Release Conviction Stake"
                    }
                }
            }

            div { id: "token-transfer-view",
                Link { to: Route::TokenTransfer {},
                    p { class: "flex items-center px-4 py-2 rounded-lg hover:bg-gray-200 dark:hover:bg-gray-700 transition text-gray-800 dark:text-gray-200",
                        "🔄 Token Transfer"
                    }
                }
            }


            div { id: "proposal-details-view",
                Link { to: Route::ProposalDetailsViewForm {},
                    p { class: "flex items-center px-4 py-2 rounded-lg hover:bg-gray-200 dark:hover:bg-gray-700 transition text-gray-800 dark:text-gray-200",
                        "📝 Proposal Details"
                    }
                }
            }



            div { id: "author-state-details-view",
                Link { to: Route::AuthorStateViewForm {},
                    p { class: "flex items-center px-4 py-2 rounded-lg hover:bg-gray-200 dark:hover:bg-gray-700 transition text-gray-800 dark:text-gray-200",
                        "👤 Author State Details"
                    }
                }
            }

            div { id: "voter-state-details-view",
                Link { to: Route::VoterStateViewForm {},
                    p { class: "flex items-center px-4 py-2 rounded-lg hover:bg-gray-200 dark:hover:bg-gray-700 transition text-gray-800 dark:text-gray-200",
                        "🧮 Voter State Details"
                    }
                }
            }



             div { id: "score-state-details-view",
                 Link { to: Route::ScoreStateViewForm {},
                     p { class: "flex items-center px-4 py-2 rounded-lg hover:bg-gray-200 dark:hover:bg-gray-700 transition text-gray-800 dark:text-gray-200",
                         "📊 Score State Details"
                     }
                 }
             }

        }
    }
}
