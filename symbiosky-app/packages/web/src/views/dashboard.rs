use crate::Route;
use dioxus::prelude::*;

#[component]
pub fn Dashboard() -> Element {
    rsx! {
        div { class: "flex flex-col justify-around items-center w-full m-h-[100%] h-full p-5",
            h1 { class: "text-black dark:text-gray-300 text-6xl", "gm" }

            h2 { class: "dark:text-gray-300 text-2xl", "Say hi to your new Solana dApp." }

            div { id: "config-details",
                Link { to: Route::ConfigDetails(),
                    p { "🌭 Config Details " }
                }
            }

            div { id: "feed-timeline-view",
                Link {
                    to: Route::FeedView {
                        handle: "silicology.bsky.social".to_owned(),
                    },
                    p { "🌭 Profile View " }
                }
            }

            div { id: "bsky-home-view",
                Link { to: Route::BskyHome {},
                    p { "🌭 Bsky Home " }
                }
            }

            div { id: "initialize-proposal-view",
                Link { to: Route::InitializeProposalForm {},
                    p { "🌭 Initialize Proposal" }
                }
            }

            div { id: "conviction-vote-view",
                Link { to: Route::ConvictionVoteForm {},
                    p { "🌭 Conviction Vote" }
                }
            }
            div { id: "reputation-score-view",
                Link { to: Route::ReputationScoreForm {},
                    p { "🌭 Reputation Score" }
                }
            }

            div { id: "release-author-stake-view",
                Link { to: Route::ReleaseAuthorStakeForm {},
                    p { "🌭 Release Author Stake" }
                }
            }
            div { id: "release-conviction-stake-view",
                Link {
                    to: Route::ReleaseConvictionStakeForm {
                    },
                    p { "🌭 Release Conviction Stake" }
                }
            }

            div { class: "text-center flex flex-col justify-between items-center",
                h3 { class: "text-black dark:text-gray-300 text-md",
                    "Here are some helpful links to get you started."
                }
                div {
                    a {
                        class: "underline text-black dark:text-gray-300 text-md",
                        href: "https://crates.io/crates/wallet-adapter",
                        "Rust Wallet Adapter (crates.io)"
                    }
                }
                div {
                    a {
                        class: "underline text-black dark:text-gray-300 text-md",
                        href: "https://github.com/JamiiDao/SolanaWalletAdapter",
                        "Rust Wallet Adapter (Github)"
                    }
                }
                div {
                    a {
                        class: "underline text-black dark:text-gray-300 text-md",
                        href: "https://github.com/JamiiDao/SolanaWalletAdapter/tree/master/examples",
                        "Rust Wallet Adapter Examples"
                    }
                }
                div {
                    a {
                        class: "underline text-black dark:text-gray-300 text-md",
                        href: "https://github.com/JamiiDao/SolanaWalletAdapter/tree/master/templates",
                        "Rust Wallet Adapter Templates"
                    }
                }
                div {
                    a {
                        class: "underline text-black dark:text-gray-300 text-md",
                        href: "https://docs.solana.com/",
                        "Solana Docs"
                    }
                }
                div {
                    a {
                        class: "underline text-black dark:text-gray-300 text-md",
                        href: "https://faucet.solana.com/",
                        "Solana Faucet"
                    }
                }
                div {
                    a {
                        class: "underline text-black dark:text-gray-300 text-md",
                        href: "https://solanacookbook.com/",
                        "Solana Cookbook"
                    }
                }
                div {
                    a {
                        class: "underline text-black dark:text-gray-300 text-md",
                        href: "https://solana.stackexchange.com/",
                        "Solana Stack Overflow"
                    }
                }
                div {
                    a {
                        class: "underline text-black dark:text-gray-300 text-md",
                        href: "https://github.com/solana-developers/",
                        "Solana Developers GitHub"
                    }
                }
            }
        }
    }
}
