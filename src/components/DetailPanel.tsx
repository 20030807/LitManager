import React, { useEffect, useState } from 'react';
import {
  Check,
  ExternalLink,
  FolderOpen,
  Paperclip,
  Plus,
  Star,
  Trash2,
} from 'lucide-react';
import type { Attachment, AttachmentKind, Category, Paper } from '../types';
import { ATTACHMENT_KINDS, formatBytes, formatShortDate } from '../types';

interface DetailPanelProps {
  paper: Paper | null;
  categories: Category[];
  attBoxRef: React.RefObject<HTMLDivElement>;
  attDragActive: boolean;
  onUpdatePaper: (id: string, data: Partial<{
    title: string;
    authors: string;
    year: number | null;
    venue: string;
    is_read: boolean;
    is_starred: boolean;
    category_id: string | null;
    tags: string;
    note: string;
  }>) => Promise<void>;
  onOpenPaper: (paper: Paper) => void;
  onRevealPaper: (paper: Paper) => void;
  onDeletePaper: (paper: Paper) => void;
  onAddAttachment: (paperId: string) => void;
  onOpenAttachment: (att: Attachment) => void;
  onRevealAttachment: (att: Attachment) => void;
  onUpdateAttachment: (id: string, data: Partial<{ name: string; kind: AttachmentKind }>) => Promise<void>;
  onDeleteAttachment: (att: Attachment) => void;
}

