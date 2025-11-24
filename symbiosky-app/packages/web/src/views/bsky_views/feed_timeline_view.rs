use dioxus::prelude::*;
use reqwest::Client;
use serde::Deserialize;
use serde_json::Value;

// -------------------- DATA TYPES --------------------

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

// -------------------- FETCH FEED --------------------

async fn fetch_feed(handle: String) -> Result<Vec<FeedViewPost>, String> {
    let client = Client::new();

    // Resolve handle → DID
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

    // Fetch feed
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

// -------------------- MODAL COMPONENT --------------------

#[component]
fn ImageModal(open: bool, img_url: String, onclose: EventHandler<()>) -> Element {
    if !open {
        return rsx! {};
    }

    rsx! {
        div {
            class: "fixed inset-0 bg-black bg-opacity-70 flex items-center justify-center z-50",
            onclick: move |_| onclose(()),

            div {
                class: "relative max-w-3xl w-full p-4",
                onclick: move |e| e.stop_propagation(), // Prevent closing when clicking inside

                img {
                    src: "{img_url}",
                    class: "rounded-xl max-h-[90vh] mx-auto shadow-lg",
                }

                button {
                    class: "absolute top-2 right-2
                                w-8 h-8
                                flex items-center justify-center
                                rounded-full
                                border border-gray-300 dark:border-gray-600
                                bg-white dark:bg-gray-800
                                text-gray-600 dark:text-gray-300
                                hover:bg-gray-100 dark:hover:bg-gray-700
                                hover:text-gray-900 dark:hover:text-white
                                transition-all shadow-sm",
                    onclick: move |_| onclose(()),
                    "✕"
                }
            }
        }
    }
}

// -------------------- MAIN FEED VIEW --------------------

#[component]
pub fn FeedView(handle: String) -> Element {
    let mut modal_open = use_signal(|| false);
    let mut modal_img = use_signal(|| "".to_string());

    let feed_resource = use_resource({
        let handle = handle.clone();
        move || {
            let h = handle.clone();
            async move { fetch_feed(h).await }
        }
    });

    rsx! {
        // Modal
        ImageModal {
            open: modal_open(),
            img_url: modal_img(),
            onclose: move |_| {
                modal_open.set(false);
                modal_img.set("".into());
            },
        }

        div {
            class: "p-6 max-w-3xl mx-auto transition-colors
                     bg-gray-50 text-gray-900
                     dark:bg-gray-900 dark:text-gray-100 space-y-4",

            h1 { class: "text-2xl font-bold mb-6", "Bluesky Feed for {handle}" }

            // Loading
            if feed_resource().is_none() {
                p { "Loading feed..." }
            } else if let Some(Err(err)) = feed_resource() {
                p { class: "text-red-500 dark:text-red-400", "Error: {err}" }
            } else if let Some(Ok(feed)) = feed_resource() {
                ul { class: "space-y-5",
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

                                // Extract links

                                // Extract images

                                // app.bsky.embed.images

                                // app.bsky.embed.external

                                // Render post

                                // Author

                                // Text

                                // IMAGES with Modal Viewer

                                // Square image (fills the square)
                                // Links

                                // Post link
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
                            let mut images: Vec<(String, String)> = vec![];
                            let did = item.post.author.did.clone();
                            if let Some(embed) = item.post.record.get("embed") {
                                let embed_type = embed.get("$type").and_then(|v| v.as_str());
                                if embed_type == Some("app.bsky.embed.images")
                                    || embed_type == Some("app.bsky.embed.images#main")
                                {
                                    if let Some(arr) = embed.get("images").and_then(|v| v.as_array()) {
                                        for img in arr {
                                            if let Some(cid) = img
                                                .get("image")
                                                .and_then(|x| x.get("ref"))
                                                .and_then(|x| x.get("$link"))
                                                .and_then(|v| v.as_str())
                                            {
                                                images
                                                    .push((
                                                        format!(
                                                            "https://cdn.bsky.app/img/feed_thumbnail/plain/{}/{}@jpeg",
                                                            did,
                                                            cid,
                                                        ),
                                                        format!(
                                                            "https://cdn.bsky.app/img/feed_fullsize/plain/{}/{}@jpeg",
                                                            did,
                                                            cid,
                                                        ),
                                                    ));
                                            }
                                        }
                                    }
                                }
                                if embed_type == Some("app.bsky.embed.external")
                                    || embed_type == Some("app.bsky.embed.external#main")
                                {
                                    if let Some(ext) = embed.get("external") {
                                        if let Some(cid) = ext
                                            .get("thumb")
                                            .and_then(|x| x.get("ref"))
                                            .and_then(|x| x.get("$link"))
                                            .and_then(|v| v.as_str())
                                        {
                                            images
                                                .push((
                                                    format!(
                                                        "https://cdn.bsky.app/img/feed_thumbnail/plain/{}/{}@jpeg",
                                                        did,
                                                        cid,
                                                    ),
                                                    format!(
                                                        "https://cdn.bsky.app/img/feed_fullsize/plain/{}/{}@jpeg",
                                                        did,
                                                        cid,
                                                    ),
                                                ));
                                        }
                                    }
                                }
                            }
                            rsx! {
                                li { class: "rounded-2xl border border-gray-300 dark:border-gray-700
                                                                             p-5 shadow-sm bg-white dark:bg-gray-800
                                                                             transition-all duration-200 hover:shadow-lg space-y-4",
        
                                    div { class: "flex items-center gap-3",
                                        div { class: "flex flex-col",
                                            p { class: "font-semibold text-lg",
                                                "{item.post.author.displayName.clone().unwrap_or(item.post.author.handle.clone())}"
                                            }
                                            p { class: "text-gray-500 dark:text-gray-400 text-sm", "@{item.post.author.handle}" }
                                        }
                                    }
        
                                    p { class: "text-base leading-relaxed whitespace-pre-wrap", "{text}" }
        
                                    if !images.is_empty() {
                                        div { class: "grid grid-cols-2 gap-3", // 2 columns like the screenshot
                                            for (thumb , full) in images {
                                                div { class: "relative w-full aspect-square rounded-xl overflow-hidden
                                                                                            border border-gray-300 dark:border-gray-700 bg-black cursor-pointer",
        
                                                    img {
                                                        src: "{thumb}",
                                                        class: "absolute inset-0 w-full h-full object-cover hover:opacity-80 transition",
                                                        onclick: {
                                                            let full = full.clone();
                                                            move |_| {
                                                                modal_img.set(full.clone());
                                                                modal_open.set(true);
                                                            }
                                                        },
                                                    }
                                                }
                                            }
                                        }
                                    }
                                    if !links.is_empty() {
                                        div { class: "space-y-2",
                                            for link in links {
                                                div { class: "border rounded-xl p-3 bg-gray-100 dark:bg-gray-700
                                                                                              hover:bg-gray-200 dark:hover:bg-gray-600 transition",
                                                    a {
                                                        href: "{link}",
                                                        target: "_blank",
                                                        class: "text-blue-600 dark:text-blue-400 underline break-all",
                                                        "{link}"
                                                    }
                                                }
                                            }
                                        }
                                    }
        
                                    a {
                                        href: "{post_url}",
                                        target: "_blank",
                                        class: "block text-sm text-blue-600 dark:text-blue-400 underline",
                                        "View on Bluesky"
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
