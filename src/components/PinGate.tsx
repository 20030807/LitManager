import React, { useState } from 'react';
import { Lock } from 'lucide-react';
import { verifyPin } from '../api';

interface PinGateProps {
  onSuccess: () => void;
}

export const PinGate: React.FC<PinGateProps> = ({ onSuccess }) => {
  const [pin, setPin] = useState('');
  const [error, setError] = useState('');
  const [loading, setLoading] = useState(false);

  const handleSubmit = async (e: React.FormEvent) => {
    e.preventDefault();
    setLoading(true);
    setError('');
    try {
      await verifyPin(pin);
      onSuccess();
    } catch (err) {
      setError(err instanceof Error ? err.message : '密码错误');
    } finally {
      setLoading(false);
    }
  };

  return (
    <div className="modal-backdrop">
      <form
        className="modal-card glass-float"
        style={{ maxWidth: 340, textAlign: 'center' }}
        onSubmit={handleSubmit}
      >
        <div className="empty-icon-bubble" style={{ margin: '0 auto 14px', width: 56, height: 56 }}>
          <Lock size={26} />
        </div>
        <div style={{ fontSize: 18, fontWeight: 700, marginBottom: 6 }}>输入访问密码</div>
        <div style={{ fontSize: 12.5, color: 'var(--text-tertiary)', marginBottom: 18 }}>
          电脑端已开启局域网访问保护，请输入 PIN 码
        </div>
        <input
          autoFocus
          type="password"
          inputMode="numeric"
          className="glass-input"
          placeholder="输入数字 PIN 码"
          value={pin}
          onChange={(e) => setPin(e.target.value)}
          style={{ textAlign: 'center', fontSize: 18, letterSpacing: '0.28em', marginBottom: 12 }}
        />
        {error && (
          <div style={{ fontSize: 12, color: 'var(--danger)', marginBottom: 10 }}>{error}</div>
        )}
        <button className="btn-primary" style={{ width: '100%' }} disabled={loading || !pin}>
          {loading ? '验证中…' : '解锁进入'}
        </button>
      </form>
    </div>
  );
};