export const DetailPanel: React.FC<DetailPanelProps> = ({
  paper,
  categories,
  attBoxRef,
  attDragActive,
  onUpdatePaper,
  onOpenPaper,
  onRevealPaper,
  onDeletePaper,
  onAddAttachment,
  onOpenAttachment,
  onRevealAttachment,
  onUpdateAttachment,
  onDeleteAttachment,
}) => {
  const [title, setTitle] = useState('');
  const [authors, setAuthors] = useState('');
  const [year, setYear] = useState('');
  const [venue, setVenue] = useState('');
  const [tags, setTags] = useState('');
  const [note, setNote] = useState('');

  useEffect(() => {
    if (!paper) return;
    setTitle(paper.title);
    setAuthors(paper.authors);
    setYear(paper.year ? String(paper.year) : '');
    setVenue(paper.venue);
    setTags(paper.tags);
    setNote(paper.note);
  }, [paper?.id, paper?.updated_at]);

  if (!paper) {
    return (
      <aside className="detail-panel glass-surface">
        <div className="empty-state">
          <div style={{ fontSize: 14, fontWeight: 600, marginBottom: 6 }}>文献详情与附件</div>
          <div style={{ fontSize: 12.5, color: 'var(--text-tertiary)', lineHeight: 1.6 }}>
            点击左侧任意一篇文献，在这里编辑信息、写阅读笔记，或挂载中文翻译、汇报 PPT 等附加文件。
          </div>
        </div>
      </aside>
    );
  }

  const commitYear = () => {
    const trimmed = year.trim();
    const parsed = trimmed ? parseInt(trimmed, 10) : null;
    const valid = parsed && parsed >= 1900 && parsed <= 2100 ? parsed : null;
    if (valid !== paper.year) {
      onUpdatePaper(paper.id, { year: valid });
    }
  };

  return (
    <aside className="detail-panel glass-surface">
      <div className="detail-header">
        <span style={{ fontSize: 13.5, fontWeight: 700 }}>文献详情</span>
        <div style={{ display: 'flex', alignItems: 'center', gap: 4 }}>
          <button
            className="btn-icon"
            title={paper.is_starred ? '取消星标' : '加星标'}
            style={{ color: paper.is_starred ? '#f59e0b' : 'var(--text-secondary)' }}
            onClick={() => onUpdatePaper(paper.id, { is_starred: !paper.is_starred })}
          >
            <Star size={16} fill={paper.is_starred ? '#f59e0b' : 'none'} />
          </button>
          <button
            className="btn-icon"
            title="在文件夹中显示原文件"
            onClick={() => onRevealPaper(paper)}
          >
            <FolderOpen size={16} />
          </button>
          <button
            className="btn-icon btn-danger-ghost"
            title="删除该文献"
            onClick={() => onDeletePaper(paper)}
          >
            <Trash2 size={16} />
          </button>
        </div>
      </div>

      <div className="detail-body scroll-area">
        <div className="detail-quick-actions">
          <button className="btn-primary" style={{ flex: 1 }} onClick={() => onOpenPaper(paper)}>
            <ExternalLink size={14} />
            <span>打开原文献</span>
          </button>
          <button
            className="btn-glass"
            style={{
              background: paper.is_read ? 'var(--success-soft)' : undefined,
              color: paper.is_read ? 'var(--success)' : undefined,
              borderColor: paper.is_read ? 'rgba(16,185,129,0.28)' : undefined,
            }}
            onClick={() => onUpdatePaper(paper.id, { is_read: !paper.is_read })}
          >
            <Check size={14} />
            <span>{paper.is_read ? '已读' : '标为已读'}</span>
          </button>
        </div>

        <div>
          <label className="field-label">文献名称</label>
          <textarea
            className="glass-textarea"
            style={{ minHeight: 62, fontWeight: 600 }}
            value={title}
            onChange={(e) => setTitle(e.target.value)}
            onBlur={() => {
              const t = title.trim();
              if (t && t !== paper.title) onUpdatePaper(paper.id, { title: t });
            }}
          />
        </div>

        <div className="field-row-2">
          <div>
            <label className="field-label">作者</label>
            <input
              className="glass-input"
              placeholder="例如：Zhang et al."
              value={authors}
              onChange={(e) => setAuthors(e.target.value)}
              onBlur={() => {
                if (authors !== paper.authors) onUpdatePaper(paper.id, { authors });
              }}
            />
          </div>
          <div>
            <label className="field-label">年份</label>
            <input
              className="glass-input"
              placeholder="2026"
              value={year}
              onChange={(e) => setYear(e.target.value)}
              onBlur={commitYear}
            />
          </div>
        </div>

        <div>
          <label className="field-label">期刊 / 会议</label>
          <input
            className="glass-input"
            placeholder="例如：IEEE TSP / CVPR / arXiv"
            value={venue}
            onChange={(e) => setVenue(e.target.value)}
            onBlur={() => {
              if (venue !== paper.venue) onUpdatePaper(paper.id, { venue });
            }}
          />
        </div>

        <div className="field-row-2" style={{ gridTemplateColumns: '1fr 1fr' }}>
          <div>
            <label className="field-label">分类文件夹</label>
            <select
              className="glass-select"
              value={paper.category_id || ''}
              onChange={(e) =>
                onUpdatePaper(paper.id, { category_id: e.target.value || null })
              }
            >
              <option value="">未分类</option>
              {categories.map((c) => (
                <option key={c.id} value={c.id}>
                  {c.name}
                </option>
              ))}
            </select>
          </div>
          <div>
            <label className="field-label">标签（逗号分隔）</label>
            <input
              className="glass-input"
              placeholder="RFFI, 增量学习"
              value={tags}
              onChange={(e) => setTags(e.target.value)}
              onBlur={() => {
                if (tags !== paper.tags) onUpdatePaper(paper.id, { tags });
              }}
            />
          </div>
        </div>

        {/* Attachments Zone */}
        <div
          ref={attBoxRef}
          className={`attachments-box ${attDragActive ? 'drag-over' : ''}`}
        >
          <div className="attachments-box-head">
            <div style={{ display: 'flex', alignItems: 'center', gap: 6, fontSize: 12.5, fontWeight: 700 }}>
              <Paperclip size={14} color="var(--accent)" />
              <span>附加文件 ({paper.attachments.length})</span>
            </div>
            <button
              className="btn-glass"
              style={{ padding: '4px 10px', fontSize: 12 }}
              onClick={() => onAddAttachment(paper.id)}
            >
              <Plus size={13} />
              <span>添加附件</span>
            </button>
          </div>

          {paper.attachments.length === 0 ? (
            <div
              style={{
                padding: '16px 10px',
                textAlign: 'center',
                fontSize: 12,
                color: 'var(--text-tertiary)',
                lineHeight: 1.55,
              }}
            >
              可拖入或点击添加<strong>中文翻译</strong>、汇报 PPT、阅读笔记、代码压缩包等
            </div>
          ) : (
            <div>
              {paper.attachments.map((att) => {
                const kMeta = ATTACHMENT_KINDS[att.kind] || ATTACHMENT_KINDS.other;
                return (
                  <div
                    key={att.id}
                    className="att-item"
                    onDoubleClick={() => onOpenAttachment(att)}
                    title="双击用系统默认软件打开此附件"
                  >
                    <div className="att-item-info">
                      <div className="att-item-name">{att.name}</div>
                      <div className="att-item-meta">
                        <select
                          className="att-kind-select"
                          style={{ color: kMeta.color, background: kMeta.bg }}
                          value={att.kind}
                          onClick={(e) => e.stopPropagation()}
                          onChange={(e) =>
                            onUpdateAttachment(att.id, { kind: e.target.value as AttachmentKind })
                          }
                        >
                          <option value="translation">中文翻译</option>
                          <option value="slides">汇报 PPT</option>
                          <option value="notes">阅读笔记</option>
                          <option value="code">代码数据</option>
                          <option value="other">其他附件</option>
                        </select>
                        <span>{formatBytes(att.file_size)}</span>
                      </div>
                    </div>
                    <button
                      className="btn-icon"
                      style={{ width: 26, height: 26 }}
                      title="打开附件"
                      onClick={(e) => {
                        e.stopPropagation();
                        onOpenAttachment(att);
                      }}
                    >
                      <ExternalLink size={13} />
                    </button>
                    <button
                      className="btn-icon"
                      style={{ width: 26, height: 26 }}
                      title="打开所在目录"
                      onClick={(e) => {
                        e.stopPropagation();
                        onRevealAttachment(att);
                      }}
                    >
                      <FolderOpen size={13} />
                    </button>
                    <button
                      className="btn-icon btn-danger-ghost"
                      style={{ width: 26, height: 26 }}
                      title="移除附件"
                      onClick={(e) => {
                        e.stopPropagation();
                        onDeleteAttachment(att);
                      }}
                    >
                      <Trash2 size={13} />
                    </button>
                  </div>
                );
              })}
            </div>
          )}
        </div>

        <div>
          <label className="field-label">阅读笔记 / 摘要要点</label>
          <textarea
            className="glass-textarea"
            placeholder="记录核心贡献、实验结论、复现疑问或待办…"
            value={note}
            onChange={(e) => setNote(e.target.value)}
            onBlur={() => {
              if (note !== paper.note) onUpdatePaper(paper.id, { note });
            }}
          />
        </div>

        <div style={{ fontSize: 11, color: 'var(--text-tertiary)', lineHeight: 1.6, paddingBottom: 4 }}>
          <div>文件名：{paper.file_name}</div>
          <div>导入时间：{formatShortDate(paper.created_at)}</div>
          {paper.is_read && paper.read_at && <div>阅读完成：{formatShortDate(paper.read_at)}</div>}
          <div>存储模式：{paper.storage_mode === 'managed' ? '托管到软件库' : '仅关联原路径'}</div>
        </div>
      </div>
    </aside>
  );
};
