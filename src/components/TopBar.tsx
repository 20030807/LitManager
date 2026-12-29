import React from 'react';
import { Moon, Plus, Search, Sun, X } from 'lucide-react';
import type { SortMode, ThemeId, ViewFilter } from '../types';

interface TopBarProps {
  view: ViewFilter;
  query: string;
  sort: SortMode;
  theme: ThemeId;
  importing: boolean;
  onImport: () => void;
  onChangeView: (v: ViewFilter) => void;
  onChangeQuery: (q: string) => void;
  onChangeSort: (s: SortMode) => void;
  onToggleDark: () => void;
}

export const TopBar: React.FC<TopBarProps> = ({
  view,
  query,
  sort,
  theme,
  importing,
  onImport,
  onChangeView,
  onChangeQuery,
  onChangeSort,
  onToggleDark,
}) => {
  const segIndex = view === 'unread' ? 1 : view === 'read' ? 2 : 0;

  return (
    <header className="topbar glass-surface">
      <button className="btn-primary" onClick={onImport} disabled={importing}>
        <Plus size={16} />
        <span>{importing ? '导入中…' : '导入文献'}</span>
      </button>

      <div className="segmented" role="tablist" aria-label="阅读状态筛选">
        <div
          className="segmented-thumb"
          style={{ transform: `translateX(${segIndex * 100}%)` }}
        />
        <button
          className={`segmented-btn ${view === 'all' || !['unread', 'read'].includes(view) ? 'active' : ''}`}
          onClick={() => onChangeView('all')}
        >
          全部
        </button>
        <button
          className={`segmented-btn ${view === 'unread' ? 'active' : ''}`}
          onClick={() => onChangeView('unread')}
        >
          未读
        </button>
        <button
          className={`segmented-btn ${view === 'read' ? 'active' : ''}`}
          onClick={() => onChangeView('read')}
        >
          已读
        </button>
      </div>

      <div className="search-wrap">
        <Search size={15} className="search-icon" />
        <input
          className="search-input"
          placeholder="搜索标题、作者、年份、标签或附件…"
          value={query}
          onChange={(e) => onChangeQuery(e.target.value)}
        />
        {query && (
          <button
            className="search-clear"
            onClick={() => onChangeQuery('')}
            title="清空搜索"
          >
            <X size={14} />
          </button>
        )}
      </div>

      <select
        className="sort-select"
        value={sort}
        onChange={(e) => onChangeSort(e.target.value as SortMode)}
        title="排序方式"
      >
        <option value="created_desc">最新导入</option>
        <option value="unread_first">未读优先</option>
        <option value="year_desc">年份降序</option>
        <option value="year_asc">年份升序</option>
        <option value="title">标题 A-Z</option>
        <option value="updated">最近更新</option>
      </select>

      <button
        className="btn-icon"
        onClick={onToggleDark}
        title={theme === 'aurora-night' ? '切换到晴空冰蓝浅色' : '切换到极光深夜深色'}
      >
        {theme === 'aurora-night' ? <Sun size={17} /> : <Moon size={17} />}
      </button>
    </header>
  );
};
