import React from 'react';
import {
  Check,
  FilePlus2,
  FolderOpen,
  Paperclip,
  Star,
  Trash2,
  UploadCloud,
} from 'lucide-react';
import type { Category, Paper } from '../types';
import { ATTACHMENT_KINDS, formatBytes, formatShortDate } from '../types';

interface PaperListProps {
  papers: Paper[];
  categories: Category[];
  selectedPaperId: string | null;
  onSelectPaper: (id: string) => void;
  onOpenPaper: (paper: Paper) => void;
  onToggleRead: (paper: Paper) => void;
  onToggleStar: (paper: Paper) => void;
  onContextMenu: (e: React.MouseEvent, paper: Paper) => void;
  onImport: () => void;
}

export const PaperList: React.FC<PaperListProps> = ({
  papers,
  categories,
  selectedPaperId,
  onSelectPaper,
  onOpenPaper,
  onToggleRead,
  onToggleStar,
  onContextMenu,
  onImport,
}) => {
  const catMap = new Map(categories.map((c) => [c.id, c]));

  return (
    <section className="paper-list-island glass-panel">
      <div className="paper-list-header">
        <div style={{ textAlign: 'center' }}>已读</div>
        <div>文献名称（双击直接打开）</div>
        <div>作者 / 期刊</div>
        <div>年份</div>
        <div>附加文件</div>
        <div />
      </div>

      {papers.length === 0 ? (
        <div className="empty-state">
          <div className="empty-icon-bubble">
            <UploadCloud size={32} />
          </div>
          <div style={{ fontSize: 16, fontWeight: 600, color: 'var(--text-primary)', marginBottom: 6 }}>
            当前列表还没有文献
          </div>
          <div style={{ fontSize: 13, color: 'var(--text-tertiary)', maxWidth: 320, lineHeight: 1.6, marginBottom: 18 }}>
            直接将电脑里的 PDF、Word 或 PPT 文献拖入窗口，或点击下方按钮批量导入。导入后双击名称即可调用系统默认软件打开。
          </div>
          <button className="btn-primary" onClick={onImport}>
            <FilePlus2 size={16} />
            <span>立即导入文献</span>
          </button>
        </div>
      ) : (
        <div className="scroll-area" style={{ flex: 1 }}>
          {papers.map((paper) => {
            const cat = paper.category_id ? catMap.get(paper.category_id) : null;
            const hasTrans = paper.attachments.some((a) => a.kind === 'translation');
            const isSelected = paper.id === selectedPaperId;

            return (
              <div
                key={paper.id}
                className={`paper-row ${isSelected ? 'selected' : ''} ${paper.is_read ? 'is-read' : ''}`}
                onClick={() => onSelectPaper(paper.id)}
                onDoubleClick={() => onOpenPaper(paper)}
                onContextMenu={(e) => {
                  e.preventDefault();
                  onSelectPaper(paper.id);
                  onContextMenu(e, paper);
                }}
                title="双击用系统默认软件打开原文献"
              >
                <div
                  style={{ display: 'flex', justifyContent: 'center' }}
                  onClick={(e) => {
                    e.stopPropagation();
                    onToggleRead(paper);
                  }}
                >
                  <button
                    className={`read-check ${paper.is_read ? 'checked' : ''}`}
                    aria-label={paper.is_read ? '标记为未读' : '标记为已读'}
                    title={
                      paper.is_read
                        ? `已读 (${formatShortDate(paper.read_at)})，点击取消`
                        : '点击标记为已读'
                    }
                  >
                    <Check size={13} strokeWidth={3} />
                  </button>
                </div>

                <div className="paper-title-cell">
                  <div className="paper-title">{paper.title}</div>
                  <div className="paper-subline">
                    {cat && (
                      <span
                        style={{
                          display: 'inline-flex',
                          alignItems: 'center',
                          gap: 4,
                          color: cat.color,
                          fontWeight: 600,
                        }}
                      >
                        <span className="cat-dot" style={{ width: 6, height: 6, background: cat.color }} />
                        {cat.name}
                      </span>
                    )}
                    {paper.page_count ? <span>{paper.page_count} 页</span> : null}
                    <span>{formatBytes(paper.file_size)}</span>
                    {paper.storage_mode === 'linked' && <span>· 外部链接</span>}
                    {paper.is_read && paper.read_at && (
                      <span style={{ color: 'var(--success)' }}>
                        · 已读 {formatShortDate(paper.read_at)}
                      </span>
                    )}
                  </div>
                </div>

                <div className="paper-meta-cell" title={`${paper.authors}${paper.venue ? ' · ' + paper.venue : ''}`}>
                  {paper.authors || paper.venue || '—'}
                </div>

                <div className="paper-year-cell">{paper.year ?? '—'}</div>

                <div className="paper-att-cell">
                  {hasTrans && (
                    <span
                      className="att-badge"
                      style={{
                        color: ATTACHMENT_KINDS.translation.color,
                        background: ATTACHMENT_KINDS.translation.bg,
                      }}
                    >
                      译
                    </span>
                  )}
                  {paper.attachments.length > 0 ? (
                    <span
                      className="att-badge"
                      style={{
                        color: 'var(--text-secondary)',
                        background: 'var(--seg-track)',
                      }}
                    >
                      <Paperclip size={10} />
                      {paper.attachments.length}
                    </span>
                  ) : (
                    <span style={{ fontSize: 11.5, color: 'var(--text-tertiary)' }}>—</span>
                  )}
                </div>

                <div
                  style={{ display: 'flex', justifyContent: 'center' }}
                  onClick={(e) => {
                    e.stopPropagation();
                    onToggleStar(paper);
                  }}
                >
                  <button
                    className="btn-icon"
                    style={{ width: 28, height: 28, color: paper.is_starred ? '#f59e0b' : 'var(--text-tertiary)' }}
                    title={paper.is_starred ? '取消星标' : '加星标'}
                  >
                    <Star size={14} fill={paper.is_starred ? '#f59e0b' : 'none'} />
                  </button>
                </div>
              </div>
            );
          })}
        </div>
      )}
    </section>
  );
};

