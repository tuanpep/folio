"use client";

import {
  ActionIcon,
  Badge,
  Button,
  Card,
  Group,
  Menu,
  Modal,
  SimpleGrid,
  Skeleton,
  Stack,
  Table,
  Text,
  TextInput,
  Title,
} from "@mantine/core";
import { notifications } from "@mantine/notifications";
import {
  IconDots,
  IconEdit,
  IconEye,
  IconPlus,
  IconSearch,
  IconTrash,
} from "@tabler/icons-react";
import Link from "next/link";
import { useEffect, useMemo, useState } from "react";
import { StatusBadge } from "@/components/StatusBadge";
import { deletePost, listAdminPosts, publishPost, unpublishPost } from "@/lib/api";
import { formatDate } from "@/lib/format";
import type { Post } from "@/lib/types";

type Filter = "all" | "published" | "draft";

export default function AdminHomePage() {
  const [posts, setPosts] = useState<Post[] | null>(null);
  const [error, setError] = useState<string | null>(null);
  const [query, setQuery] = useState("");
  const [filter, setFilter] = useState<Filter>("all");
  const [busyId, setBusyId] = useState<string | null>(null);
  const [pendingDelete, setPendingDelete] = useState<Post | null>(null);

  async function refresh() {
    const list = await listAdminPosts();
    setPosts(list.posts);
  }

  useEffect(() => {
    let cancelled = false;
    listAdminPosts()
      .then((list) => {
        if (!cancelled) setPosts(list.posts);
      })
      .catch((err: unknown) => {
        if (!cancelled) setError(err instanceof Error ? err.message : "Could not load the desk");
      });
    return () => {
      cancelled = true;
    };
  }, []);

  const stats = useMemo(() => {
    const rows = posts ?? [];
    return {
      total: rows.length,
      published: rows.filter((post) => post.status === "published").length,
      drafts: rows.filter((post) => post.status !== "published").length,
    };
  }, [posts]);

  const visible = useMemo(() => {
    const rows = posts ?? [];
    const needle = query.trim().toLowerCase();
    return rows.filter((post) => {
      if (filter === "published" && post.status !== "published") return false;
      if (filter === "draft" && post.status === "published") return false;
      if (!needle) return true;
      return [post.title, post.slug, post.tags.join(" ")].join(" ").toLowerCase().includes(needle);
    });
  }, [posts, query, filter]);

  async function togglePublish(post: Post) {
    setBusyId(post.id);
    try {
      if (post.status === "published") {
        await unpublishPost(post.id);
        notifications.show({ message: "Unpublished", color: "folio" });
      } else {
        await publishPost(post.id);
        notifications.show({ message: "Published", color: "folio" });
      }
      await refresh();
    } catch (err: unknown) {
      notifications.show({
        message: err instanceof Error ? err.message : "Update failed",
        color: "red",
      });
    } finally {
      setBusyId(null);
    }
  }

  async function confirmDelete() {
    if (!pendingDelete) return;
    setBusyId(pendingDelete.id);
    try {
      await deletePost(pendingDelete.id);
      notifications.show({ message: "Deleted", color: "folio" });
      setPendingDelete(null);
      await refresh();
    } catch (err: unknown) {
      notifications.show({
        message: err instanceof Error ? err.message : "Delete failed",
        color: "red",
      });
    } finally {
      setBusyId(null);
    }
  }

  if (error) {
    return (
      <Text c="red" p="md" style={{ borderRadius: 12, background: "var(--mantine-color-red-light)" }}>
        {error}
      </Text>
    );
  }

  if (!posts) {
    return <Skeleton height={280} radius="md" />;
  }

  return (
    <Stack gap="lg">
      <SimpleGrid cols={{ base: 1, sm: 3 }} spacing="md">
        <Kpi label="Total posts" value={stats.total} />
        <Kpi label="Published" value={stats.published} />
        <Kpi label="Drafts" value={stats.drafts} />
      </SimpleGrid>

      <Stack gap="sm">
        <Group gap="xs">
          {(
            [
              ["all", "All"],
              ["published", "Published"],
              ["draft", "Drafts"],
            ] as const
          ).map(([value, label]) => (
            <Button
              key={value}
              size="compact-md"
              radius="md"
              variant={filter === value ? "filled" : "default"}
              onClick={() => setFilter(value)}
            >
              {label}
            </Button>
          ))}
        </Group>
        <Group align="stretch" grow preventGrowOverflow={false} wrap="wrap">
          <TextInput
            placeholder="Search title, slug, tags"
            leftSection={<IconSearch size={16} />}
            value={query}
            onChange={(event) => setQuery(event.currentTarget.value)}
            style={{ flex: "1 1 220px" }}
            radius="md"
          />
          <Button
            component={Link}
            href="/admin/posts/new"
            leftSection={<IconPlus size={16} />}
            radius="md"
            style={{ flex: "0 0 auto" }}
          >
            New post
          </Button>
        </Group>
      </Stack>

      {visible.length === 0 ? (
        <Card withBorder padding="xl" radius="md">
          <Text c="dimmed">
            No notes match.{" "}
            <Link href="/admin/posts/new" style={{ color: "var(--mantine-color-folio-filled)" }}>
              Start one
            </Link>
            .
          </Text>
        </Card>
      ) : (
        <Card withBorder padding={0} radius="md" style={{ overflow: "hidden", width: "100%" }}>
          <Table.ScrollContainer minWidth={640} type="native">
            <Table verticalSpacing="sm" horizontalSpacing="md" highlightOnHover>
              <Table.Thead>
                <Table.Tr>
                  <Table.Th>Title</Table.Th>
                  <Table.Th>Status</Table.Th>
                  <Table.Th>Updated</Table.Th>
                  <Table.Th>Tags</Table.Th>
                  <Table.Th w={64} />
                </Table.Tr>
              </Table.Thead>
              <Table.Tbody>
                {visible.map((post) => (
                  <Table.Tr key={post.id}>
                    <Table.Td>
                      <Stack gap={2}>
                        <Text component={Link} href={`/admin/posts/${post.id}`} fw={600} style={{ textDecoration: "none", color: "inherit" }}>
                          {post.title}
                        </Text>
                        <Text size="xs" c="dimmed">
                          /{post.slug}
                        </Text>
                      </Stack>
                    </Table.Td>
                    <Table.Td>
                      <StatusBadge status={post.status} />
                    </Table.Td>
                    <Table.Td>
                      <Text size="sm" c="dimmed">
                        {formatDate(post.updated_at)}
                      </Text>
                    </Table.Td>
                    <Table.Td>
                      <Group gap={4}>
                        {post.tags.slice(0, 3).map((tag) => (
                          <Badge key={tag} size="sm" variant="light" color="folio" radius="sm">
                            {tag}
                          </Badge>
                        ))}
                      </Group>
                    </Table.Td>
                    <Table.Td>
                      <Menu shadow="md" width={180} position="bottom-end">
                        <Menu.Target>
                          <ActionIcon variant="subtle" loading={busyId === post.id} aria-label="Post actions">
                            <IconDots size={16} />
                          </ActionIcon>
                        </Menu.Target>
                        <Menu.Dropdown>
                          <Menu.Item component={Link} href={`/admin/posts/${post.id}`} leftSection={<IconEdit size={14} />}>
                            Edit
                          </Menu.Item>
                          {post.status === "published" ? (
                            <Menu.Item
                              component={Link}
                              href={`/posts/${post.slug}`}
                              target="_blank"
                              leftSection={<IconEye size={14} />}
                            >
                              View live
                            </Menu.Item>
                          ) : null}
                          <Menu.Item onClick={() => void togglePublish(post)}>
                            {post.status === "published" ? "Unpublish" : "Publish"}
                          </Menu.Item>
                          <Menu.Divider />
                          <Menu.Item color="red" leftSection={<IconTrash size={14} />} onClick={() => setPendingDelete(post)}>
                            Delete
                          </Menu.Item>
                        </Menu.Dropdown>
                      </Menu>
                    </Table.Td>
                  </Table.Tr>
                ))}
              </Table.Tbody>
            </Table>
          </Table.ScrollContainer>
        </Card>
      )}

      <Modal opened={Boolean(pendingDelete)} onClose={() => setPendingDelete(null)} title="Delete this note?" centered>
        <Stack>
          <Text size="sm">
            {pendingDelete ? `"${pendingDelete.title}" will be removed from the desk and the public site.` : null}
          </Text>
          <Group justify="flex-end">
            <Button variant="default" onClick={() => setPendingDelete(null)}>
              Cancel
            </Button>
            <Button color="red" loading={busyId === pendingDelete?.id} onClick={() => void confirmDelete()}>
              Delete
            </Button>
          </Group>
        </Stack>
      </Modal>
    </Stack>
  );
}

function Kpi({ label, value }: { label: string; value: number }) {
  return (
    <Card withBorder padding="lg" radius="md">
      <Text size="xs" tt="uppercase" c="dimmed" fw={700} style={{ letterSpacing: "0.12em" }}>
        {label}
      </Text>
      <Title order={2} mt={6} fz={34} style={{ letterSpacing: "-0.03em" }}>
        {value}
      </Title>
    </Card>
  );
}
