import React, { useEffect, useState } from 'react';
import { Check, Copy, Lock, RefreshCw, Smartphone, X } from 'lucide-react';
import { fetchLanInfo, updateSettings } from '../api';
import type { LanInfo, Settings } from '../types';

interface LanQrModalProps {
  settings: Settings;
  onSettingsUpdated: (s: Settings) => void;
  onClose: () => void;
  onToast: (msg: string) => void;
}

export const LanQrModal: React.FC<LanQrModalProps> = ({
  settings,
  onSettingsUpdated,
  onClose,
  onToast,
}) => {
  const [info, setInfo] = useState<LanInfo | null>(null);
  const [loading, setLoading] = useState(true);
  const [copied, setCopied] = useState(false);
  const [pinDraft, setPinDraft] = useState(settings.lan_pin || '');

  const load = async () => {
    setLoading(true);
    try {
      const data = await fetchLanInfo();
      setInfo(data);
    } catch (e) {
      onToast(e instanceof Error ? e.message : '获取局域网信息失败');
    } finally {
      setLoading(false);
    }
  };

  useEffect(() => {
    load();
  }, [settings.lan_enabled, settings.preferred_ip, settings.lan_pin_enabled, settings.lan_pin]);

  const handleCopy = async () => {
    if (!info) return;
    try {
      await navigator.clipboard.writeText(info.url);
      setCopied(true);
      onToast('已复制手机访问地址');
      window.setTimeout(() => setCopied(false), 1800);
    } catch {
      onToast(info.url);
    }
  };

  const toggleLan = async () => {
    const updated = await updateSettings({ lan_enabled: !settings.lan_enabled });
    onSettingsUpdated(updated);
  };

  const togglePin = async () => {
    const nextEnabled = !settings.lan_pin_enabled;
    const nextPin = nextEnabled && !pinDraft ? String(Math.floor(1000 + Math.random() * 9000)) : pinDraft;
    setPinDraft(nextPin);
    const updated = await updateSettings({ lan_pin_enabled: nextEnabled, lan_pin: nextPin });
    onSettingsUpdated(updated);
  };

  const savePin = async () => {
    const clean = pinDraft.replace(/\D/g, '').slice(0, 8);
    setPinDraft(clean);
    const updated = await updateSettings({ lan_pin: clean });
    onSettingsUpdated(updated);
    onToast('访问密码已保存');
  };

  return (
    <div className="modal-backdrop" onClick={onClose}>
      <div className="modal-card glass-float" onClick={(e) => e.stopPropagation()}>
        <div style={{ display: 'flex', alignItems: 'center', justifyContent: 'space-between', marginBottom: 16 }}>
          <div style={{ display: 'flex', alignItems: 'center', gap: 9 }}>
            <Smartphone size={20} color="var(--accent)" />
            <div>
              <div style={{ fontSize: 16, fontWeight: 700 }}>安卓手机扫码连接</div>
              <div style={{ fontSize: 11.5, color: 'var(--text-tertiary)' }}>
                同一 Wi-Fi 下扫码即用 · 实时双向同步
              </div>
            </div>
          </div>
          <button className="btn-icon" onClick={onClose}>
            <X size={18} />
          </button>
        </div>

        <div
          style={{
            display: 'flex',
            alignItems: 'center',
            justifyContent: 'space-between',
            padding: '10px 14px',
            borderRadius: 14,
            background: 'var(--input-bg)',
            marginBottom: 14,
          }}
        >
          <div>
            <div style={{ fontSize: 13.5, fontWeight: 600 }}>局域网手机访问</div>
            <div style={{ fontSize: 11.5, color: 'var(--text-tertiary)' }}>
              {settings.lan_enabled ? '已开启，手机浏览器可访问' : '已关闭，仅本机可用'}
            </div>
          </div>
          <button
            className={`apple-switch ${settings.lan_enabled ? 'on' : ''}`}
            onClick={toggleLan}
            aria-label="开关局域网访问"
          />
        </div>

        {settings.lan_enabled && (
          <>
            <div className="qr-frame" style={{ marginBottom: 14 }}>
              {loading ? (
                <RefreshCw size={24} className="spin" color="#64748b" />
              ) : info?.qr_svg ? (
                <div
                  style={{ width: '100%', height: '100%' }}
                  dangerouslySetInnerHTML={{ __html: info.qr_svg }}
                />
              ) : (
                <span style={{ fontSize: 12, color: '#64748b' }}>暂无可用局域网 IP</span>
              )}
            </div>

            {info && (
              <div style={{ display: 'flex', alignItems: 'center', gap: 8, marginBottom: 12 }}>
                <input
                  readOnly
                  className="glass-input"
                  value={info.url}
                  style={{ fontFamily: 'ui-monospace, monospace', fontWeight: 600, textAlign: 'center' }}
                />
                <button className="btn-primary" onClick={handleCopy}>
                  {copied ? <Check size={14} /> : <Copy size={14} />}
                  <span>{copied ? '已复制' : '复制'}</span>
                </button>
              </div>
            )}

            {info && info.interfaces.length > 1 && (
              <div style={{ marginBottom: 12 }}>
                <label className="field-label">切换网卡（若手机连不上可切换）</label>
                <select
                  className="glass-select"
                  value={info.active_ip}
                  onChange={async (e) => {
                    const updated = await updateSettings({ preferred_ip: e.target.value });
                    onSettingsUpdated(updated);
                  }}
                >
                  {info.interfaces.map((iface) => (
                    <option key={iface.ip} value={iface.ip}>
                      {iface.ip} — {iface.name}
                    </option>
                  ))}
                </select>
              </div>
            )}

            <div
              style={{
                padding: '10px 14px',
                borderRadius: 14,
                background: 'var(--input-bg)',
                marginBottom: 12,
              }}
            >
              <div style={{ display: 'flex', alignItems: 'center', justifyContent: 'space-between' }}>
                <div style={{ display: 'flex', alignItems: 'center', gap: 7 }}>
                  <Lock size={14} color="var(--text-secondary)" />
                  <span style={{ fontSize: 13, fontWeight: 600 }}>启用访问 PIN 密码</span>
                </div>
                <button
                  className={`apple-switch ${settings.lan_pin_enabled ? 'on' : ''}`}
                  onClick={togglePin}
                />
              </div>
              {settings.lan_pin_enabled && (
                <div style={{ display: 'flex', gap: 8, marginTop: 10 }}>
                  <input
                    className="glass-input"
                    placeholder="4-8 位数字密码"
                    value={pinDraft}
                    onChange={(e) => setPinDraft(e.target.value.replace(/\D/g, '').slice(0, 8))}
                    style={{ fontFamily: 'ui-monospace, monospace', letterSpacing: '0.2em' }}
                  />
                  <button className="btn-glass" onClick={savePin}>
                    保存
                  </button>
                </div>
              )}
            </div>

            <div style={{ fontSize: 11.5, color: 'var(--text-tertiary)', lineHeight: 1.6 }}>
              • 在安卓 Chrome / Edge 浏览器扫码打开后，点击菜单中的「<strong>添加到主屏幕</strong>」即可像独立 App 一样全屏使用。<br />
              • 若首次扫码无法打开，请在 Windows 防火墙弹出的提示中勾选「<strong>专用网络 → 允许访问</strong>」。
            </div>
          </>
        )}
      </div>
    </div>
  );
};
