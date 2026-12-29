import React, { useRef, useState } from 'react';
import {
  BookOpen,
  Check,
  Circle,
  Download,
  ExternalLink,
  Folder,
  Palette,
  Paperclip,
  Plus,
  Search,
  Star,
  Upload,
  X,
} from 'lucide-react';
import {
  getAttachmentFileUrl,
  getPaperFileUrl,
  importAttachmentsByFiles,
  importPapersByFiles,
} from '../api';
import type { Category, Paper, Stats, ThemeId, ViewFilter } from '../types';
import { ATTACHMENT_KINDS, formatBytes, formatShortDate, THEMES } from '../types';

interface MobileViewProps {
  papers: Paper[];
  categories: Category[];
  stats: Stats;
  view: ViewFilter;
  selectedCategoryId: string | null;
  query: string;
  theme: ThemeId;
  onSelectView: (v: ViewFilter) => void;
  onSelectCategory: (id: string | null) => void;
  onChangeQuery: (q: string) => void;
  onToggleRead: (paper: Paper) => void;
  onToggleStar: (paper: Paper) => void;
  onUpdatePaper: (id: string, payload: Partial<{ note: string; is_read: boolean; is_starred: boolean; category_id: string | null }>) => Promise<void>;
  onChangeTheme: (t: ThemeId) => void;
  onRefresh: () => Promise<void>;
  onToast: (msg: string) => void;
}

