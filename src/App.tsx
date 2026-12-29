import React, { useCallback, useEffect, useRef, useState } from 'react';
import { getCurrentWebview } from '@tauri-apps/api/webview';
import { open as openFileDialog } from '@tauri-apps/plugin-dialog';
import { CheckCircle2, UploadCloud } from 'lucide-react';
import {
  ApiError,
  createCategory,
  deleteAttachment,
  deleteCategory,
  deletePaper,
  fetchBootstrap,
  fetchPapers,
  getAttachmentFileUrl,
  getPaperFileUrl,
  importAttachmentsByFiles,
  importAttachmentsByPaths,
  importPapersByFiles,
  importPapersByPaths,
  isTauriEnv,
  openAttachmentLocal,
  openPaperLocal,
  revealAttachmentLocal,
  revealPaperLocal,
  subscribeEvents,
  updateAttachment,
  updateCategory,
  updatePaper,
  updateSettings,
} from './api';
import { DetailPanel } from './components/DetailPanel';
import { LanQrModal } from './components/LanQrModal';
import { MobileView } from './components/MobileView';
import { PaperContextMenu, PaperList } from './components/PaperList';
import { PinGate } from './components/PinGate';
import { SettingsModal } from './components/SettingsModal';
import { Sidebar } from './components/Sidebar';
import { TopBar } from './components/TopBar';
import type {
  Attachment,
  AttachmentKind,
  Category,
  Paper,
  Settings,
  SortMode,
  Stats,
  ThemeId,
  ViewFilter,
} from './types';

const DEFAULT_STATS: Stats = {
  total: 0,
  unread: 0,
  read: 0,
  starred: 0,
  with_attachments: 0,
  with_translation: 0,
};

const DEFAULT_SETTINGS: Settings = {
  storage_mode: 'managed',
  lan_enabled: true,
  lan_port: 17890,
  lan_pin_enabled: false,
  lan_pin: '',
  theme: 'apple-light',
  preferred_ip: '',
};

