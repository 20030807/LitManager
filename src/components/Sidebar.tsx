import React, { useState } from 'react';
import {
  BookOpen,
  CheckCircle2,
  Circle,
  FolderPlus,
  Languages,
  Paperclip,
  Pencil,
  Settings as SettingsIcon,
  Smartphone,
  Star,
  Trash2,
} from 'lucide-react';
import type { Category, Stats, ViewFilter } from '../types';
import { CATEGORY_COLORS } from '../types';

interface SidebarProps {
  stats: Stats;
  categories: Category[];
  view: ViewFilter;
  selectedCategoryId: string | null;
  onSelectView: (view: ViewFilter) => void;
  onSelectCategory: (id: string | null) => void;
  onCreateCategory: (name: string, color: string) => Promise<void>;
  onRenameCategory: (id: string, name: string) => Promise<void>;
  onDeleteCategory: (id: string) => Promise<void>;
  onOpenLanModal: () => void;
  onOpenSettings: () => void;
}

export const Sidebar: React.FC<SidebarProps> = ({
  stats,
  categories,
  view,
  selectedCategoryId,
  onSelectView,
  onSelectCategory,
  onCreateCategory,
  onRenameCategory,
  onDeleteCategory,
  onOpenLanModal,
  onOpenSettings,
}) => {
  const [addingCat, setAddingCat] = useState(false);
  const [newCatName, setNewCatName] = useState('');
  const [newCatColor, setNewCatColor] = useState(CATEGORY_COLORS[0]);

  const pct = stats.total > 0 ? Math.round((stats.read / stats.total) * 100) : 0;
  const r = 18;
  const circ = 2 * Math.PI * r;
  const dashOffset = circ * (1 - pct / 100);

  const handleAdd = async (e: React.FormEvent) => {
    e.preventDefault();
    const name = newCatName.trim();
    if (!name) return;
    await onCreateCategory(name, newCatColor);
    setNewCatName('');
    setAddingCat(false);
    setNewCatColor(CATEGORY_COLORS[(categories.length + 1) % CATEGORY_COLORS.length]);
  };

  const navItems: Array<{
    id: ViewFilter;
    label: string;
    icon: React.ReactNode;
    count: number;
  }> = [
    { id: 'all', label: '全部文献', icon: <BookOpen size={16} />, count: stats.total },
    { id: 'unread', label: '未读文献', icon: <Circle size={16} />, count: stats.unread },
    { id: 'read', label: '已读文献', icon: <CheckCircle2 size={16} />, count: stats.read },
    { id: 'translation', label: '含中文翻译', icon: <Languages size={16} />, count: stats.with_translation },
    { id: 'attachments', label: '含附件', icon: <Paperclip size={16} />, count: stats.with_attachments },
    { id: 'starred', label: '星标收藏', icon: <Star size={16} />, count: stats.starred },
  ];

  return (
    <aside className="sidebar glass-surface">
      <div className="brand-row">
        <img src="/icon-192.png" alt="LitManager" className="brand-icon" />
        <div>
          <div className="brand-title">LitManager</div>
          <div className="brand-sub">液态玻璃文献库</div>
        </div>
      </div>

      <div className="progress-card">
        <div className="progress-ring-wrap">
          <svg width="44" height="44" viewBox="0 0 44 44">
            <circle
              cx="22"
              cy="22"
              r={r}
              fill="none"
              stroke="rgba(100,116,139,0.18)"
              strokeWidth="4"
            />
            <circle
              cx="22"
              cy="22"
              r={r}
              fill="none"
              stroke="var(--success)"
              strokeWidth="4"
              strokeLinecap="round"
              strokeDasharray={circ}
              strokeDashoffset={dashOffset}
              transform="rotate(-90 22 22)"
              style={{ transition: 'stroke-dashoffset 0.5s cubic-bezier(0.34,1.3,0.64,1)' }}
            />
          </svg>
          <div className="progress-ring-text">{pct}%</div>
        </div>
        <div>
          <div className="progress-meta-title">阅读进度</div>
          <div className="progress-meta-sub">
            已读 {stats.read} / 共 {stats.total} 篇
          </div>
        </div>
      </div>

      <div className="scroll-area" style={{ flex: 1, minHeight: 0 }}>
        <div className="nav-section-label">快捷视图</div>
        <div style={{ display: 'flex', flexDirection: 'column', gap: 2 }}>
          {navItems.map((item) => (
            <button
              key={item.id}
              className={`nav-item ${view === item.id && !selectedCategoryId ? 'active' : ''}`}
              onClick={() => {
                onSelectCategory(null);
                onSelectView(item.id);
              }}
            >
              {item.icon}
              <span>{item.label}</span>
              <span className="nav-count">{item.count}</span>
            </button>
          ))}
        </div>

        <div className="nav-section-label" style={{ marginTop: 10 }}>
          <span>分类文件夹</span>
          <button
            className="btn-icon"
            style={{ width: 24, height: 24 }}
            title="新建分类"
            onClick={() => setAddingCat((v) => !v)}
          >
            <FolderPlus size={14} />
          </button>
        </div>

        {addingCat && (
          <form
            onSubmit={handleAdd}
            style={{
              padding: '8px',
              borderRadius: 12,
              background: 'var(--input-bg)',
              marginBottom: 6,
              display: 'flex',
              flexDirection: 'column',
              gap: 6,
            }}
          >
            <input
              autoFocus
              className="glass-input"
              style={{ padding: '5px 8px', fontSize: 12.5 }}
              placeholder="分类名称，如：小样本学习"
              value={newCatName}
              onChange={(e) => setNewCatName(e.target.value)}
            />
            <div style={{ display: 'flex', alignItems: 'center', justifyContent: 'space-between' }}>
              <div style={{ display: 'flex', gap: 4 }}>
                {CATEGORY_COLORS.slice(0, 6).map((c) => (
                  <button
                    key={c}
                    type="button"
                    onClick={() => setNewCatColor(c)}
                    style={{
                      width: 14,
                      height: 14,
                      borderRadius: '50%',
                      background: c,
                      outline: newCatColor === c ? '2px solid var(--text-primary)' : 'none',
                      outlineOffset: 1.5,
                    }}
                  />
                ))}
              </div>
              <div style={{ display: 'flex', gap: 4 }}>
                <button
                  type="button"
                  className="btn-glass"
                  style={{ padding: '3px 8px', fontSize: 11.5 }}
                  onClick={() => setAddingCat(false)}
                >
                  取消
                </button>
                <button
                  type="submit"
                  className="btn-primary"
                  style={{ padding: '3px 10px', fontSize: 11.5 }}
                >
                  添加
                </button>
              </div>
            </div>
          </form>
        )}

        <div style={{ display: 'flex', flexDirection: 'column', gap: 2 }}>
          {categories.map((cat) => (
            <div
              key={cat.id}
              className={`nav-item ${selectedCategoryId === cat.id ? 'active' : ''}`}
              role="button"
              tabIndex={0}
              onClick={() => onSelectCategory(selectedCategoryId === cat.id ? null : cat.id)}
              onKeyDown={(e) => {
                if (e.key === 'Enter') onSelectCategory(selectedCategoryId === cat.id ? null : cat.id);
              }}
            >
              <span className="cat-dot" style={{ background: cat.color }} />
              <span style={{ flex: 1, overflow: 'hidden', textOverflow: 'ellipsis', whiteSpace: 'nowrap' }}>
                {cat.name}
              </span>
              <span className="nav-count cat-count-hide">{cat.count}</span>
              <span className="cat-actions" onClick={(e) => e.stopPropagation()}>
                <button
                  className="btn-icon"
                  style={{ width: 22, height: 22 }}
                  title="重命名分类"
                  onClick={() => {
                    const next = window.prompt('输入新的分类名称：', cat.name);
                    if (next && next.trim() && next.trim() !== cat.name) {
                      onRenameCategory(cat.id, next.trim());
                    }
                  }}
                >
                  <Pencil size={12} />
                </button>
                <button
                  className="btn-icon btn-danger-ghost"
                  style={{ width: 22, height: 22 }}
                  title="删除分类"
                  onClick={() => {
                    if (window.confirm(`确定删除分类“${cat.name}”吗？（该分类下的文献不会被删除）`)) {
                      onDeleteCategory(cat.id);
                    }
                  }}
                >
                  <Trash2 size={12} />
                </button>
              </span>
            </div>
          ))}
        </div>
      </div>

      <div className="sidebar-footer">
        <button className="lan-trigger-btn" onClick={onOpenLanModal}>
          <Smartphone size={16} />
          <span>手机扫码连接</span>
        </button>
        <button className="nav-item" onClick={onOpenSettings}>
          <SettingsIcon size={16} />
          <span>偏好设置与主题</span>
        </button>
      </div>
    </aside>
  );
};