interface ContextMenuProps {
  x: number;
  y: number;
  paper: Paper;
  onClose: () => void;
  onOpen: () => void;
  onReveal: () => void;
  onToggleRead: () => void;
  onToggleStar: () => void;
  onAddAttachment: () => void;
  onDelete: () => void;
}

export const PaperContextMenu: React.FC<ContextMenuProps> = ({
  x,
  y,
  paper,
  onClose,
  onOpen,
  onReveal,
  onToggleRead,
  onToggleStar,
  onAddAttachment,
  onDelete,
}) => {
  const safeX = Math.min(x, window.innerWidth - 200);
  const safeY = Math.min(y, window.innerHeight - 260);

  return (
    <div
      className="context-menu glass-float"
      style={{ left: safeX, top: safeY }}
      onClick={(e) => e.stopPropagation()}
    >
      <button className="context-item" onClick={() => { onOpen(); onClose(); }}>
        <FolderOpen size={14} /> 打开原文献
      </button>
      <button className="context-item" onClick={() => { onAddAttachment(); onClose(); }}>
        <Paperclip size={14} /> 添加附件（翻译/PPT…）
      </button>
      <button className="context-item" onClick={() => { onReveal(); onClose(); }}>
        <FolderOpen size={14} /> 在文件夹中显示
      </button>
      <div className="context-divider" />
      <button className="context-item" onClick={() => { onToggleRead(); onClose(); }}>
        <Check size={14} /> {paper.is_read ? '标记为未读' : '标记为已读'}
      </button>
      <button className="context-item" onClick={() => { onToggleStar(); onClose(); }}>
        <Star size={14} /> {paper.is_starred ? '取消星标' : '设为星标'}
      </button>
      <div className="context-divider" />
      <button className="context-item danger" onClick={() => { onDelete(); onClose(); }}>
        <Trash2 size={14} /> 删除文献
      </button>
    </div>
  );
};
