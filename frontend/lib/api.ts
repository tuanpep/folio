import type { CoverResult, EnhanceResult, Health, Post, SocialDelivery } from "./types";

export class ApiError extends Error {
  status: number;

  constructor(status: number, message: string) {
    super(message);
    this.status = status;
  }
}

function backendBase(): string {
  return process.env.BACKEND_URL ?? "http://127.0.0.1:8080";
}

async function readError(response: Response): Promise<string> {
  try {
    const body = (await response.json()) as { error?: string };
    if (body.error) return body.error;
  } catch {
    /* response was not JSON */
  }
  return response.statusText || "Request failed";
}

export async function serverGet<T>(path: string): Promise<T> {
  const response = await fetch(`${backendBase()}${path}`, { cache: "no-store" });
  if (!response.ok) {
    throw new ApiError(response.status, await readError(response));
  }
  return (await response.json()) as T;
}

export async function clientSend<T>(path: string, init: RequestInit = {}): Promise<T> {
  const headers = new Headers(init.headers);
  const token = process.env.NEXT_PUBLIC_ADMIN_TOKEN;
  if (token) headers.set("authorization", `Bearer ${token}`);
  if (init.body && !(init.body instanceof FormData) && !headers.has("content-type")) {
    headers.set("content-type", "application/json");
  }
  const response = await fetch(path, { ...init, headers });
  if (!response.ok) {
    throw new ApiError(response.status, await readError(response));
  }
  return (await response.json()) as T;
}

export function getPublishedPosts() {
  return serverGet<{ posts: Post[] }>("/api/posts");
}

export function getPublishedPost(slug: string) {
  return serverGet<Post>(`/api/posts/${encodeURIComponent(slug)}`);
}

export function getHealth() {
  return clientSend<Health>("/api/health");
}

export function listAdminPosts() {
  return clientSend<{ posts: Post[] }>("/api/admin/posts");
}

export function getAdminPost(id: string) {
  return clientSend<Post>(`/api/admin/posts/${id}`);
}

export function createPost(body: Record<string, unknown>) {
  return clientSend<Post>("/api/admin/posts", {
    method: "POST",
    body: JSON.stringify(body),
  });
}

export function updatePost(id: string, body: Record<string, unknown>) {
  return clientSend<Post>(`/api/admin/posts/${id}`, {
    method: "PATCH",
    body: JSON.stringify(body),
  });
}

export function deletePost(id: string) {
  return clientSend<{ deleted: string }>(`/api/admin/posts/${id}`, { method: "DELETE" });
}

export function publishPost(id: string, body: Record<string, unknown>) {
  return clientSend<Post>(`/api/admin/posts/${id}/publish`, {
    method: "POST",
    body: JSON.stringify(body),
  });
}

export function unpublishPost(id: string) {
  return clientSend<Post>(`/api/admin/posts/${id}/unpublish`, { method: "POST" });
}

export function enhancePost(body: Record<string, unknown>) {
  return clientSend<EnhanceResult>("/api/admin/enhance", {
    method: "POST",
    body: JSON.stringify(body),
  });
}

export function generateCover(body: Record<string, unknown>) {
  return clientSend<CoverResult>("/api/admin/covers", {
    method: "POST",
    body: JSON.stringify(body),
  });
}

export function generateAiCover(body: Record<string, unknown>) {
  return clientSend<CoverResult>("/api/admin/images/generate", {
    method: "POST",
    body: JSON.stringify(body),
  });
}

export async function uploadImage(file: File) {
  const body = new FormData();
  body.set("file", file);
  return clientSend<{ url: string; bytes: number; content_type: string }>("/api/admin/uploads", {
    method: "POST",
    body,
  });
}

export function listDeliveries() {
  return clientSend<{ deliveries: SocialDelivery[] }>("/api/admin/social");
}

export function retryDelivery(id: string) {
  return clientSend<SocialDelivery>(`/api/admin/social/${id}/retry`, { method: "POST" });
}