export default function App() {
  const [papers, setPapers] = useState<Paper[]>([]);
  const [categories, setCategories] = useState<Category[]>([]);
  const [stats, setStats] = useState<Stats>(DEFAULT_STATS);
  const [settings, setSettings] = useState<Settings>(DEFAULT_SETTINGS);
  const [dataDir, setDataDir] = useState('');
  const [isLocal, setIsLocal] = useState(isTauriEnv());

  const [view, setView] = useState<ViewFilter>('all');
  const [selectedCategoryId, setSelectedCategoryId] = useState<string | null>(null);
  const [query, setQuery] = useState('');
  const [sort, setSort] = useState<SortMode>('created_desc');
  const [selectedPaperId, setSelectedPaperId] = useState<string | null>(null);

  const [loading, setLoading] = useState(true);
  const [importing, setImporting] = useState(false);
  const [pinNeeded, setPinNeeded] = useState(false);
  const [lanModalOpen, setLanModalOpen] = useState(false);
  const [settingsOpen, setSettingsOpen] = useState(false);
  const [toastMsg, setToastMsg] = useState<string | null>(null);

  const [dragActive, setDragActive] = useState(false);
  const [attDragActive, setAttDragActive] = useState(false);
  const [ctxMenu, setCtxMenu] = useState<{ x: number; y: number; paper: Paper } | null>(null);
  const [isMobile, setIsMobile] = useState(
    typeof window !== 'undefined' ? window.innerWidth < 900 : false
  );

  const attBoxRef = useRef<HTMLDivElement>(null);
  const webPaperInputRef = useRef<HTMLInputElement>(null);
  const selectedPaperIdRef = useRef<string | null>(null);
  const selectedCategoryIdRef = useRef<string | null>(null);

  selectedPaperIdRef.current = selectedPaperId;
  selectedCategoryIdRef.current = selectedCategoryId;

  const toastTimer = useRef<number | null>(null);
  const showToast = useCallback((msg: string) => {
    setToastMsg(msg);
    if (toastTimer.current) window.clearTimeout(toastTimer.current);
    toastTimer.current = window.setTimeout(() => setToastMsg(null), 2600);
  }, []);

  useEffect(() => {
    const onResize = () => setIsMobile(window.innerWidth < 900);
    window.addEventListener('resize', onResize);
    return () => window.removeEventListener('resize', onResize);
  }, []);

  useEffect(() => {
    document.body.dataset.theme = settings.theme || 'ice-sky';
    const metaTheme = document.querySelector('meta[name="theme-color"]');
    if (metaTheme) {
      metaTheme.setAttribute(
        'content',
        settings.theme === 'apple-light'
          ? '#f5f5f7'
          : settings.theme === 'neon-sunset'
          ? '#1b1434'
          : settings.theme === 'aurora-night'
          ? '#070d1b'
          : settings.theme === 'warm-mist'
          ? '#f8f4ee'
          : '#eef4fc'
      );
    }
  }, [settings.theme]);

  const loadBootstrap = useCallback(async () => {
    try {
      const data = await fetchBootstrap();
      setPapers(data.papers);
      setCategories(data.categories);
      setStats(data.stats);
      setSettings(data.settings);
      setIsLocal(data.is_local);
      setDataDir(data.data_dir || '');
      setPinNeeded(false);
      if (data.papers.length > 0 && !selectedPaperIdRef.current) {
        setSelectedPaperId(data.papers[0].id);
      }
    } catch (err) {
      if (err instanceof ApiError && err.status === 401) {
        setPinNeeded(true);
      } else {
        showToast(err instanceof Error ? err.message : '连接服务失败');
      }
    } finally {
      setLoading(false);
    }
  }, [showToast]);

  const refreshList = useCallback(async () => {
    try {
      const data = await fetchPapers({
        view,
        category_id: selectedCategoryId,
        q: query,
        sort,
      });
      setPapers(data.papers);
      if (data.stats) setStats(data.stats);
      if (data.categories) setCategories(data.categories);
    } catch (err) {
      if (err instanceof ApiError && err.status === 401) {
        setPinNeeded(true);
      }
    }
  }, [view, selectedCategoryId, query, sort]);

  useEffect(() => {
    loadBootstrap();
  }, [loadBootstrap]);

  // Refetch filtered list when filter/query/sort changes
  useEffect(() => {
    if (loading || pinNeeded) return;
    const t = window.setTimeout(() => {
      refreshList();
    }, query ? 160 : 0);
    return () => window.clearTimeout(t);
  }, [view, selectedCategoryId, query, sort, loading, pinNeeded, refreshList]);

  // Real-time SSE sync between PC and Android phone
  useEffect(() => {
    if (pinNeeded) return;
    return subscribeEvents((type) => {
      if (type === 'papers_changed' || type === 'categories_changed') {
        refreshList();
      } else if (type === 'settings_changed') {
        loadBootstrap();
      }
    });
  }, [pinNeeded, refreshList, loadBootstrap]);

  // Close context menu on any click
  useEffect(() => {
    const close = () => setCtxMenu(null);
    window.addEventListener('click', close);
    return () => window.removeEventListener('click', close);
  }, []);

  // Desktop native Tauri drag-drop (supports dropping straight into attachment box!)
  useEffect(() => {
    if (!isTauriEnv()) return;
    let unlisten: (() => void) | null = null;

    const isInsideAttBox = (pos?: { x: number; y: number }) => {
      if (!pos || !attBoxRef.current || !selectedPaperIdRef.current) return false;
      const rect = attBoxRef.current.getBoundingClientRect();
      const dpr = window.devicePixelRatio || 1;
      const lx = pos.x / dpr;
      const ly = pos.y / dpr;
      return (
        (lx >= rect.left && lx <= rect.right && ly >= rect.top && ly <= rect.bottom) ||
        (pos.x >= rect.left && pos.x <= rect.right && pos.y >= rect.top && pos.y <= rect.bottom)
      );
    };

    getCurrentWebview()
      .onDragDropEvent(async (event) => {
        const p = event.payload;
        if (p.type === 'enter' || p.type === 'over') {
          const onAtt = isInsideAttBox(p.position);
          setAttDragActive(onAtt);
          setDragActive(!onAtt);
        } else if (p.type === 'leave') {
          setDragActive(false);
          setAttDragActive(false);
        } else if (p.type === 'drop') {
          const onAtt = isInsideAttBox(p.position);
          setDragActive(false);
          setAttDragActive(false);
          const paths = p.paths || [];
          if (paths.length === 0) return;

          setImporting(true);
          try {
            if (onAtt && selectedPaperIdRef.current) {
              const res = await importAttachmentsByPaths(selectedPaperIdRef.current, paths, 'auto');
              showToast(`已附加 ${res.created.length} 个文件`);
            } else {
              const res = await importPapersByPaths(paths, selectedCategoryIdRef.current);
              showToast(`已导入 ${res.created.length} 篇文献`);
              if (res.created.length > 0) {
                setSelectedPaperId(res.created[0].id);
              }
            }
            await refreshList();
          } catch (err) {
            showToast(err instanceof Error ? err.message : '导入失败');
          } finally {
            setImporting(false);
          }
        }
      })
      .then((fn) => {
        unlisten = fn;
      })
      .catch(() => {
        // ignore if unavailable
      });

    return () => {
      if (unlisten) unlisten();
    };
  }, [refreshList, showToast]);

  const handleImportPapers = async () => {
    if (isTauriEnv()) {
      const selected = await openFileDialog({
        multiple: true,
        title: '选择要导入的文献文件',
        filters: [
          {
            name: '文献与文档',
            extensions: ['pdf', 'docx', 'doc', 'pptx', 'ppt', 'md', 'txt', 'caj', 'epub'],
          },
          { name: '所有文件', extensions: ['*'] },
        ],
      });
      if (!selected) return;
      const paths = Array.isArray(selected) ? selected : [selected];
      setImporting(true);
      try {
        const res = await importPapersByPaths(paths, selectedCategoryId);
        if (res.created.length > 0) {
          setSelectedPaperId(res.created[0].id);
          showToast(`成功导入 ${res.created.length} 篇文献`);
        }
        if (res.errors.length > 0) {
          showToast(res.errors[0]);
        }
        await refreshList();
      } catch (err) {
        showToast(err instanceof Error ? err.message : '导入失败');
      } finally {
        setImporting(false);
      }
    } else {
      webPaperInputRef.current?.click();
    }
  };

  const handleAddAttachment = async (paperId: string) => {
    if (isTauriEnv()) {
      const selected = await openFileDialog({
        multiple: true,
        title: '选择附加文件（如中文翻译、汇报 PPT、笔记等）',
      });
      if (!selected) return;
      const paths = Array.isArray(selected) ? selected : [selected];
      try {
        const res = await importAttachmentsByPaths(paperId, paths, 'auto');
        showToast(`已添加 ${res.created.length} 个附件`);
        await refreshList();
      } catch (err) {
        showToast(err instanceof Error ? err.message : '添加附件失败');
      }
    } else {
      const inp = document.createElement('input');
      inp.type = 'file';
      inp.multiple = true;
      inp.onchange = async () => {
        if (!inp.files?.length) return;
        try {
          const res = await importAttachmentsByFiles(paperId, inp.files, 'auto');
          showToast(`已添加 ${res.created.length} 个附件`);
          await refreshList();
        } catch (err) {
          showToast(err instanceof Error ? err.message : '上传附件失败');
        }
      };
      inp.click();
    }
  };

  const handleOpenPaper = async (paper: Paper) => {
    if (isLocal) {
      try {
        await openPaperLocal(paper.id);
      } catch (err) {
        showToast(err instanceof Error ? err.message : '无法打开文件');
      }
    } else {
      window.open(getPaperFileUrl(paper.id), '_blank');
    }
  };

  const handleRevealPaper = async (paper: Paper) => {
    try {
      await revealPaperLocal(paper.id);
    } catch (err) {
      showToast(err instanceof Error ? err.message : '无法打开所在目录');
    }
  };

  const handleOpenAttachment = async (att: Attachment) => {
    if (isLocal) {
      try {
        await openAttachmentLocal(att.id);
      } catch (err) {
        showToast(err instanceof Error ? err.message : '无法打开附件');
      }
    } else {
      window.open(getAttachmentFileUrl(att.id), '_blank');
    }
  };

  const handleRevealAttachment = async (att: Attachment) => {
    try {
      await revealAttachmentLocal(att.id);
    } catch (err) {
      showToast(err instanceof Error ? err.message : '无法打开附件目录');
    }
  };

  const handleUpdatePaper = async (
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
  ) => {
    try {
      await updatePaper(id, payload);
      await refreshList();
    } catch (err) {
      showToast(err instanceof Error ? err.message : '保存失败');
    }
  };

  const handleDeletePaper = async (paper: Paper) => {
    const ok = window.confirm(
      `确定删除文献“${paper.title}”及其所有附件记录吗？${
        paper.storage_mode === 'managed' ? '\n（软件库内的复制副本将一并清理）' : '\n（不会删除你电脑上的原文件）'
      }`
    );
    if (!ok) return;
    try {
      await deletePaper(paper.id);
      if (selectedPaperId === paper.id) setSelectedPaperId(null);
      showToast('已删除文献');
      await refreshList();
    } catch (err) {
      showToast(err instanceof Error ? err.message : '删除失败');
    }
  };

  const handleDeleteAttachment = async (att: Attachment) => {
    if (!window.confirm(`确定移除附件“${att.name}”吗？`)) return;
    try {
      await deleteAttachment(att.id);
      showToast('已移除附件');
      await refreshList();
    } catch (err) {
      showToast(err instanceof Error ? err.message : '移除附件失败');
    }
  };

  const handleUpdateAttachment = async (
    id: string,
    payload: Partial<{ name: string; kind: AttachmentKind }>
  ) => {
    try {
      await updateAttachment(id, payload);
      await refreshList();
    } catch (err) {
      showToast(err instanceof Error ? err.message : '更新附件失败');
    }
  };

  const handleUpdateSettings = async (payload: Partial<Settings>) => {
    try {
      const updated = await updateSettings(payload);
      setSettings(updated);
    } catch (err) {
      showToast(err instanceof Error ? err.message : '保存设置失败');
    }
  };

  const handleChangeTheme = (theme: ThemeId) => {
    setSettings((prev) => ({ ...prev, theme }));
    handleUpdateSettings({ theme });
  };

  const selectedPaper = papers.find((p) => p.id === selectedPaperId) || null;

  if (pinNeeded) {
    return (
      <>
        <div className="liquid-wallpaper">
          <div className="orb orb-1" />
          <div className="orb orb-2" />
          <div className="orb orb-3" />
          <div className="orb orb-4" />
        </div>
        <PinGate onSuccess={() => loadBootstrap()} />
      </>
    );
  }

  return (
    <>
      {/* Ambient Liquid Wallpaper */}
      <div className="liquid-wallpaper">
        <div className="orb orb-1" />
        <div className="orb orb-2" />
        <div className="orb orb-3" />
        <div className="orb orb-4" />
      </div>

      {/* Hidden web file input fallback */}
      <input
        ref={webPaperInputRef}
        type="file"
        multiple
        style={{ display: 'none' }}
        onChange={async (e) => {
          if (!e.target.files?.length) return;
          setImporting(true);
          try {
            const res = await importPapersByFiles(e.target.files, selectedCategoryId);
            showToast(`已导入 ${res.created.length} 篇文献`);
            await refreshList();
          } catch (err) {
            showToast(err instanceof Error ? err.message : '导入失败');
          } finally {
            setImporting(false);
            e.target.value = '';
          }
        }}
      />

      {isMobile ? (
        <MobileView
          papers={papers}
          categories={categories}
          stats={stats}
          view={view}
          selectedCategoryId={selectedCategoryId}
          query={query}
          theme={settings.theme}
          onSelectView={setView}
          onSelectCategory={setSelectedCategoryId}
          onChangeQuery={setQuery}
          onToggleRead={(p) => handleUpdatePaper(p.id, { is_read: !p.is_read })}
          onToggleStar={(p) => handleUpdatePaper(p.id, { is_starred: !p.is_starred })}
          onUpdatePaper={handleUpdatePaper}
          onChangeTheme={handleChangeTheme}
          onRefresh={refreshList}
          onToast={showToast}
        />
      ) : (
        <div className="desktop-shell">
          <Sidebar
            stats={stats}
            categories={categories}
            view={view}
            selectedCategoryId={selectedCategoryId}
            onSelectView={setView}
            onSelectCategory={setSelectedCategoryId}
            onCreateCategory={async (name, color) => {
              await createCategory(name, color);
              await refreshList();
              showToast(`已创建分类“${name}”`);
            }}
            onRenameCategory={async (id, name) => {
              await updateCategory(id, { name });
              await refreshList();
            }}
            onDeleteCategory={async (id) => {
              await deleteCategory(id);
              if (selectedCategoryId === id) setSelectedCategoryId(null);
              await refreshList();
            }}
            onOpenLanModal={() => setLanModalOpen(true)}
            onOpenSettings={() => setSettingsOpen(true)}
          />

          <div className="center-col">
            <TopBar
              view={view}
              query={query}
              sort={sort}
              theme={settings.theme}
              importing={importing}
              onImport={handleImportPapers}
              onChangeView={setView}
              onChangeQuery={setQuery}
              onChangeSort={setSort}
              onToggleDark={() =>
                handleChangeTheme(settings.theme === 'apple-light' ? 'neon-sunset' : 'apple-light')
              }
            />

            <PaperList
              papers={papers}
              categories={categories}
              selectedPaperId={selectedPaperId}
              onSelectPaper={setSelectedPaperId}
              onOpenPaper={handleOpenPaper}
              onToggleRead={(p) => handleUpdatePaper(p.id, { is_read: !p.is_read })}
              onToggleStar={(p) => handleUpdatePaper(p.id, { is_starred: !p.is_starred })}
              onContextMenu={(e, paper) => setCtxMenu({ x: e.clientX, y: e.clientY, paper })}
              onImport={handleImportPapers}
            />
          </div>

          <DetailPanel
            paper={selectedPaper}
            categories={categories}
            attBoxRef={attBoxRef}
            attDragActive={attDragActive}
            onUpdatePaper={handleUpdatePaper}
            onOpenPaper={handleOpenPaper}
            onRevealPaper={handleRevealPaper}
            onDeletePaper={handleDeletePaper}
            onAddAttachment={handleAddAttachment}
            onOpenAttachment={handleOpenAttachment}
            onRevealAttachment={handleRevealAttachment}
            onUpdateAttachment={handleUpdateAttachment}
            onDeleteAttachment={handleDeleteAttachment}
          />
        </div>
      )}

      {/* Drag & drop overlay */}
      {dragActive && (
        <div className="drag-overlay">
          <div className="drag-overlay-card glass-float">
            <UploadCloud size={44} style={{ marginBottom: 10 }} />
            <div style={{ fontSize: 18, fontWeight: 700, color: 'var(--text-primary)' }}>
              松开即可导入文献
            </div>
            <div style={{ fontSize: 13, color: 'var(--text-secondary)', marginTop: 4 }}>
              拖入右侧“附加文件”区域可直接挂载中文翻译或 PPT
            </div>
          </div>
        </div>
      )}

      {/* Context Menu */}
      {ctxMenu && (
        <PaperContextMenu
          x={ctxMenu.x}
          y={ctxMenu.y}
          paper={ctxMenu.paper}
          onClose={() => setCtxMenu(null)}
          onOpen={() => handleOpenPaper(ctxMenu.paper)}
          onReveal={() => handleRevealPaper(ctxMenu.paper)}
          onToggleRead={() =>
            handleUpdatePaper(ctxMenu.paper.id, { is_read: !ctxMenu.paper.is_read })
          }
          onToggleStar={() =>
            handleUpdatePaper(ctxMenu.paper.id, { is_starred: !ctxMenu.paper.is_starred })
          }
          onAddAttachment={() => handleAddAttachment(ctxMenu.paper.id)}
          onDelete={() => handleDeletePaper(ctxMenu.paper)}
        />
      )}

      {/* Modals */}
      {lanModalOpen && (
        <LanQrModal
          settings={settings}
          onSettingsUpdated={setSettings}
          onClose={() => setLanModalOpen(false)}
          onToast={showToast}
        />
      )}
      {settingsOpen && (
        <SettingsModal
          settings={settings}
          dataDir={dataDir}
          onUpdateSettings={handleUpdateSettings}
          onClose={() => setSettingsOpen(false)}
        />
      )}

      {/* Floating Toast */}
      {toastMsg && (
        <div className="toast-container">
          <div className="toast glass-float">
            <CheckCircle2 size={15} color="var(--success)" />
            <span>{toastMsg}</span>
          </div>
        </div>
      )}
    </>
  );
}
