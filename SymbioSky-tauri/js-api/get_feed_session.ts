// src/atproto_wrapper.ts
import { AtpAgent, type AppBskyFeedGetTimeline } from "@atproto/api";

export interface FeedItem {
  handle: string;
  text: string;
}

export async function getFeedFromSession(
  sessionJson: string,
  limit: number = 30,
  cursor: string | null = null,
): Promise<FeedItem[]> {
  // Parse stored session JSON
  const session = JSON.parse(sessionJson);

  // Create agent and restore session
  const agent = new AtpAgent({ service: "https://bsky.social" });
  await agent.resumeSession(session);

  // Fetch feed
  const { data }: { data: AppBskyFeedGetTimeline.OutputSchema } =
    await agent.getTimeline({ cursor: cursor ?? undefined, limit });

  const { feed: postsArray } = data;

  // Simplify results
  const simplified: FeedItem[] = postsArray.map((postView) => ({
    handle: postView.post.author.handle,
    text: (postView.post.record as any)?.text ?? "",
  }));

  return simplified;
}
