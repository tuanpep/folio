"use client";

import {
  Alert,
  Button,
  Group,
  Image,
  Modal,
  Paper,
  Select,
  SimpleGrid,
  Stack,
  Tabs,
  Text,
  Textarea,
  TextInput,
  TagsInput,
  Title,
} from "@mantine/core";
import { Dropzone, IMAGE_MIME_TYPE } from "@mantine/dropzone";
import { notifications } from "@mantine/notifications";
import { IconMarkdown, IconPhoto, IconUpload } from "@tabler/icons-react";
import { useRouter } from "next/navigation";
import { use, useEffect, useState } from "react";
import { MarkdownBody } from "@/components/MarkdownBody";
import { StatusBadge } from "@/components/StatusBadge";
import {
  createPost,
  deletePost,
  generateCover,
  getAdminPost,
  publishPost,
  unpublishPost,
  updatePost,
  uploadImage,
} from "@/lib/api";
import { THEMES, type Post } from "@/lib/types";

export function EditPostScreen({ params }: { params: Promise<{ id: string }> }) {
  const { id } = use(params);
  return <Editor postId={id} />;
}

export function Editor({ postId }: { postId: string | null }) {
  const router = useRouter();
  const [loading, setLoading] = useState(Boolean(postId));
  const [busy, setBusy] = useState<string | null>(null);
  const [error, setError] = useState<string | null>(null);
  const [confirmDelete, setConfirmDelete] = useState(false);
  const [id, setId] = useState<string | null>(postId);
  const [title, setTitle] = useState("");
  const [subtitle, setSubtitle] = useState("");
  const [body, setBody] = useState("");
  const [tags, setTags] = useState<string[]>([]);
  const [theme, setTheme] = useState("ink");
  const [cover, setCover] = useState<string | null>(null);
  const [slug, setSlug] = useState("");
  const [status, setStatus] = useState("draft");

  useEffect(() => {
    if (!postId) return;
    let cancelled = false;
    getAdminPost(postId)
      .then((post) => {
        if (!cancelled) applyPost(post);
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
    setTags(post.tags);
    setTheme(post.theme || "ink");
    setCover(post.cover_image_url);
    setSlug(post.slug);
    setStatus(post.status);
  }

  function fields(): Record<string, unknown> {
    const payload: Record<string, unknown> = {
      title: title.trim(),
      subtitle,
      body_markdown: body,
      tags,
      theme,
      cover_image_url: cover ?? "",
    };
    if (slug.trim()) payload.slug = slug.trim();
    return payload;
  }

  function requireFields(): boolean {
    if (!title.trim() || !body.trim()) {
      setError("Title and body are required.");
      return false;
    }
    setError(null);
    return true;
  }

  async function save() {
    if (!requireFields()) return;
    setBusy("save");
    try {
      if (!id) {
        const post = await createPost(fields());
        notifications.show({ message: "Draft saved", color: "folio" });
        router.push(`/admin/posts/${post.id}`);
        return;
      }
      applyPost(await updatePost(id, fields()));
      notifications.show({ message: "Saved", color: "folio" });
    } catch (err: unknown) {
      setError(messageOf(err));
    } finally {
      setBusy(null);
    }
  }

  async function publish() {
    if (!requireFields()) return;
    setBusy("publish");
    try {
      let currentId = id;
      if (!currentId) {
        const created = await createPost(fields());
        currentId = created.id;
      } else {
        await updatePost(currentId, fields());
      }
      const post = await publishPost(currentId);
      applyPost(post);
      notifications.show({ message: "Published", color: "folio" });
      if (!id) router.replace(`/admin/posts/${currentId}`);
    } catch (err: unknown) {
      setError(messageOf(err));
    } finally {
      setBusy(null);
    }
  }

  async function unpublish() {
    if (!id) return;
    setBusy("unpublish");
    try {
      applyPost(await unpublishPost(id));
      notifications.show({ message: "Moved back to draft", color: "folio" });
    } catch (err: unknown) {
      setError(messageOf(err));
    } finally {
      setBusy(null);
    }
  }

  async function remove() {
    if (!id) return;
    setBusy("delete");
    try {
      await deletePost(id);
      notifications.show({ message: "Deleted", color: "folio" });
      router.push("/admin");
    } catch (err: unknown) {
      setError(messageOf(err));
      setBusy(null);
    }
  }

  async function makeCover() {
    if (!title.trim()) {
      setError("Add a title before generating a cover.");
      return;
    }
    setBusy("cover");
    setError(null);
    try {
      const result = await generateCover({
        title: title.trim(),
        subtitle: subtitle.trim() || undefined,
        tag: tags[0],
        theme,
      });
      setCover(result.url);
      if (id) applyPost(await updatePost(id, { cover_image_url: result.url }));
      notifications.show({ message: "1200×630 cover generated", color: "folio" });
    } catch (err: unknown) {
      setError(messageOf(err));
    } finally {
      setBusy(null);
    }
  }

  async function onFile(file: File | null) {
    if (!file) return;
    setBusy("upload");
    setError(null);
    try {
      const uploaded = await uploadImage(file);
      setCover(uploaded.url);
      if (id) applyPost(await updatePost(id, { cover_image_url: uploaded.url }));
      notifications.show({ message: "Image uploaded", color: "folio" });
    } catch (err: unknown) {
      setError(messageOf(err));
    } finally {
      setBusy(null);
    }
  }

  if (loading) {
    return <Text c="dimmed">Loading the note…</Text>;
  }

  return (
    <Stack gap="lg">
      <Group justify="space-between">
        <Title order={2} style={{ letterSpacing: "-0.02em" }}>
          {id ? "Edit note" : "New note"}
        </Title>
        {id ? <StatusBadge status={status} /> : null}
      </Group>

      {error ? (
        <Alert color="red" variant="light">
          {error}
        </Alert>
      ) : null}

      <SimpleGrid cols={{ base: 1, md: 2 }} spacing="lg">
        <Stack>
          <TextInput label="Title" value={title} onChange={(event) => setTitle(event.currentTarget.value)} required />
          <TextInput
            label="Subtitle"
            value={subtitle}
            onChange={(event) => setSubtitle(event.currentTarget.value)}
          />
          <TextInput
            label="Slug"
            description="Leave blank to generate one from the title."
            value={slug}
            onChange={(event) => setSlug(event.currentTarget.value)}
          />
          <TagsInput
            label="Tags"
            description="Up to eight topics."
            placeholder="Rust, Writing"
            value={tags}
            onChange={setTags}
            maxTags={8}
          />
          <Select
            label="Cover theme"
            data={THEMES.map((item) => ({ value: item, label: item }))}
            value={theme}
            onChange={(value) => setTheme(value ?? "ink")}
            allowDeselect={false}
          />
        </Stack>

        <Paper withBorder radius="md" p="md">
          <Stack>
            <Text fw={650}>Cover · 1200×630</Text>
            {cover ? (
              <Image src={cover} alt="" radius="md" mah={220} fit="cover" />
            ) : (
              <Text c="dimmed" size="sm">
                Generate a card or drop an image. Covers keep every essay shareable.
              </Text>
            )}
            <Dropzone
              onDrop={(files) => void onFile(files[0] ?? null)}
              accept={IMAGE_MIME_TYPE}
              maxFiles={1}
              loading={busy === "upload"}
              radius="md"
            >
              <Group justify="center" gap="sm" mih={84} style={{ pointerEvents: "none" }}>
                <IconUpload size={18} />
                <div>
                  <Text size="sm">Drag image here or click to upload</Text>
                  <Text size="xs" c="dimmed">
                    PNG or JPEG
                  </Text>
                </div>
              </Group>
            </Dropzone>
            <Group>
              <Button
                variant="default"
                leftSection={<IconPhoto size={16} />}
                loading={busy === "cover"}
                onClick={() => void makeCover()}
              >
                Generate cover
              </Button>
            </Group>
          </Stack>
        </Paper>
      </SimpleGrid>

      <Tabs defaultValue="write" radius="md">
        <Tabs.List>
          <Tabs.Tab value="write" leftSection={<IconMarkdown size={14} />}>
            Write
          </Tabs.Tab>
          <Tabs.Tab value="preview">Preview</Tabs.Tab>
          <Tabs.Tab value="split" visibleFrom="md">
            Split
          </Tabs.Tab>
        </Tabs.List>

        <Tabs.Panel value="write" pt="md">
          <Textarea
            label="Body"
            description="Markdown with fenced code blocks."
            autosize
            minRows={16}
            value={body}
            onChange={(event) => setBody(event.currentTarget.value)}
            styles={{ input: { fontFamily: "var(--font-mono), ui-monospace, monospace", fontSize: 13.5 } }}
            required
          />
        </Tabs.Panel>

        <Tabs.Panel value="preview" pt="md">
          <Paper withBorder radius="md" p="lg">
            {body.trim() ? <MarkdownBody markdown={body} /> : <Text c="dimmed">Nothing to preview yet.</Text>}
          </Paper>
        </Tabs.Panel>

        <Tabs.Panel value="split" pt="md">
          <SimpleGrid cols={2} spacing="md">
            <Textarea
              autosize
              minRows={18}
              value={body}
              onChange={(event) => setBody(event.currentTarget.value)}
              styles={{ input: { fontFamily: "var(--font-mono), ui-monospace, monospace", fontSize: 13.5 } }}
            />
            <Paper withBorder radius="md" p="lg" style={{ maxHeight: 640, overflow: "auto" }}>
              {body.trim() ? <MarkdownBody markdown={body} /> : <Text c="dimmed">Live preview</Text>}
            </Paper>
          </SimpleGrid>
        </Tabs.Panel>
      </Tabs>

      <Group>
        <Button loading={busy === "save"} onClick={() => void save()}>
          Save
        </Button>
        <Button variant="filled" color="folio" loading={busy === "publish"} onClick={() => void publish()}>
          Publish
        </Button>
        {id && status !== "draft" ? (
          <Button variant="default" loading={busy === "unpublish"} onClick={() => void unpublish()}>
            Unpublish
          </Button>
        ) : null}
        {id ? (
          <Button variant="subtle" color="red" onClick={() => setConfirmDelete(true)}>
            Delete
          </Button>
        ) : null}
        {status === "published" && slug ? (
          <Button component="a" href={`/posts/${slug}`} variant="subtle" target="_blank">
            View live
          </Button>
        ) : null}
      </Group>

      <Modal opened={confirmDelete} onClose={() => setConfirmDelete(false)} title="Delete this note?" centered>
        <Stack>
          <Text size="sm">The public page comes down with it.</Text>
          <Group justify="flex-end">
            <Button variant="default" onClick={() => setConfirmDelete(false)}>
              Cancel
            </Button>
            <Button color="red" loading={busy === "delete"} onClick={() => void remove()}>
              Delete
            </Button>
          </Group>
        </Stack>
      </Modal>
    </Stack>
  );
}

function messageOf(error: unknown): string {
  return error instanceof Error ? error.message : "Something went wrong";
}
