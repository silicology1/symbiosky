use dioxus::prelude::*;
use reqwest::Client;
use serde::Deserialize;
use serde_json::Value;

#[derive(Debug, Deserialize, Clone, PartialEq)]
struct FeedResponse {
    feed: Vec<FeedViewPost>,
}

#[derive(Debug, Deserialize, Clone, PartialEq)]
struct FeedViewPost {
    post: PostData,
}

#[derive(Debug, Deserialize, Clone, PartialEq)]
struct PostData {
    uri: String,
    cid: String,
    author: Author,
    record: Value,
}

#[derive(Debug, Deserialize, Clone, PartialEq)]
struct Author {
    did: String,
    handle: String,
    displayName: Option<String>,
}

async fn fetch_feed(handle: String) -> Result<Vec<FeedViewPost>, String> {
    let client = Client::new();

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
pub fn FeedView(handle: String) -> Element {
    let handle_for_resource = handle.clone();

    let feed_resource = use_resource(move || {
        let h = handle_for_resource.clone();
        async move { fetch_feed(h).await }
    });

    rsx! {
        div { class: "p-4 max-w-2xl mx-auto transition-colors
                bg-gray-50 text-gray-900
                dark:bg-gray-900 dark:text-gray-100",

            h1 { class: "text-xl font-bold mb-4", "Bluesky Feed for {handle}" }

            // Loading
            if feed_resource().is_none() {
                p { "Loading feed..." }
            } else if let Some(Err(err)) = feed_resource() {

                p { class: "text-red-500 dark:text-red-400", "Error: {err}" }
            } else if let Some(Ok(feed)) = feed_resource() {
                ul {
                    for item in feed {
                        {
                            let text = item
                                .post
                                .record
                                .get("text")
                                .and_then(|v| v.as_str())
                                .unwrap_or("(non-text post)")
                                .to_string();

                            let uri = item.post.uri.clone();
                            let rkey = uri.split('/').last().unwrap_or("");

                            let post_url = format!(
                                "https://bsky.app/profile/{}/post/{}",
                                item.post.author.handle,
                                rkey,
                            );

                            let mut links: Vec<String> = vec![];
                            if let Some(facets) = item.post.record.get("facets").and_then(|v| v.as_array()) {
                                for facet in facets {
                                    if let Some(features) = facet.get("features").and_then(|v| v.as_array())
                                    {

                                        for feature in features {
                                            if let Some(uri) = feature.get("uri").and_then(|v| v.as_str()) {
                                                links.push(uri.to_string());
                                            }
                                        }
                                    }
                                }
                            }
                            rsx! {
                                li { class: "rounded-2xl border p-4 shadow",

        
                                    p { class: "font-semibold",
                                        "{item.post.author.displayName.clone().unwrap_or(item.post.author.handle.clone())}"
                                    }
                                    p { "{text}" }
                                    a {
                                        href: "{post_url}",
                                        target: "_blank",
                                        class: "text-blue-600 hover:underline",
                                        "{post_url}"
                                    }
                                    if !links.is_empty() {
                                        ul {
                                            for link in links {
                                                li {
                                                    a {
                                                        href: "{link}",
                                                        target: "_blank",
                                                        class: "hover:underline",
                                                        "{link}"
                                                    }
                                                }
                                            }
                                        }
                                    }
                                }
                            }
                        }
                    }
                }
            }
        }
    }
}
