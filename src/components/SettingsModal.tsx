import React from 'react';
import { FolderOpen, HardDrive, Link2, X } from 'lucide-react';
import { openDataFolderNative, isTauriEnv } from '../api';
import type { Settings, ThemeId } from '../types';
import { THEMES } from '../types';

interface SettingsModalProps {
  settings: Settings;
  dataDir: string;
  onUpdateSettings: (payload: Partial<Settings>) => Promise<void>;
  onClose: () => void;
}

export const SettingsModal: React.FC<SettingsModalProps> = ({
  settings,
  dataDir,
  onUpdateSettings,
  onClose,
}) => {
  return (
    <div className="modal-backdrop" onClick={onClose}>
      <div className="modal-card glass-float" onClick={(e) => e.stopPropagation()}>
        <div style={{ display: 'flex', alignItems: 'center', justifyContent: 'space-between', marginBottom: 18 }}>
          <div style={{ fontSize: 17, fontWeight: 700 }}>偏好设置与外观</div>
          <button className="btn-icon" onClick={onClose}>
            <X size={18} />
          </button>
        </div>

        <div style={{ marginBottom: 20 }}>
          <div className="field-label" style={{ marginBottom: 8 }}>液态玻璃氛围主题</div>
          <div className="theme-grid">
            {THEMES.map((t) => (
              <button
                key={t.id}
                className={`theme-card ${settings.theme === t.id ? 'active' : ''}`}
                onClick={() => onUpdateSettings({ theme: t.id as ThemeId })}
              >
                <div className="theme-swatch" style={{ background: t.swatch }} />
                <div style={{ fontSize: 13, fontWeight: 600 }}>{t.name}</div>
                <div style={{ fontSize: 11, color: 'var(--text-tertiary)' }}>{t.desc}</div>
              </button>
            ))}
          </div>
        </div>

        <div style={{ marginBottom: 18 }}>
          <div className="field-label" style={{ marginBottom: 8 }}>桌面端文件存储方式</div>
          <div style={{ display: 'grid', gridTemplateColumns: '1fr 1fr', gap: 10 }}>
            <button
              className={`theme-card ${settings.storage_mode === 'managed' ? 'active' : ''}`}
              onClick={() => onUpdateSettings({ storage_mode: 'managed' })}
            >
              <div style={{ display: 'flex', alignItems: 'center', gap: 6, marginBottom: 4 }}>
                <HardDrive size={15} color="var(--accent)" />
                <span style={{ fontSize: 13, fontWeight: 600 }}>托管复制（推荐）</span>
              </div>
              <div style={{ fontSize: 11, color: 'var(--text-tertiary)', lineHeight: 1.45 }}>
                导入时复制到软件库，原文件移动或删除也不失效
              </div>
            </button>
            <button
              className={`theme-card ${settings.storage_mode === 'linked' ? 'active' : ''}`}
              onClick={() => onUpdateSettings({ storage_mode: 'linked' })}
            >
              <div style={{ display: 'flex', alignItems: 'center', gap: 6, marginBottom: 4 }}>
                <Link2 size={15} color="var(--accent)" />
                <span style={{ fontSize: 13, fontWeight: 600 }}>仅关联原路径</span>
              </div>
              <div style={{ fontSize: 11, color: 'var(--text-tertiary)', lineHeight: 1.45 }}>
                不占双份磁盘空间，移动原文件会导致链接失效
              </div>
            </button>
          </div>
        </div>

        {dataDir && (
          <div
            style={{
              padding: '12px 14px',
              borderRadius: 14,
              background: 'var(--input-bg)',
              display: 'flex',
              alignItems: 'center',
              justifyContent: 'space-between',
              gap: 10,
            }}
          >
            <div style={{ minWidth: 0 }}>
              <div style={{ fontSize: 12, fontWeight: 600 }}>本地数据与备份目录</div>
              <div
                style={{
                  fontSize: 11,
                  color: 'var(--text-tertiary)',
                  overflow: 'hidden',
                  textOverflow: 'ellipsis',
                  whiteSpace: 'nowrap',
                  marginTop: 2,
                }}
              >
                {dataDir}
              </div>
            </div>
            {isTauriEnv() && (
              <button className="btn-glass" onClick={() => openDataFolderNative()}>
                <FolderOpen size={14} />
                <span>打开</span>
              </button>
            )}
          </div>
        )}
      </div>
    </div>
  );
};
