export type PostStatus = "draft" | "scheduled" | "published";

export interface Post {
  id: string;
  title: string;
  subtitle: string | null;
  slug: string;
  body_markdown: string;
  excerpt: string;
  cover_image_url: string | null;
  tags: string[];
  status: PostStatus | string;
  theme: string;
  published_at: string | null;
  scheduled_at: string | null;
  reading_time_minutes: number;
  created_at: string;
  updated_at: string;
}

export interface Health {
  ok: boolean;
  site_name: string;
  site_url: string;
}

export interface CoverResult {
  url: string;
  public_url: string;
  bytes: number;
  width: number;
  height: number;
  content_type: string;
}

export interface TagCount {
  name: string;
  count: number;
}

export const THEMES = ["ink", "ocean", "ember", "forest", "dusk"] as const;
