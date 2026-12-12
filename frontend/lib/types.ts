export type PostStatus = "draft" | "scheduled" | "published";
export type SocialStatus = "queued" | "processing" | "published" | "dry_run" | "failed";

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
  social_copy: string | null;
  published_at: string | null;
  scheduled_at: string | null;
  reading_time_minutes: number;
  created_at: string;
  updated_at: string;
  social?: SocialDelivery | null;
}

export interface DeliveryAttempt {
  id: string;
  social_post_id: string;
  attempted_at: string;
  mode: string;
  success: boolean;
  request_payload: unknown;
  response_body: string | null;
  error: string | null;
  external_post_id: string | null;
}

export interface SocialDelivery {
  id: string;
  post_id: string;
  post_title: string;
  post_slug: string;
  platform: string;
  copy: string;
  image_url: string | null;
  canonical_url: string | null;
  status: SocialStatus | string;
  external_post_id: string | null;
  scheduled_at: string | null;
  published_at: string | null;
  last_error: string | null;
  attempt_count: number;
  next_attempt_at: string | null;
  payload: Record<string, unknown> | null;
  created_at: string;
  updated_at: string;
  attempts: DeliveryAttempt[];
}

export interface EnhanceResult {
  hook: string;
  paragraphs: string[];
  bullets: string[];
  takeaway: string;
  hashtags: string[];
  canonical_url: string;
  full_text: string;
  source: "llm" | "deterministic" | string;
  notice: string | null;
}

export interface Health {
  ok: boolean;
  facebook_mode: "live" | "dry_run" | string;
  ai_configured: boolean;
  site_name: string;
  site_url: string;
}

export interface CoverResult {
  url: string;
  width: number;
  height: number;
  source: string;
  fallback_reason: string | null;
}

export const THEMES = ["ink", "ocean", "ember", "forest", "dusk"] as const;
