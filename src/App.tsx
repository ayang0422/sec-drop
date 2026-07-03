import { useEffect, useState } from 'react';
import { invoke } from '@tauri-apps/api/core';
import { getCurrentWindow } from '@tauri-apps/api/window';
import { DropZone } from './components/DropZone';
import { PasswordInput } from './components/PasswordInput';
import { ProgressBar } from './components/ProgressBar';
import { SplitConfig } from './components/SplitConfig';
import { ToastContainer } from './components/Toast';
import { useAppStore } from './store/app';
import { useFileDrop } from './hooks/useFileDrop';
import { useEncrypt } from './hooks/useEncrypt';
import { useDecrypt } from './hooks/useDecrypt';

function App() {
  const status = useAppStore((s) => s.status);
  const file = useAppStore((s) => s.file);
  const progress = useAppStore((s) => s.progress);
  const splitConfig = useAppStore((s) => s.splitConfig);
  const toasts = useAppStore((s) => s.toasts);
  const setSplitConfig = useAppStore((s) => s.setSplitConfig);
  const removeToast = useAppStore((s) => s.removeToast);
  const reset = useAppStore((s) => s.reset);

  useFileDrop();
  const { startEncrypt, canEncrypt } = useEncrypt();
  const { startDecrypt } = useDecrypt();

  const [pingResult, setPingResult] = useState('');

  useEffect(() => {
    if (status !== 'idle') return;
    invoke<string>('ping', { message: 'hello' })
      .then((resp) => setPingResult(`Rust says: pong: ${resp}`))
      .catch((err) => setPingResult(`IPC error: ${err}`));
  }, [status]);

  const renderContent = () => {
    switch (status) {
      case 'idle':
        return (
          <>
            <DropZone />
            {pingResult && (
              <div style={{
                position: 'absolute',
                bottom: '16px',
                left: '50%',
                transform: 'translateX(-50%)',
                fontSize: '13px',
                color: 'var(--text-secondary)',
                fontFamily: 'var(--font-mono)',
              }}>
                {pingResult}
              </div>
            )}
          </>
        );

      case 'configure':
        return (
          <div className="view-container">
            <div className="filecard">
              <div className="filecard-icon" style={{ color: 'var(--accent-info)' }}>📄</div>
              <div className="filecard-info">
                <div className="filecard-name">{file?.name}</div>
                <div className="filecard-meta">{file ? `${(file.size / 1024 / 1024).toFixed(1)} MB` : ''}</div>
              </div>
              <button className="filecard-remove" onClick={reset}>✕</button>
            </div>
            <PasswordInput />
            <SplitConfig
              enabled={splitConfig.enabled}
              volumeSizeMb={splitConfig.volumeSizeMb}
              onToggle={(enabled) => setSplitConfig({ enabled })}
              onChangeSize={(volumeSizeMb) => setSplitConfig({ volumeSizeMb })}
            />
            <div className="button-row" style={{ marginTop: 'var(--space-md)' }}>
              <button className="btn btn-primary" onClick={startEncrypt} disabled={!canEncrypt}>
                🔒 加密
              </button>
            </div>
          </div>
        );

      case 'encrypting':
        return (
          <div className="view-container">
            <div className="filecard">
              <div className="filecard-icon" style={{ color: 'var(--accent-info)' }}>📄</div>
              <div className="filecard-info">
                <div className="filecard-name">{file?.name}</div>
                <div className="filecard-meta">正在加密...</div>
              </div>
            </div>
            <ProgressBar
              percent={progress?.percent ?? 0}
              speedMbps={progress?.speedMbps ?? 0}
              etaSecs={progress?.etaSecs ?? 0}
            />
            <div className="progress-label">AES-256-GCM · Argon2id · Chunked AEAD</div>
            <button className="btn btn-danger" style={{ marginTop: 'var(--space-md)' }} onClick={reset}>取消</button>
          </div>
        );

      case 'unlock':
        return (
          <div className="view-container">
            <div className="mode-badge">🔓 解密模式</div>
            <div className="filecard">
              <div className="filecard-icon" style={{ color: 'var(--accent-primary)' }}>🔐</div>
              <div className="filecard-info">
                <div className="filecard-name">{file?.name}</div>
                <div className="filecard-meta">AES-256-GCM · 密码模式</div>
              </div>
              <button className="filecard-remove" onClick={reset}>✕</button>
            </div>
            <PasswordInput />
            <div className="button-row" style={{ marginTop: 'var(--space-md)' }}>
              <button className="btn btn-primary btn-large" onClick={() => startDecrypt()}>
                🔓 原路解密
              </button>
            </div>
          </div>
        );

      case 'decrypting':
        return (
          <div className="view-container">
            <div className="filecard">
              <div className="filecard-icon" style={{ color: 'var(--accent-primary)' }}>🔐</div>
              <div className="filecard-info">
                <div className="filecard-name">{file?.name}</div>
                <div className="filecard-meta">正在解密...</div>
              </div>
            </div>
            <ProgressBar
              percent={progress?.percent ?? 0}
              speedMbps={progress?.speedMbps ?? 0}
              etaSecs={progress?.etaSecs ?? 0}
            />
            <button className="btn btn-danger" style={{ marginTop: 'var(--space-md)' }} onClick={reset}>取消</button>
          </div>
        );

      case 'result':
        return (
          <div className="view-container">
            <div className="result-icon success">✓</div>
            <div className="result-title">操作完成</div>
            <div className="result-subtitle">{file?.name}</div>
            <div className="button-row" style={{ marginTop: 'var(--space-lg)' }}>
              <button className="btn btn-primary" onClick={reset}>继续</button>
            </div>
          </div>
        );
    }
  };

  return (
    <div className="app-window">
      <div className="titlebar" data-tauri-drag-region>
        <div className="titlebar-left">
          <div className="titlebar-logo">🔒</div>
          <span className="titlebar-title">SecureDrop</span>
        </div>
        <div className="titlebar-right">
          <button className="titlebar-btn" title="帮助">?</button>
          <button className="titlebar-btn" title="切换主题">🌙</button>
          <button className="titlebar-btn" title="关闭" onClick={() => getCurrentWindow().close()}>✕</button>
        </div>
      </div>

      <div className="main-content">
        {renderContent()}
      </div>

      <ToastContainer toasts={toasts} onDismiss={removeToast} />
    </div>
  );
}

export default App;
