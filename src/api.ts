import { invoke } from '@tauri-apps/api/core';
import type {
  Attachment,
  AttachmentKind,
  BootstrapData,
  Category,
  LanInfo,
  Paper,
  Settings,
  SortMode,
  Stats,
  ViewFilter,
} from './types';

export function isTauriEnv(): boolean {
  return typeof window !== 'undefined' && '__TAURI_INTERNALS__' in window;
}

let cachedBaseUrl = '';
let cachedPin = '';

try {
  cachedPin = localStorage.getItem('litmanager_pin') || '';
} catch {
  cachedPin = '';
}

export async function initApiBase(): Promise<string> {
  if (cachedBaseUrl) return cachedBaseUrl;
  if (isTauriEnv()) {
    try {
      const port = await invoke<number>('get_backend_port');
      cachedBaseUrl = `http://127.0.0.1:${port}`;
      return cachedBaseUrl;
    } catch {
      cachedBaseUrl = 'http://127.0.0.1:17890';
      return cachedBaseUrl;
    }
  }
  cachedBaseUrl = '';
  return cachedBaseUrl;
}

export function getApiBase(): string {
  return cachedBaseUrl;
}

export function setSavedPin(pin: string) {
  cachedPin = pin.trim();
  try {
    if (cachedPin) {
      localStorage.setItem('litmanager_pin', cachedPin);
    } else {
      localStorage.removeItem('litmanager_pin');
    }
  } catch {
    // ignore storage errors
  }
}

export function getSavedPin(): string {
  return cachedPin;
}

export class ApiError extends Error {
  status: number;
  pinRequired: boolean;
  constructor(message: string, status: number, pinRequired = false) {
    super(message);
    this.status = status;
    this.pinRequired = pinRequired;
  }
}

async function request<T>(path: string, init: RequestInit = {}): Promise<T> {
  await initApiBase();
  const headers = new Headers(init.headers || {});
  if (cachedPin) {
    headers.set('X-Lit-Pin', cachedPin);
  }
  if (init.body && !(init.body instanceof FormData) && !headers.has('Content-Type')) {
    headers.set('Content-Type', 'application/json');
  }

  const res = await fetch(`${cachedBaseUrl}${path}`, {
    ...init,
    headers,
  });

  if (!res.ok) {
    let msg = `请求失败 (${res.status})`;
    let pinRequired = false;
    try {
      const errData = await res.json();
      if (errData?.error) msg = errData.error;
      if (errData?.pin_required) pinRequired = true;
    } catch {
      // ignore json parse error
    }
    throw new ApiError(msg, res.status, pinRequired);
  }

  return res.json() as Promise<T>;
}

export async function checkHealth(): Promise<{
  ok: boolean;
  port: number;
  pin_required: boolean;
  lan_enabled: boolean;
}> {
  return request('/api/health');
}

export async function verifyPin(pin: string): Promise<void> {
  await request('/api/auth/verify', {
    method: 'POST',
    body: JSON.stringify({ pin }),
  });
  setSavedPin(pin);
}

export async function fetchBootstrap(): Promise<BootstrapData> {
  return request('/api/bootstrap');
}

export async function fetchPapers(params: {
  view?: ViewFilter;
  category_id?: string | null;
  q?: string;
  sort?: SortMode;
}): Promise<{ papers: Paper[]; stats: Stats; categories: Category[] }> {
  const sp = new URLSearchParams();
  if (params.view && params.view !== 'all') sp.set('view', params.view);
  if (params.category_id) sp.set('category_id', params.category_id);
  if (params.q?.trim()) sp.set('q', params.q.trim());
  if (params.sort) sp.set('sort', params.sort);
  const qs = sp.toString();
  return request(`/api/papers${qs ? `?${qs}` : ''}`);
}

export async function importPapersByPaths(
  paths: string[],
  categoryId?: string | null
): Promise<{ created: Paper[]; errors: string[] }> {
  return request('/api/papers/import-paths', {
    method: 'POST',
    body: JSON.stringify({ paths, category_id: categoryId || null }),
  });
}

export async function importPapersByFiles(
  files: FileList | File[],
  categoryId?: string | null
): Promise<{ created: Paper[]; errors: string[] }> {
  const fd = new FormData();
  if (categoryId) fd.append('category_id', categoryId);
  Array.from(files).forEach((file) => {
    fd.append('files', file, file.name);
  });
  return request('/api/papers/import', {
    method: 'POST',
    body: fd,
  });
}

