"use client";

import {
  Alert,
  Button,
  FileButton,
  Group,
  Image,
  Modal,
  Paper,
  Select,
  SimpleGrid,
  Stack,
  Text,
  Textarea,
  TextInput,
  Title,
} from "@mantine/core";
import { notifications } from "@mantine/notifications";
import { IconPhoto, IconUpload } from "@tabler/icons-react";
import { useRouter } from "next/navigation";
import { use, useEffect, useState } from "react";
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
  const [tags, setTags] = useState("");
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
    setTags(post.tags.join(", "));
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
      tags: tags
        .split(",")
        .map((tag) => tag.trim())
        .filter(Boolean),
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
        notifications.show({ message: "Draft saved", color: "teal" });
        router.push(`/admin/posts/${post.id}`);
        return;
      }
      applyPost(await updatePost(id, fields()));
      notifications.show({ message: "Saved", color: "teal" });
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
      let postId = id;
      if (!postId) {
        const created = await createPost(fields());
        postId = created.id;
      } else {
        await updatePost(postId, fields());
      }
      const post = await publishPost(postId);
      applyPost(post);
      notifications.show({ message: "Published", color: "teal" });
      if (!id) router.replace(`/admin/posts/${postId}`);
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
      notifications.show({ message: "Moved back to draft", color: "teal" });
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
      notifications.show({ message: "Deleted", color: "teal" });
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
      const firstTag = tags
        .split(",")
        .map((tag) => tag.trim())
        .find(Boolean);
      const result = await generateCover({
        title: title.trim(),
        subtitle: subtitle.trim() || undefined,
        tag: firstTag,
        theme,
      });
      setCover(result.url);
      if (id) applyPost(await updatePost(id, { cover_image_url: result.url }));
      notifications.show({ message: "Cover generated", color: "teal" });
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
      notifications.show({ message: "Image uploaded", color: "teal" });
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
        <Title order={2}>{id ? "Edit note" : "New note"}</Title>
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
          <TextInput
            label="Tags"
            description="Comma-separated, up to eight."
            value={tags}
            onChange={(event) => setTags(event.currentTarget.value)}
          />
          <Select
            label="Cover theme"
            data={THEMES.map((item) => ({ value: item, label: item }))}
            value={theme}
            onChange={(value) => setTheme(value ?? "ink")}
            allowDeselect={false}
          />
        </Stack>
        <Paper withBorder radius="lg" p="md">
          <Stack>
            <Text fw={600}>Cover · 1200×630</Text>
            {cover ? (
              <Image src={cover} alt="" radius="md" mah={220} fit="cover" />
            ) : (
              <Text c="dimmed" size="sm">
                A cover is drawn when you save, or you can generate one now.
              </Text>
            )}
            <Group>
              <Button
                variant="default"
                leftSection={<IconPhoto size={16} />}
                loading={busy === "cover"}
                onClick={() => void makeCover()}
              >
                Generate cover
              </Button>
              <FileButton onChange={(file) => void onFile(file)} accept="image/png,image/jpeg">
                {(props) => (
                  <Button {...props} variant="default" leftSection={<IconUpload size={16} />} loading={busy === "upload"}>
                    Upload image
                  </Button>
                )}
              </FileButton>
            </Group>
          </Stack>
        </Paper>
      </SimpleGrid>
      <Textarea
        label="Body"
        description="Markdown, with fenced code blocks."
        autosize
        minRows={14}
        value={body}
        onChange={(event) => setBody(event.currentTarget.value)}
        required
      />
      <Group>
        <Button loading={busy === "save"} onClick={() => void save()}>
          Save
        </Button>
        <Button variant="filled" color="teal" loading={busy === "publish"} onClick={() => void publish()}>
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
            View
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
