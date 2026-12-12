"use client";

import Link from "next/link";
import { useRouter } from "next/navigation";
import { use, useEffect, useMemo, useState } from "react";
import { FacebookPreview } from "@/components/FacebookPreview";
import { StatusPill } from "@/components/StatusPill";
import {
  ApiError,
  createPost,
  enhancePost,
  generateAiCover,
  generateCover,
  getAdminPost,
  publishPost,
  retryDelivery,
  unpublishPost,
  updatePost,
  uploadImage,
} from "@/lib/api";
import { canonicalUrl, slugify } from "@/lib/format";
import { THEMES, type Post, type SocialDelivery } from "@/lib/types";

export function NewPostScreen() {
  return <Editor postId={null} />;
}

export function EditPostScreen({ params }: { params: Promise<{ id: string }> }) {
  const { id } = use(params);
  return <Editor postId={id} />;
}

function Editor({ postId }: { postId: string | null }) {
  const router = useRouter();
  const [loading, setLoading] = useState(Boolean(postId));
  const [busy, setBusy] = useState<string | null>(null);
  const [error, setError] = useState<string | null>(null);
  const [notice, setNotice] = useState<string | null>(null);
  const [id, setId] = useState<string | null>(postId);
  const [title, setTitle] = useState("");
  const [subtitle, setSubtitle] = useState("");
  const [body, setBody] = useState("");
  const [tags, setTags] = useState("");
  const [theme, setTheme] = useState("ink");
  const [cover, setCover] = useState<string | null>(null);
  const [slug, setSlug] = useState("");
  const [status, setStatus] = useState("draft");
  const [socialCopy, setSocialCopy] = useState("");
  const [enhanceSource, setEnhanceSource] = useState<string | null>(null);
  const [social, setSocial] = useState<SocialDelivery | null>(null);
  const [scheduleAt, setScheduleAt] = useState("");

  useEffect(() => {
    if (!postId) return;
    let cancelled = false;
    getAdminPost(postId)
      .then((post) => {
        if (cancelled) return;
        applyPost(post);
      })
      .catch((err: unknown) => {
        if (!cancelled) setError(messageOf(err));
      })
      .finally(() => {
        if (!cancelled) setLoading(false);
      });
    return () => {
      cancelled = true;
    };
  }, [postId]);

  function applyPost(post: Post) {
    setId(post.id);
    setTitle(post.title);
    setSubtitle(post.subtitle ?? "");
    setBody(post.body_markdown);
    setTags(post.tags.join(", "));
    setTheme(post.theme || "ink");
    setCover(post.cover_image_url);
    setSlug(post.slug);
    setStatus(post.status);
    setSocialCopy(post.social_copy ?? post.social?.copy ?? "");
    setSocial(post.social ?? null);
  }

  const tagList = useMemo(
    () =>
      tags
        .split(",")
        .map((tag) => tag.trim())
        .filter(Boolean),
    [tags],
  );

  const payload = {
    title,
    subtitle,
    body_markdown: body,
    tags: tagList,
    theme,
    cover_image_url: cover,
    social_copy: socialCopy,
  };

  async function run(label: string, action: () => Promise<void>) {
    setBusy(label);
    setError(null);
    setNotice(null);
    try {
      await action();
    } catch (err) {
      setError(messageOf(err));
    } finally {
      setBusy(null);
    }
  }

  async function save() {
    await run("save", async () => {
      if (!title.trim() || !body.trim()) {
        throw new Error("Add a title and a body before saving.");
      }
      if (id) {
        applyPost(await updatePost(id, payload));
        setNotice("Draft saved.");
      } else {
        const created = await createPost(payload);
        router.replace(`/admin/posts/${created.id}`);
      }
    });
  }

  async function onUpload(file: File | undefined) {
    if (!file) return;
    await run("upload", async () => {
      const uploaded = await uploadImage(file);
      setCover(uploaded.url);
      if (id) applyPost(await updatePost(id, { ...payload, cover_image_url: uploaded.url }));
      setNotice("Image uploaded.");
    });
  }

  async function onCover(ai: boolean) {
    await run(ai ? "ai" : "cover", async () => {
      if (!title.trim()) throw new Error("Add a title so the card has something to say.");
      const result = ai
        ? await generateAiCover({ title, subtitle, theme, tag: tagList[0] ?? null })
        : await generateCover({ title, subtitle, theme, tag: tagList[0] ?? null });
      setCover(result.url);
      if (id) applyPost(await updatePost(id, { ...payload, cover_image_url: result.url }));
      setNotice(result.fallback_reason ?? (ai ? "AI cover composed." : "Cover card ready."));
      setEnhanceSource(result.source);
    });
  }

  async function onEnhance() {
    await run("enhance", async () => {
      if (!title.trim() || !body.trim()) {
        throw new Error("Add a title and a body before enhancing the post.");
      }
      let currentId = id;
      let currentSlug = slug;
      if (!currentId) {
        const created = await createPost(payload);
        currentId = created.id;
        currentSlug = created.slug;
        applyPost(created);
      }
      const url = canonicalUrl(currentSlug || slugify(title));
      const result = await enhancePost({
        title,
        subtitle,
        body_markdown: body,
        tags: tagList,
        canonical_url: url,
      });
      const saved = await updatePost(currentId, { ...payload, social_copy: result.full_text });
      applyPost(saved);
      setSocialCopy(result.full_text);
      setEnhanceSource(result.source);
      setNotice(result.notice ?? (result.source === "llm" ? "Enhanced with the language model." : "Enhanced with the built-in formatter."));
      if (!id) router.replace(`/admin/posts/${currentId}`);
    });
  }

  async function onPublish(when: "now" | "schedule") {
    await run(when, async () => {
      let currentId = id;
      if (!currentId) {
        if (!title.trim() || !body.trim()) throw new Error("Add a title and a body first.");
        const created = await createPost(payload);
        currentId = created.id;
        setId(created.id);
      } else {
        await updatePost(currentId, payload);
      }
      const published = await publishPost(currentId, {
        when,
        scheduled_at: when === "schedule" ? new Date(scheduleAt).toISOString() : null,
        social_copy: socialCopy,
        publish_to_facebook: true,
      });
      applyPost(published);
      setNotice(
        published.social?.status === "dry_run"
          ? "Recorded a dry run. Facebook credentials are not configured, so the Graph request was saved and not sent."
          : published.status === "scheduled"
            ? "Scheduled. The worker will publish it when the time arrives."
            : "Published.",
      );
      if (!id) router.replace(`/admin/posts/${currentId}`);
    });
  }

  async function onRetry() {
    if (!social) return;
    await run("retry", async () => {
      const delivery = await retryDelivery(social.id);
      setSocial(delivery);
      setNotice(delivery.status === "dry_run" ? "Retry recorded another dry run." : `Delivery is ${delivery.status}.`);
    });
  }

  if (loading) {
    return <div className="h-80 animate-pulse rounded-3xl bg-[#ebe4d8]" />;
  }

  return (
    <div className="grid items-start gap-8 lg:grid-cols-[minmax(0,1fr)_360px]">
      <div className="space-y-5">
        {error ? <p className="rounded-2xl bg-[#fde4dc] px-4 py-3 text-sm text-[#9f2d16]">{error}</p> : null}
        {notice ? <p className="rounded-2xl bg-foam px-4 py-3 text-sm text-pine-deep">{notice}</p> : null}

        <div className="flex flex-wrap items-center gap-3">
          <StatusPill status={status} />
          {social ? <StatusPill status={social.status} /> : null}
          {slug ? (
            <Link href={`/posts/${slug}`} className="text-sm text-pine-deep hover:underline">
              View public page
            </Link>
          ) : null}
        </div>

        <label className="block">
          <span className="text-sm text-muted">Title</span>
          <input
            value={title}
            onChange={(event) => setTitle(event.target.value)}
            className="mt-1 w-full rounded-2xl border border-line bg-card px-4 py-3 font-serif text-2xl outline-none focus:border-pine"
          />
        </label>
        <label className="block">
          <span className="text-sm text-muted">Subtitle</span>
          <input
            value={subtitle}
            onChange={(event) => setSubtitle(event.target.value)}
            className="mt-1 w-full rounded-2xl border border-line bg-card px-4 py-3 outline-none focus:border-pine"
          />
        </label>
        <label className="block">
          <span className="text-sm text-muted">Tags, comma separated</span>
          <input
            value={tags}
            onChange={(event) => setTags(event.target.value)}
            className="mt-1 w-full rounded-2xl border border-line bg-card px-4 py-3 outline-none focus:border-pine"
          />
        </label>

        <fieldset>
          <legend className="text-sm text-muted">Cover theme</legend>
          <div className="mt-2 flex flex-wrap gap-2">
            {THEMES.map((item) => (
              <button
                key={item}
                type="button"
                onClick={() => setTheme(item)}
                className={`rounded-full px-3 py-1 text-sm capitalize ${
                  theme === item ? "bg-ink text-paper" : "bg-card ring-1 ring-line"
                }`}
              >
                {item}
              </button>
            ))}
          </div>
        </fieldset>

        <div className="flex flex-wrap gap-2">
          <button type="button" className="rounded-full bg-card px-4 py-2 text-sm ring-1 ring-line disabled:opacity-60" disabled={busy !== null} onClick={() => onCover(false)}>
            {busy === "cover" ? "Drawing…" : "Generate cover card"}
          </button>
          <button type="button" className="rounded-full bg-card px-4 py-2 text-sm ring-1 ring-line disabled:opacity-60" disabled={busy !== null} onClick={() => onCover(true)}>
            {busy === "ai" ? "Asking…" : "Try AI image"}
          </button>
          <label className="cursor-pointer rounded-full bg-card px-4 py-2 text-sm ring-1 ring-line">
            {busy === "upload" ? "Uploading…" : "Upload image"}
            <input
              type="file"
              accept="image/png,image/jpeg"
              className="sr-only"
              onChange={(event) => onUpload(event.target.files?.[0])}
            />
          </label>
        </div>
        {cover ? (
          // eslint-disable-next-line @next/next/no-img-element
          <img src={cover} alt="" className="aspect-[1200/630] w-full rounded-3xl object-cover" />
        ) : null}
        {enhanceSource ? <p className="text-xs text-muted">Last image or copy source: {enhanceSource}</p> : null}

        <label className="block">
          <span className="text-sm text-muted">Essay, in Markdown</span>
          <textarea
            value={body}
            onChange={(event) => setBody(event.target.value)}
            rows={16}
            className="mt-1 w-full rounded-2xl border border-line bg-card px-4 py-3 font-mono text-sm outline-none focus:border-pine"
          />
        </label>

        <div className="rounded-3xl border border-line bg-card p-5">
          <div className="flex flex-wrap items-center justify-between gap-3">
            <div>
              <h2 className="font-serif text-2xl">Make the output better for post</h2>
              <p className="mt-1 text-sm text-muted">
                A hook, short lines, a takeaway, hashtags, and the essay URL. Edit anything before it goes out.
              </p>
            </div>
            <button type="button" className="rounded-full bg-ink px-4 py-2 text-sm text-paper disabled:opacity-60" disabled={busy !== null} onClick={onEnhance}>
              {busy === "enhance" ? "Writing…" : "Enhance"}
            </button>
          </div>
          <textarea
            value={socialCopy}
            onChange={(event) => setSocialCopy(event.target.value)}
            rows={12}
            className="mt-4 w-full rounded-2xl border border-line bg-paper px-4 py-3 text-sm outline-none focus:border-pine"
          />
          <p className="mt-2 text-xs text-muted">{socialCopy.length} characters</p>
        </div>

        <div className="flex flex-wrap items-end gap-3">
          <button type="button" className="rounded-full bg-ink px-4 py-2 text-sm text-paper disabled:opacity-60" disabled={busy !== null} onClick={save}>
            {busy === "save" ? "Saving…" : "Save draft"}
          </button>
          <button type="button" className="rounded-full bg-pine px-4 py-2 text-sm text-white disabled:opacity-60" disabled={busy !== null} onClick={() => onPublish("now")}>
            {busy === "now" ? "Publishing…" : "Publish now"}
          </button>
          <label className="text-sm text-muted">
            Schedule
            <input
              type="datetime-local"
              value={scheduleAt}
              onChange={(event) => setScheduleAt(event.target.value)}
              className="mt-1 block rounded-2xl border border-line bg-card px-3 py-2 text-ink"
            />
          </label>
          <button
            type="button"
            className="rounded-full bg-card px-4 py-2 text-sm ring-1 ring-line disabled:opacity-60"
            disabled={busy !== null || !scheduleAt}
            onClick={() => onPublish("schedule")}
          >
            {busy === "schedule" ? "Scheduling…" : "Schedule"}
          </button>
          {id && status !== "draft" ? (
            <button
              type="button"
              className="rounded-full bg-card px-4 py-2 text-sm ring-1 ring-line disabled:opacity-60"
              disabled={busy !== null}
              onClick={() =>
                run("draft", async () => {
                  applyPost(await unpublishPost(id));
                  setNotice("Moved back to drafts. A queued Page post was cancelled.");
                })
              }
            >
              Move to drafts
            </button>
          ) : null}
        </div>

        {social ? (
          <section className="rounded-3xl border border-line bg-card p-5 text-sm">
            <div className="flex flex-wrap items-center gap-3">
              <h2 className="font-serif text-2xl">Facebook delivery</h2>
              <StatusPill status={social.status} />
            </div>
            <p className="mt-2 text-muted">
              {social.status === "dry_run"
                ? "Credentials are not configured. The exact Graph API request was validated and stored."
                : social.status === "failed"
                  ? social.last_error
                  : social.status === "published"
                    ? `Live post ${social.external_post_id ?? ""}`.trim()
                    : social.status === "queued"
                      ? "Waiting for the worker."
                      : social.last_error}
            </p>
            {social.status === "failed" || social.status === "dry_run" ? (
              <button type="button" className="mt-3 rounded-full bg-card px-4 py-2 text-sm ring-1 ring-line disabled:opacity-60" disabled={busy !== null} onClick={onRetry}>
                {busy === "retry" ? "Retrying…" : "Retry"}
              </button>
            ) : null}
            {social.payload ? (
              <details className="mt-4">
                <summary className="cursor-pointer text-pine-deep">Graph request payload</summary>
                <pre className="mt-2 overflow-x-auto rounded-2xl bg-ink p-3 text-xs text-paper">
                  {JSON.stringify(social.payload, null, 2)}
                </pre>
              </details>
            ) : null}
            {social.attempts.length > 0 ? (
              <ul className="mt-4 space-y-2">
                {social.attempts.map((attempt) => (
                  <li key={attempt.id} className="text-muted">
                    {attempt.attempted_at} · {attempt.mode} · {attempt.success ? "ok" : attempt.error}
                  </li>
                ))}
              </ul>
            ) : null}
          </section>
        ) : null}
      </div>

      <aside className="lg:sticky lg:top-6">
        <p className="mb-3 text-xs uppercase tracking-[0.18em] text-muted">Facebook preview</p>
        <FacebookPreview copy={socialCopy} imageUrl={cover} />
      </aside>
    </div>
  );
}

function messageOf(error: unknown): string {
  if (error instanceof ApiError || error instanceof Error) return error.message;
  return "Something went wrong";
}