export async function updatePaper(
  id: string,
  payload: Partial<{
    title: string;
    authors: string;
    year: number | null;
    venue: string;
    is_read: boolean;
    is_starred: boolean;
    category_id: string | null;
    tags: string;
    note: string;
  }>
): Promise<Paper> {
  return request(`/api/papers/${id}`, {
    method: 'PATCH',
    body: JSON.stringify(payload),
  });
}

export async function deletePaper(id: string): Promise<void> {
  await request(`/api/papers/${id}`, { method: 'DELETE' });
}

export async function openPaperLocal(id: string): Promise<void> {
  await request(`/api/papers/${id}/open`, { method: 'POST' });
}

export async function revealPaperLocal(id: string): Promise<void> {
  await request(`/api/papers/${id}/reveal`, { method: 'POST' });
}

export function getPaperFileUrl(id: string, download = false): string {
  const sp = new URLSearchParams();
  if (download) sp.set('download', '1');
  if (cachedPin) sp.set('pin', cachedPin);
  const qs = sp.toString();
  return `${cachedBaseUrl}/api/papers/${id}/file${qs ? `?${qs}` : ''}`;
}

export async function importAttachmentsByPaths(
  paperId: string,
  paths: string[],
  kind: AttachmentKind | 'auto' = 'auto'
): Promise<{ created: Attachment[]; errors: string[] }> {
  return request(`/api/papers/${paperId}/attachments/import-paths`, {
    method: 'POST',
    body: JSON.stringify({ paths, kind }),
  });
}

export async function importAttachmentsByFiles(
  paperId: string,
  files: FileList | File[],
  kind: AttachmentKind | 'auto' = 'auto'
): Promise<{ created: Attachment[]; errors: string[] }> {
  const fd = new FormData();
  fd.append('kind', kind);
  Array.from(files).forEach((file) => {
    fd.append('files', file, file.name);
  });
  return request(`/api/papers/${paperId}/attachments`, {
    method: 'POST',
    body: fd,
  });
}

export async function updateAttachment(
  id: string,
  payload: Partial<{ name: string; kind: AttachmentKind }>
): Promise<Attachment> {
  return request(`/api/attachments/${id}`, {
    method: 'PATCH',
    body: JSON.stringify(payload),
  });
}

export async function deleteAttachment(id: string): Promise<void> {
  await request(`/api/attachments/${id}`, { method: 'DELETE' });
}

export async function openAttachmentLocal(id: string): Promise<void> {
  await request(`/api/attachments/${id}/open`, { method: 'POST' });
}

export async function revealAttachmentLocal(id: string): Promise<void> {
  await request(`/api/attachments/${id}/reveal`, { method: 'POST' });
}

export function getAttachmentFileUrl(id: string, download = false): string {
  const sp = new URLSearchParams();
  if (download) sp.set('download', '1');
  if (cachedPin) sp.set('pin', cachedPin);
  const qs = sp.toString();
  return `${cachedBaseUrl}/api/attachments/${id}/file${qs ? `?${qs}` : ''}`;
}

export async function createCategory(name: string, color: string): Promise<Category> {
  return request('/api/categories', {
    method: 'POST',
    body: JSON.stringify({ name, color }),
  });
}

export async function updateCategory(
  id: string,
  payload: Partial<{ name: string; color: string }>
): Promise<Category> {
  return request(`/api/categories/${id}`, {
    method: 'PATCH',
    body: JSON.stringify(payload),
  });
}

export async function deleteCategory(id: string): Promise<void> {
  await request(`/api/categories/${id}`, { method: 'DELETE' });
}

export async function updateSettings(payload: Partial<Settings>): Promise<Settings> {
  return request('/api/settings', {
    method: 'PATCH',
    body: JSON.stringify(payload),
  });
}

export async function fetchLanInfo(): Promise<LanInfo> {
  return request('/api/lan/info');
}

export async function openDataFolderNative(): Promise<void> {
  if (isTauriEnv()) {
    await invoke('open_data_folder');
  }
}

export function subscribeEvents(onEvent: (type: string) => void): () => void {
  let closed = false;
  let es: EventSource | null = null;
  let timer: number | null = null;

  const connect = async () => {
    if (closed) return;
    await initApiBase();
    const qs = cachedPin ? `?pin=${encodeURIComponent(cachedPin)}` : '';
    es = new EventSource(`${cachedBaseUrl}/api/events${qs}`);
    es.onmessage = (evt) => {
      try {
        const data = JSON.parse(evt.data);
        if (data?.type) onEvent(data.type);
      } catch {
        // ignore heartbeat
      }
    };
    es.onerror = () => {
      es?.close();
      if (!closed) {
        timer = window.setTimeout(connect, 2500);
      }
    };
  };

  connect();
  return () => {
    closed = true;
    if (timer) window.clearTimeout(timer);
    es?.close();
  };
}
