use crate::document::eval;
use std::collections::VecDeque;

use dioxus::prelude::*;
use gloo_timers::callback::Timeout;
use wallet_adapter::{ConnectionInfo, WalletAdapter};

use crate::views::bsky_views::feed_timeline_view::FeedView;
use crate::views::contract_views::reputation_funding::{
    conviction_vote_form::ConvictionVoteForm,
    initialize_config_transaction::InitializeConfigTransaction,
    initialize_proposal_form::InitializeProposalForm,
    release_author_stake_form::ReleaseAuthorStakeForm,
    release_conviction_stake_form::ReleaseConvictionStakeForm,
    reputation_score_form::ReputationScoreForm,
    state_view::author_state_view_form::AuthorStateViewForm,
    state_view::config_details::ConfigDetails,
    state_view::proposal_details_view_form::ProposalDetailsViewForm,
    state_view::score_view_form::ScoreStateViewForm, voter_state_view_form::VoterStateViewForm,
};
use crate::views::spl_token_transfer::token_transfer::TokenTransfer;

use crate::views::bsky_views::pages::bskyhome::BskyHome;

use crate::{
    views::{AccountState, ClusterNetState},
    Accounts, AdapterCluster, ClusterStore, Clusters, Dashboard, Extras, Footer, Header,
    NotificationInfo,
};

const FAVICON: Asset = asset!("/assets/favicon.png");
const TAILWIND_CSS: Asset = asset!("/assets/tailwind.css");
pub(crate) const LOGO: Asset = asset!("/assets/logo.svg");

pub(crate) static WALLET_ADAPTER: GlobalSignal<WalletAdapter> =
    Signal::global(|| WalletAdapter::init().unwrap());

pub(crate) static CLUSTER_STORAGE: GlobalSignal<ClusterStore> =
    Signal::global(|| ClusterStore::new(Vec::default()));

pub(crate) static GLOBAL_MESSAGE: GlobalSignal<VecDeque<NotificationInfo>> =
    Signal::global(|| VecDeque::default());

pub(crate) static ACCOUNT_STATE: GlobalSignal<AccountState> =
    Signal::global(|| AccountState::default());

pub(crate) static LOADING: GlobalSignal<Option<()>> = Signal::global(|| Option::default());

pub(crate) static CLUSTER_NET_STATE: GlobalSignal<ClusterNetState> =
    Signal::global(|| ClusterNetState::default());

pub(crate) static ACTIVE_CONNECTION: GlobalSignal<ConnectionInfo> =
    Signal::global(|| ConnectionInfo::default());

#[component]
pub(crate) fn App() -> Element {
    let wallet_event_listener = WALLET_ADAPTER.read().events().clone();
    let theme = use_signal(|| "dark".to_string());

    use_context_provider(|| theme);

    // Update the HTML class via JS when theme changes
    use_effect(move || {
        let mode = theme.read().clone();
        spawn(async move {
            let js = format!(
                "document.documentElement.classList.toggle('dark', {});",
                if mode == "dark" { "true" } else { "false" }
            );
            eval(&js);
        });
    });

    use_effect(|| {
        eval("document.body.classList.add('bg-white', 'dark:bg-gray-900');");
    });

    let clusters = vec![
        AdapterCluster::devnet(),
        AdapterCluster::mainnet(),
        AdapterCluster::testnet(),
        AdapterCluster::localnet(),
    ];

    if CLUSTER_STORAGE.write().add_clusters(clusters).is_err() {}

    spawn(async move {
        while let Ok(wallet_event) = wallet_event_listener.recv().await {
            *ACCOUNT_STATE.write() = AccountState::default();

            let connection_info = (*WALLET_ADAPTER.read().connection_info().await).clone();
            *ACTIVE_CONNECTION.write() = connection_info;

            GLOBAL_MESSAGE
                .write()
                .push_back(NotificationInfo::new(wallet_event));
        }
    });

    rsx! {
        document::Link { rel: "icon", href: FAVICON }
        document::Link { rel: "stylesheet", href: TAILWIND_CSS }
        document::Title { "Symbiosky" }

        div { class: "w-full flex min-h-screen font-[sans-serif] bg-gray-50 dark:bg-gray-900 text-gray-800 dark:text-gray-100",

            Notification {}


            div { class: "flex flex-col w-full min-h-full justify-between items-center",
                Router::<Route> {}
                ThemeToggleButton {}
                Footer {}
            }
        }
    }
}

