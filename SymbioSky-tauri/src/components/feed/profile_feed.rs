use crate::components::navigation::nav::Nav;
use leptos::prelude::*;
use leptos::task::spawn_local;
use leptos_router::hooks::use_params_map;
use reqwest::Client;
use serde::Deserialize;
use serde_json::Value;

#[derive(Debug, Deserialize, Clone)]
struct FeedResponse {
    feed: Vec<FeedViewPost>,
}

#[derive(Debug, Deserialize, Clone)]
struct FeedViewPost {
    post: PostData,
}

#[derive(Debug, Deserialize, Clone)]
struct PostData {
    uri: String,
    cid: String,
    author: Author,
    record: Value,
}

#[derive(Debug, Deserialize, Clone)]
struct Author {
    did: String,
    handle: String,
    displayName: Option<String>,
}

async fn fetch_feed(handle: String) -> Result<Vec<FeedViewPost>, String> {
    let client = Client::new();

    // Resolve handle -> DID
    let did_resp = client
        .get(format!(
            "https://public.api.bsky.app/xrpc/com.atproto.identity.resolveHandle?handle={handle}"
        ))
        .send()
        .await
        .map_err(|e| e.to_string())?
        .json::<serde_json::Value>()
        .await
        .map_err(|e| e.to_string())?;

    let did = did_resp["did"]
        .as_str()
        .ok_or("Failed to resolve DID")?
        .to_string();

    // Fetch author feed
    let resp = client
        .get("https://public.api.bsky.app/xrpc/app.bsky.feed.getAuthorFeed")
        .query(&[
            ("actor", did.as_str()),
            ("limit", "50"),
            ("filter", "posts_with_replies"),
        ])
        .send()
        .await
        .map_err(|e| e.to_string())?
        .json::<FeedResponse>()
        .await
        .map_err(|e| e.to_string())?;

    Ok(resp.feed)
}

#[component]
pub fn FeedView() -> impl IntoView {
    let params = use_params_map();
    let handle = move || params.read().get("handle").unwrap_or_default();

    // Stores for posts and loading/error state
    let (posts, set_posts) = signal::<Vec<FeedViewPost>>(vec![]);
    let (loading, set_loading) = signal(true);
    let (error, set_error) = signal::<Option<String>>(None);

    // 🔹 Spawn async task to fetch feed
    spawn_local({
        let handle = handle();
        async move {
            set_loading.set(true);
            match fetch_feed(handle).await {
                Ok(feed) => {
                    set_posts.set(feed);
                    set_error.set(None);
                }
                Err(e) => set_error.set(Some(e)),
            }
            set_loading.set(false);
        }
    });

    view! {
        <>
            <Nav />
            <div class="p-4 max-w-2xl mx-auto transition-colors
             bg-gray-50 text-gray-900
             dark:bg-gray-900 dark:text-gray-100">
                <h1 class="text-xl font-bold mb-4">"Bluesky Feed for " {move || handle()}</h1>

                {move || {
                    if loading.get() {
                        view! { <p>"Loading feed..."</p> }.into_any()
                    } else if let Some(err) = error.get() {
                        view! { <p class="text-red-500 dark:text-red-400">{"Error: "}{err}</p> }
                            .into_any()
                    } else {
                        view! {
                            <ul class="space-y-4">
                                {posts
                                    .get()
                                    .iter()
                                    .map(|item| {
                                        let text = item
                                            .post
                                            .record
                                            .get("text")
                                            .and_then(|v| v.as_str())
                                            .unwrap_or("(non-text post)")
                                            .to_string();
                                        let uri = &item.post.uri;
                                        let rkey = uri.split('/').last().unwrap_or_default();
                                        let post_url = format!(
                                            "https://bsky.app/profile/{}/post/{}",
                                            item.post.author.handle,
                                            rkey,
                                        );
                                        let mut links = Vec::new();
                                        if let Some(facets) = item
                                            .post
                                            .record
                                            .get("facets")
                                            .and_then(|v| v.as_array())
                                        {
                                            for facet in facets {
                                                if let Some(features) = facet
                                                    .get("features")
                                                    .and_then(|v| v.as_array())
                                                {
                                                    for feature in features {
                                                        if let Some(uri) = feature
                                                            .get("uri")
                                                            .and_then(|v| v.as_str())
                                                        {
                                                            links.push(uri.to_string());
                                                        }
                                                    }
                                                }
                                            }
                                        }

                                        view! {
                                            <li class="rounded-2xl border border-gray-200 bg-white p-4 shadow
                                             hover:shadow-lg transition-all
                                             dark:bg-gray-800 dark:border-gray-700">
                                                <p class="text-sm font-semibold mb-1 text-gray-800 dark:text-gray-200">
                                                    {item
                                                        .post
                                                        .author
                                                        .displayName
                                                        .clone()
                                                        .unwrap_or(item.post.author.handle.clone())}
                                                </p>
                                                <p class="text-base whitespace-pre-wrap mb-2 text-gray-700 dark:text-gray-300">
                                                    {text}
                                                </p>
                                                <a
                                                    class="text-blue-600 dark:text-blue-400 text-sm hover:underline"
                                                    href=post_url.clone()
                                                    target="_blank"
                                                >
                                                    {post_url.clone()}
                                                </a>
                                                <ul class="mt-2 space-y-1 text-xs text-green-600 dark:text-green-400">
                                                    {links
                                                        .iter()
                                                        .map(|link| {
                                                            view! {
                                                                <li>
                                                                    <a
                                                                        href=link.clone()
                                                                        target="_blank"
                                                                        class="hover:underline"
                                                                    >
                                                                        {link.clone()}
                                                                    </a>
                                                                </li>
                                                            }
                                                        })
                                                        .collect_view()}
                                                </ul>
                                            </li>
                                        }
                                    })
                                    .collect_view()}
                            </ul>
                        }
                            .into_any()
                    }
                }}
            </div>
        </>
    }
}