export const MobileView: React.FC<MobileViewProps> = ({
  papers,
  categories,
  stats,
  view,
  selectedCategoryId,
  query,
  theme,
  onSelectView,
  onSelectCategory,
  onChangeQuery,
  onToggleRead,
  onToggleStar,
  onUpdatePaper,
  onChangeTheme,
  onRefresh,
  onToast,
}) => {
  const [activePaperId, setActivePaperId] = useState<string | null>(null);
  const [sheetMode, setSheetMode] = useState<'none' | 'paper' | 'cats' | 'theme'>('none');
  const [noteDraft, setNoteDraft] = useState('');
  const [uploading, setUploading] = useState(false);

  const paperFileInputRef = useRef<HTMLInputElement>(null);
  const attFileInputRef = useRef<HTMLInputElement>(null);

  const activePaper = papers.find((p) => p.id === activePaperId) || null;

  const openPaperSheet = (p: Paper) => {
    setActivePaperId(p.id);
    setNoteDraft(p.note);
    setSheetMode('paper');
  };

  const handleUploadPaper = async (files: FileList | null) => {
    if (!files || files.length === 0) return;
    setUploading(true);
    try {
      const res = await importPapersByFiles(files, selectedCategoryId);
      onToast(`已上传 ${res.created.length} 篇文献`);
      await onRefresh();
    } catch (e) {
      onToast(e instanceof Error ? e.message : '上传失败');
    } finally {
      setUploading(false);
    }
  };

  const handleUploadAttachment = async (files: FileList | null) => {
    if (!files || files.length === 0 || !activePaper) return;
    setUploading(true);
    try {
      const res = await importAttachmentsByFiles(activePaper.id, files, 'auto');
      onToast(`已添加 ${res.created.length} 个附件`);
      await onRefresh();
    } catch (e) {
      onToast(e instanceof Error ? e.message : '上传附件失败');
    } finally {
      setUploading(false);
    }
  };

  return (
    <div className="mobile-shell">
      <input
        ref={paperFileInputRef}
        type="file"
        multiple
        style={{ display: 'none' }}
        onChange={(e) => {
          handleUploadPaper(e.target.files);
          e.target.value = '';
        }}
      />
      <input
        ref={attFileInputRef}
        type="file"
        multiple
        style={{ display: 'none' }}
        onChange={(e) => {
          handleUploadAttachment(e.target.files);
          e.target.value = '';
        }}
      />

      <header className="mobile-topbar glass-surface">
        <div className="mobile-title-row">
          <div style={{ display: 'flex', alignItems: 'center', gap: 9 }}>
            <img src="/icon-192.png" alt="" style={{ width: 28, height: 28, borderRadius: 8 }} />
            <div>
              <div style={{ fontSize: 16, fontWeight: 700, letterSpacing: '-0.02em' }}>LitManager</div>
              <div style={{ fontSize: 11, color: 'var(--text-tertiary)' }}>
                已读 {stats.read} / {stats.total} 篇
              </div>
            </div>
          </div>
          <button
            className="btn-primary"
            style={{ padding: '6px 12px', fontSize: 12.5 }}
            disabled={uploading}
            onClick={() => paperFileInputRef.current?.click()}
          >
            <Plus size={14} />
            <span>{uploading ? '上传中' : '导入'}</span>
          </button>
        </div>

        <div className="search-wrap">
          <Search size={15} className="search-icon" />
          <input
            className="search-input"
            placeholder="搜索文献或中文翻译…"
            value={query}
            onChange={(e) => onChangeQuery(e.target.value)}
          />
          {query && (
            <button className="search-clear" onClick={() => onChangeQuery('')}>
              <X size={14} />
            </button>
          )}
        </div>

        <div className="mobile-chips">
          {[
            { id: 'all' as ViewFilter, label: `全部 ${stats.total}` },
            { id: 'unread' as ViewFilter, label: `未读 ${stats.unread}` },
            { id: 'read' as ViewFilter, label: `已读 ${stats.read}` },
            { id: 'translation' as ViewFilter, label: `含翻译 ${stats.with_translation}` },
            { id: 'starred' as ViewFilter, label: `星标 ${stats.starred}` },
          ].map((c) => (
            <button
              key={c.id}
              className={`mobile-chip ${view === c.id && !selectedCategoryId ? 'active' : ''}`}
              onClick={() => {
                onSelectCategory(null);
                onSelectView(c.id);
              }}
            >
              {c.label}
            </button>
          ))}
        </div>
      </header>

      <main className="mobile-list scroll-area">
        {papers.length === 0 ? (
          <div className="empty-state">
            <div className="empty-icon-bubble">
              <BookOpen size={28} />
            </div>
            <div style={{ fontSize: 15, fontWeight: 600 }}>暂无文献</div>
            <div style={{ fontSize: 12.5, color: 'var(--text-tertiary)', marginTop: 6 }}>
              可在电脑端导入，或点击右上角从手机上传
            </div>
          </div>
        ) : (
          papers.map((paper) => (
            <div
              key={paper.id}
              className={`mobile-card glass-panel ${paper.is_read ? 'is-read' : ''}`}
            >
              <div className="mobile-card-top">
                <button
                  className={`read-check ${paper.is_read ? 'checked' : ''}`}
                  style={{ width: 24, height: 24, marginTop: 2 }}
                  onClick={() => onToggleRead(paper)}
                  aria-label="切换已读状态"
                >
                  <Check size={14} strokeWidth={3} />
                </button>
                <div style={{ flex: 1, minWidth: 0 }} onClick={() => openPaperSheet(paper)}>
                  <div className="mobile-card-title">{paper.title}</div>
                  <div className="mobile-card-meta">
                    {[
                      paper.authors || null,
                      paper.year ? String(paper.year) : null,
                      paper.page_count ? `${paper.page_count}页` : null,
                    ]
                      .filter(Boolean)
                      .join(' · ') || formatBytes(paper.file_size)}
                  </div>
                </div>
                <button
                  className="btn-icon"
                  style={{ width: 30, height: 30, color: paper.is_starred ? '#f59e0b' : 'var(--text-tertiary)' }}
                  onClick={() => onToggleStar(paper)}
                >
                  <Star size={16} fill={paper.is_starred ? '#f59e0b' : 'none'} />
                </button>
              </div>

              <div className="mobile-card-att-row">
                <a
                  href={getPaperFileUrl(paper.id)}
                  target="_blank"
                  rel="noreferrer"
                  className="mobile-att-link"
                  style={{ background: 'var(--accent-soft)', color: 'var(--accent)' }}
                >
                  <ExternalLink size={12} />
                  <span>打开原文</span>
                </a>
                {paper.attachments.map((att) => {
                  const km = ATTACHMENT_KINDS[att.kind] || ATTACHMENT_KINDS.other;
                  return (
                    <a
                      key={att.id}
                      href={getAttachmentFileUrl(att.id)}
                      target="_blank"
                      rel="noreferrer"
                      className="mobile-att-link"
                      style={{ background: km.bg, color: km.color }}
                    >
                      <Paperclip size={11} />
                      <span>{att.kind === 'translation' ? '中文翻译' : att.name.slice(0, 10)}</span>
                    </a>
                  );
                })}
                <button
                  className="mobile-att-link"
                  style={{ background: 'var(--seg-track)', color: 'var(--text-secondary)' }}
                  onClick={() => openPaperSheet(paper)}
                >
                  详情 / 附件
                </button>
              </div>
            </div>
          ))
        )}
      </main>

      {/* Glowing Liquid Glass Floating '+' Action Button (Concept Match) */}
      <button
        aria-label="导入文献"
        disabled={uploading}
        onClick={() => paperFileInputRef.current?.click()}
        className="glass-float"
        style={{
          position: 'fixed',
          right: 20,
          bottom: 'calc(max(14px, env(safe-area-inset-bottom)) + 74px)',
          zIndex: 32,
          width: 52,
          height: 52,
          borderRadius: '50%',
          display: 'flex',
          alignItems: 'center',
          justifyContent: 'center',
          color: 'var(--text-primary)',
          boxShadow:
            '0 10px 28px rgba(10, 5, 28, 0.36), inset 0 1px 0 rgba(255, 255, 255, 0.72), 0 0 18px rgba(255, 255, 255, 0.16)',
        }}
      >
        <Plus size={24} strokeWidth={2.2} />
      </button>

      {/* iOS 26 Floating Liquid Capsule Bottom Navigation */}
      <nav className="mobile-bottom-nav glass-float">
        <button
          className={`mobile-nav-btn ${view === 'all' && !selectedCategoryId && sheetMode === 'none' ? 'active' : ''}`}
          onClick={() => {
            setSheetMode('none');
            onSelectCategory(null);
            onSelectView('all');
          }}
        >
          <BookOpen size={19} />
          <span>全部</span>
        </button>
        <button
          className={`mobile-nav-btn ${view === 'unread' && !selectedCategoryId && sheetMode === 'none' ? 'active' : ''}`}
          onClick={() => {
            setSheetMode('none');
            onSelectCategory(null);
            onSelectView('unread');
          }}
        >
          <Circle size={19} />
          <span>未读</span>
        </button>
        <button
          className={`mobile-nav-btn ${sheetMode === 'cats' || selectedCategoryId ? 'active' : ''}`}
          onClick={() => setSheetMode(sheetMode === 'cats' ? 'none' : 'cats')}
        >
          <Folder size={19} />
          <span>分类</span>
        </button>
        <button
          className={`mobile-nav-btn ${sheetMode === 'theme' ? 'active' : ''}`}
          onClick={() => setSheetMode(sheetMode === 'theme' ? 'none' : 'theme')}
        >
          <Palette size={19} />
          <span>外观</span>
        </button>
      </nav>

      {/* Paper Detail Bottom Sheet */}
      {sheetMode === 'paper' && activePaper && (
        <div className="sheet-backdrop" onClick={() => setSheetMode('none')}>
          <div className="sheet-panel glass-float" onClick={(e) => e.stopPropagation()}>
            <div className="sheet-handle" />
            <div className="scroll-area" style={{ display: 'flex', flexDirection: 'column', gap: 14 }}>
              <div>
                <div style={{ fontSize: 16, fontWeight: 700, lineHeight: 1.4 }}>
                  {activePaper.title}
                </div>
                <div style={{ fontSize: 12, color: 'var(--text-tertiary)', marginTop: 4 }}>
                  {[activePaper.authors, activePaper.venue, activePaper.year].filter(Boolean).join(' · ')}
                  {activePaper.is_read && activePaper.read_at
                    ? ` · 已读于 ${formatShortDate(activePaper.read_at)}`
                    : ''}
                </div>
              </div>

              <div style={{ display: 'flex', gap: 8 }}>
                <a
                  href={getPaperFileUrl(activePaper.id)}
                  target="_blank"
                  rel="noreferrer"
                  className="btn-primary"
                  style={{ flex: 1, textDecoration: 'none' }}
                >
                  <ExternalLink size={15} />
                  <span>在线阅读原文</span>
                </a>
                <a
                  href={getPaperFileUrl(activePaper.id, true)}
                  className="btn-glass"
                  style={{ textDecoration: 'none' }}
                >
                  <Download size={15} />
                </a>
                <button
                  className="btn-glass"
                  style={{
                    color: activePaper.is_read ? 'var(--success)' : undefined,
                    background: activePaper.is_read ? 'var(--success-soft)' : undefined,
                  }}
                  onClick={() => onToggleRead(activePaper)}
                >
                  <Check size={15} />
                  <span>{activePaper.is_read ? '已读' : '标已读'}</span>
                </button>
              </div>

              <div className="attachments-box">
                <div className="attachments-box-head">
                  <span style={{ fontSize: 13, fontWeight: 700 }}>
                    附加文件 ({activePaper.attachments.length})
                  </span>
                  <button
                    className="btn-glass"
                    style={{ padding: '4px 10px', fontSize: 12 }}
                    disabled={uploading}
                    onClick={() => attFileInputRef.current?.click()}
                  >
                    <Upload size={13} />
                    <span>{uploading ? '上传中' : '上传附件'}</span>
                  </button>
                </div>
                {activePaper.attachments.length === 0 ? (
                  <div style={{ fontSize: 12, color: 'var(--text-tertiary)', textAlign: 'center', padding: 10 }}>
                    暂无附加文件，可上传中文翻译或笔记
                  </div>
                ) : (
                  activePaper.attachments.map((att) => {
                    const km = ATTACHMENT_KINDS[att.kind] || ATTACHMENT_KINDS.other;
                    return (
                      <div key={att.id} className="att-item">
                        <div className="att-item-info">
                          <div className="att-item-name">{att.name}</div>
                          <div className="att-item-meta">
                            <span
                              className="att-badge"
                              style={{ color: km.color, background: km.bg }}
                            >
                              {km.label}
                            </span>
                            <span>{formatBytes(att.file_size)}</span>
                          </div>
                        </div>
                        <a
                          href={getAttachmentFileUrl(att.id)}
                          target="_blank"
                          rel="noreferrer"
                          className="btn-glass"
                          style={{ padding: '4px 10px', fontSize: 12, textDecoration: 'none' }}
                        >
                          打开
                        </a>
                      </div>
                    );
                  })
                )}
              </div>

              <div>
                <label className="field-label">阅读笔记</label>
                <textarea
                  className="glass-textarea"
                  placeholder="随时在手机上补充阅读要点…"
                  value={noteDraft}
                  onChange={(e) => setNoteDraft(e.target.value)}
                  onBlur={() => {
                    if (noteDraft !== activePaper.note) {
                      onUpdatePaper(activePaper.id, { note: noteDraft });
                      onToast('笔记已同步到电脑');
                    }
                  }}
                />
              </div>
            </div>
          </div>
        </div>
      )}

      {/* Categories Sheet */}
      {sheetMode === 'cats' && (
        <div className="sheet-backdrop" onClick={() => setSheetMode('none')}>
          <div className="sheet-panel glass-float" onClick={(e) => e.stopPropagation()}>
            <div className="sheet-handle" />
            <div style={{ fontSize: 16, fontWeight: 700, marginBottom: 12 }}>分类文件夹</div>
            <div style={{ display: 'flex', flexDirection: 'column', gap: 6 }}>
              <button
                className={`nav-item ${!selectedCategoryId ? 'active' : ''}`}
                onClick={() => {
                  onSelectCategory(null);
                  setSheetMode('none');
                }}
              >
                <BookOpen size={16} />
                <span>全部分类</span>
                <span className="nav-count">{stats.total}</span>
              </button>
              {categories.map((cat) => (
                <button
                  key={cat.id}
                  className={`nav-item ${selectedCategoryId === cat.id ? 'active' : ''}`}
                  onClick={() => {
                    onSelectCategory(cat.id);
                    setSheetMode('none');
                  }}
                >
                  <span className="cat-dot" style={{ background: cat.color }} />
                  <span>{cat.name}</span>
                  <span className="nav-count">{cat.count}</span>
                </button>
              ))}
            </div>
          </div>
        </div>
      )}

      {/* Theme Sheet */}
      {sheetMode === 'theme' && (
        <div className="sheet-backdrop" onClick={() => setSheetMode('none')}>
          <div className="sheet-panel glass-float" onClick={(e) => e.stopPropagation()}>
            <div className="sheet-handle" />
            <div style={{ fontSize: 16, fontWeight: 700, marginBottom: 12 }}>液态玻璃外观</div>
            <div className="theme-grid">
              {THEMES.map((t) => (
                <button
                  key={t.id}
                  className={`theme-card ${theme === t.id ? 'active' : ''}`}
                  onClick={() => {
                    onChangeTheme(t.id);
                    setSheetMode('none');
                  }}
                >
                  <div className="theme-swatch" style={{ background: t.swatch }} />
                  <div style={{ fontSize: 13, fontWeight: 600 }}>{t.name}</div>
                  <div style={{ fontSize: 11, color: 'var(--text-tertiary)' }}>{t.desc}</div>
                </button>
              ))}
            </div>
          </div>
        </div>
      )}
    </div>
  );
};
