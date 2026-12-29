export type AttachmentKind = 'translation' | 'slides' | 'notes' | 'code' | 'other';
export type ViewFilter = 'all' | 'unread' | 'read' | 'starred' | 'attachments' | 'translation';
export type ThemeId = 'apple-light' | 'ice-sky' | 'warm-mist' | 'neon-sunset' | 'aurora-night' | 'pure-focus';
export type SortMode = 'created_desc' | 'unread_first' | 'year_desc' | 'year_asc' | 'title' | 'updated';

export interface Category {
  id: string;
  name: string;
  color: string;
  sort_order: number;
  count: number;
  created_at: string;
}

export interface Attachment {
  id: string;
  paper_id: string;
  name: string;
  kind: AttachmentKind;
  file_path: string;
  storage_mode: 'managed' | 'linked';
  file_size: number;
  created_at: string;
}

export interface Paper {
  id: string;
  title: string;
  authors: string;
  year: number | null;
  venue: string;
  file_path: string;
  storage_mode: 'managed' | 'linked';
  file_name: string;
  file_size: number;
  page_count: number | null;
  is_read: boolean;
  read_at: string | null;
  is_starred: boolean;
  category_id: string | null;
  tags: string;
  note: string;
  created_at: string;
  updated_at: string;
  attachments: Attachment[];
}

export interface Stats {
  total: number;
  unread: number;
  read: number;
  starred: number;
  with_attachments: number;
  with_translation: number;
}

export interface Settings {
  storage_mode: 'managed' | 'linked';
  lan_enabled: boolean;
  lan_port: number;
  lan_pin_enabled: boolean;
  lan_pin: string;
  theme: ThemeId;
  preferred_ip: string;
}

export interface BootstrapData {
  papers: Paper[];
  categories: Category[];
  stats: Stats;
  settings: Settings;
  is_local: boolean;
  lan_port: number;
  data_dir: string;
}

export interface NetworkInterface {
  name: string;
  ip: string;
  is_preferred: boolean;
}

export interface LanInfo {
  enabled: boolean;
  port: number;
  active_ip: string;
  url: string;
  qr_svg: string;
  pin_enabled: boolean;
  pin: string;
  interfaces: NetworkInterface[];
}

export const ATTACHMENT_KINDS: Record<
  AttachmentKind,
  { label: string; shortLabel: string; color: string; bg: string }
> = {
  translation: {
    label: '中文翻译',
    shortLabel: '译',
    color: '#0a84ff',
    bg: 'rgba(10, 132, 255, 0.14)',
  },
  slides: {
    label: '汇报 PPT',
    shortLabel: 'PPT',
    color: '#ff9500',
    bg: 'rgba(255, 149, 0, 0.16)',
  },
  notes: {
    label: '阅读笔记',
    shortLabel: '笔记',
    color: '#30b958',
    bg: 'rgba(48, 185, 88, 0.15)',
  },
  code: {
    label: '代码数据',
    shortLabel: '代码',
    color: '#8b5cf6',
    bg: 'rgba(139, 92, 246, 0.15)',
  },
  other: {
    label: '其他附件',
    shortLabel: '附件',
    color: '#64748b',
    bg: 'rgba(100, 116, 139, 0.15)',
  },
};

export const THEMES: Array<{ id: ThemeId; name: string; desc: string; swatch: string }> = [
  {
    id: 'apple-light',
    name: 'Apple 浅色原生',
    desc: '苹果蓝 #3478F6 · 柔和白',
    swatch: 'linear-gradient(135deg, #f5f5f7 0%, #e8edf7 55%, #3478f6 100%)',
  },
  {
    id: 'neon-sunset',
    name: '暮紫暖橙',
    desc: '深紫与落日橙霓虹液态玻璃',
    swatch: 'linear-gradient(135deg, #271b52 0%, #563274 48%, #f08955 100%)',
  },
  {
    id: 'ice-sky',
    name: '晴空冰蓝',
    desc: '通透苹果风浅色',
    swatch: 'linear-gradient(135deg, #c9e4ff 0%, #e7ddff 55%, #f5faff 100%)',
  },
  {
    id: 'warm-mist',
    name: '暖霜晨雾',
    desc: '柔和护眼米白',
    swatch: 'linear-gradient(135deg, #fde8d3 0%, #f6e1ee 55%, #fbfaf6 100%)',
  },
  {
    id: 'aurora-night',
    name: '极光深夜',
    desc: '深邃霓虹玻璃',
    swatch: 'linear-gradient(135deg, #0b1630 0%, #1d1545 55%, #091d2b 100%)',
  },
  {
    id: 'pure-focus',
    name: '极简纯净',
    desc: '克制专注白底',
    swatch: 'linear-gradient(135deg, #f3f5f8 0%, #e8ecf2 100%)',
  },
];

export const CATEGORY_COLORS = [
  '#0a84ff',
  '#5e5ce6',
  '#30b958',
  '#ff9500',
  '#ff3b30',
  '#06b6d4',
  '#ec4899',
  '#64748b',
];

export function formatBytes(bytes: number): string {
  if (!bytes || bytes <= 0) return '0 B';
  if (bytes < 1024) return `${bytes} B`;
  if (bytes < 1024 * 1024) return `${(bytes / 1024).toFixed(1)} KB`;
  if (bytes < 1024 * 1024 * 1024) return `${(bytes / (1024 * 1024)).toFixed(1)} MB`;
  return `${(bytes / (1024 * 1024 * 1024)).toFixed(2)} GB`;
}

export function formatShortDate(iso: string | null): string {
  if (!iso) return '';
  const d = new Date(iso);
  if (Number.isNaN(d.getTime())) return '';
  const m = String(d.getMonth() + 1).padStart(2, '0');
  const day = String(d.getDate()).padStart(2, '0');
  return `${d.getFullYear()}-${m}-${day}`;
}