#[component]
pub fn ThemeToggleButton() -> Element {
    let mut theme = use_context::<Signal<String>>();

    let toggle = move |_| {
        theme.set(if theme() == "light" {
            "dark".into()
        } else {
            "light".into()
        });
    };

    rsx! {
        button { onclick: toggle, class: "px-3 text-gray-800 dark:text-gray-100",
            if theme() == "light" {
                "🌙 Dark"
            } else {
                "☀️ Light"
            }
        }
    }
}

#[component]
fn Notification() -> Element {
    if GLOBAL_MESSAGE.read().is_empty() {
        return rsx! {};
    }

    let message_index = |key: u32| {
        let messages = GLOBAL_MESSAGE.read();
        let found_message = messages
            .iter()
            .enumerate()
            .find(|(_, value)| value.key() == key)
            .map(|(index, _value)| index);
        drop(messages);

        found_message
    };

    let timer_callback = |secs: u32, key: u32| {
        // Start a timeout for each notification
        spawn(async move {
            let timeout = Timeout::new(secs * 1000, move || {
                message_index(key).map(|index| GLOBAL_MESSAGE.write().remove(index));
            });
            timeout.forget();
        });
    };

    let mut key = Some(0u32);

    rsx! {
        div {
            id: "notification",
            class: "cursor-pointer fixed z-1000 top-4 right-4 flex flex-col space-y-2 min-w-[300px] shadow-lg dark:border-gray-700
               text-gray-800 dark:text-gray-100
               bg-gray-50 dark:bg-gray-800",
            for notification_info in GLOBAL_MESSAGE.read().clone().iter() {
                {
                    info!("Notification: {}", notification_info.message());
                }
                {
                    key.replace(notification_info.key());
                }

                {timer_callback(notification_info.secs(), notification_info.key())}

                div {
                    onclick: move |_| {
                        if let Some(key_inner) = key {
                            message_index(key_inner).map(|index| GLOBAL_MESSAGE.write().remove(index));
                        }
                        key.take();
                    },
                    key: "{notification_info.key()}",
                    class: "flex border border-gray-300 dark:border-gray-700
                            text-gray-900 dark:text-gray-50
                            w-full max-w-xs p-3 space-x-2
                            rounded-lg shadow-xl",

                    div { class: "ps-4 text-sm font-normal", "{notification_info.message()}" }
                }
            }
        }
    }
}

#[derive(Clone, Debug, PartialEq, Routable)]
#[rustfmt::skip]
pub enum Route {
    #[layout(Header)]
        #[route("/")]
        Dashboard(),
        #[route("/accounts")]
        Accounts(),
        #[route("/clusters")]
        Clusters(),
        #[route("/extras")]
        Extras(),
        #[route("/initialize-config")]
        InitializeConfigTransaction(),
        #[route("/config")]
        ConfigDetails(),
        #[route("/feed/:handle")]
        FeedView { handle: String },
        #[route("/bsky-home")]
        BskyHome(),
        #[route("/initialize-proposal")]
        InitializeProposalForm(),
        #[route("/conviction-vote")]
        ConvictionVoteForm(),
        #[route("/reputation-score")]
        ReputationScoreForm(),
        #[route("/release-author-stake")]
        ReleaseAuthorStakeForm(),
        #[route("/release-conviction-stake")]
        ReleaseConvictionStakeForm(),
        #[route("/token-transfer")]
        TokenTransfer(),
        #[route("/proposal-details")]
        ProposalDetailsViewForm(),
        #[route("/author-state")]
        AuthorStateViewForm(),
        #[route("/voter-state")]
        VoterStateViewForm(),
        #[route("/score-state")]
        ScoreStateViewForm(),


    #[end_layout]
    #[route("/:..route")]
    PageNotFound { route: Vec<String> },

}

#[component]
fn PageNotFound(route: Vec<String>) -> Element {
    rsx! {
        h1 { "Page not found" }
        p { "We are terribly sorry, but the page you requested doesn't exist." }
        pre { color: "red", "log:\nattemped to navigate to: {route:?}" }
    }
}
