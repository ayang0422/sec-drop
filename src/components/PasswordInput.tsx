import React, { useState } from 'react';
import { useAppStore } from '../store/app';

interface PasswordInputProps {
  mode: 'encrypt' | 'decrypt';
}

export const PasswordInput: React.FC<PasswordInputProps> = ({ mode }) => {
  const password = useAppStore((s) => s.password);
  const score = useAppStore((s) => s.passwordScore);
  const savePasswordFile = useAppStore((s) => s.savePasswordFile);
  const credentialMode = useAppStore((s) => s.credentialMode);
  const keyFilePath = useAppStore((s) => s.keyFilePath);
  const setPassword = useAppStore((s) => s.setPassword);
  const setScore = useAppStore((s) => s.setPasswordScore);
  const setSavePasswordFile = useAppStore((s) => s.setSavePasswordFile);
  const setCredentialMode = useAppStore((s) => s.setCredentialMode);
  const addToast = useAppStore((s) => s.addToast);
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

  const generate = async () => {
    const chars = 'abcdefghijklmnopqrstuvwxyzABCDEFGHIJKLMNOPQRSTUVWXYZ0123456789!@#$%^&*()-_=+';
    const array = new Uint32Array(20);
    window.crypto.getRandomValues(array);
    let pw = '';
    for (let i = 0; i < 20; i++) pw += chars[array[i] % chars.length];
    updateStrength(pw);
    try {
      await navigator.clipboard.writeText(pw);
      addToast({ type: 'success', message: '随机密码已生成并复制到剪切板' });
    } catch {
      addToast({ type: 'warning', message: '随机密码已生成，请手动复制保存' });
    }
  };

  const isEncrypt = mode === 'encrypt';
  const labels = ['', '弱', '弱', '中等', '强', '强'];
  const colors = ['', 'var(--accent-danger)', 'var(--accent-danger)', 'var(--accent-warning)', 'var(--accent-primary)', 'var(--accent-primary)'];

  return (
    <div className="password-section">
      {isEncrypt && (
        <div className="credential-switch" role="tablist" aria-label="凭证模式">
          <button
            className={credentialMode === 'password' ? 'active' : ''}
            onClick={() => setCredentialMode('password')}
            type="button"
          >
            密码模式
          </button>
          <button
            className={credentialMode === 'keyfile' ? 'active' : ''}
            onClick={() => setCredentialMode('keyfile')}
            type="button"
          >
            .key 模式
          </button>
        </div>
      )}
      {credentialMode === 'password' ? (
        <div className="password-wrapper">
          <input type={show ? 'text' : 'password'} className="password-input" value={password}
            onChange={(e) => updateStrength(e.target.value)}
            placeholder={isEncrypt ? '输入加密密码...' : '输入解密密码...'} />
          <button
            className={`password-toggle ${show ? 'is-visible' : ''}`}
            onClick={() => setShow(!show)}
            type="button"
            aria-label={show ? '隐藏密码' : '显示密码'}
            title={show ? '隐藏密码' : '显示密码'}
          >
            <span className="password-eye" aria-hidden="true" />
          </button>
        </div>
      ) : (
        <div className="keyfile-callout">
          {isEncrypt ? '加密时会在 .enc 同目录生成 raw 32 bytes .key 文件' : keyFilePath ? `已附加: ${keyFilePath}` : '请同时拖入匹配的 .key 密钥文件'}
        </div>
      )}
      {isEncrypt && credentialMode === 'password' && password.length > 0 && (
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
      {isEncrypt && credentialMode === 'password' && (
        <>
          <div className="button-row" style={{ marginTop: 'var(--space-sm)' }}>
            <button className="btn btn-secondary" onClick={generate}>🎲 生成随机密码</button>
          </div>
          <div className="gate-section" style={{ marginTop: 'var(--space-md)' }}>
            <label className="checkbox-row">
              <input
                type="checkbox"
                checked={savePasswordFile}
                onChange={(e) => setSavePasswordFile(e.target.checked)}
              />
              <span>同步保存密码凭证 .txt</span>
            </label>
          </div>
        </>
      )}
    </div>
  );
};
