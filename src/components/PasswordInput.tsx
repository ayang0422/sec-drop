import React, { useState } from 'react';
import { useAppStore } from '../store/app';

interface PasswordInputProps {
  mode: 'encrypt' | 'decrypt';
}

export const PasswordInput: React.FC<PasswordInputProps> = ({ mode }) => {
  const password = useAppStore((s) => s.password);
  const score = useAppStore((s) => s.passwordScore);
  const saved = useAppStore((s) => s.passwordSaved);
  const setPassword = useAppStore((s) => s.setPassword);
  const setScore = useAppStore((s) => s.setPasswordScore);
  const setSaved = useAppStore((s) => s.setPasswordSaved);
  const [show, setShow] = useState(false);

  const updateStrength = (value: string) => {
    setPassword(value);
    let s = 0;
    if (value.length >= 8) s++;
    if (value.length >= 12) s++;
    if (/[a-z]/.test(value) && /[A-Z]/.test(value)) s++;
    if (/\d/.test(value)) s++;
    if (/[^a-zA-Z0-9]/.test(value)) s++;
    setScore(Math.min(s, 4));
  };

  const generate = () => {
    const chars = 'abcdefghijklmnopqrstuvwxyzABCDEFGHIJKLMNOPQRSTUVWXYZ0123456789!@#$%^&*()-_=+';
    const array = new Uint32Array(20);
    window.crypto.getRandomValues(array);
    let pw = '';
    for (let i = 0; i < 20; i++) pw += chars[array[i] % chars.length];
    updateStrength(pw);
  };

  const copy = () => { navigator.clipboard.writeText(password); };

  const isEncrypt = mode === 'encrypt';
  const labels = ['', '弱', '弱', '中等', '强', '强'];
  const colors = ['', 'var(--accent-danger)', 'var(--accent-danger)', 'var(--accent-warning)', 'var(--accent-primary)', 'var(--accent-primary)'];

  return (
    <div className="password-section">
      <div className="password-wrapper">
        <input type={show ? 'text' : 'password'} className="password-input" value={password}
          onChange={(e) => updateStrength(e.target.value)}
          placeholder={isEncrypt ? '输入加密密码...' : '输入解密密码...'} />
        <button className="password-toggle" onClick={() => setShow(!show)}>{show ? '🙈' : '👁'}</button>
      </div>
      {isEncrypt && password.length > 0 && (
        <>
          <div className="strength-meter">
            {[0, 1, 2, 3].map((i) => (
              <div key={i} className="strength-segment"
                style={{ background: i < score ? colors[score] : 'var(--progress-bg)' }} />
            ))}
          </div>
          <div className="strength-label" style={{ color: colors[score] }}>
            {labels[score]}{score <= 1 ? ' — 此密码可被快速破解' : score <= 2 ? ' — 建议使用更复杂的密码' : ' — 密码强度良好'}
          </div>
        </>
      )}
      {isEncrypt && (
        <>
          <div className="button-row" style={{ marginTop: 'var(--space-sm)' }}>
            <button className="btn btn-secondary" onClick={generate}>🎲 生成随机密码</button>
            <button className="btn btn-secondary" onClick={copy} disabled={!password}>📋 复制密码</button>
          </div>
          <div className="gate-section" style={{ marginTop: 'var(--space-md)' }}>
            <label className="checkbox-row">
              <input type="checkbox" checked={saved} onChange={(e) => setSaved(e.target.checked)} />
              <span>我已保存密码</span>
            </label>
          </div>
        </>
      )}
    </div>
  );
};
