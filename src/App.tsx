import { useEffect, useState } from 'react';
import { invoke } from '@tauri-apps/api/core';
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
          <div className="configure-view">
            <div className="file-card">
              <div className="file-card-icon">📄</div>
              <div className="file-card-name">{file?.name}</div>
              <div className="file-card-size">{file ? `${(file.size / 1024 / 1024).toFixed(1)} MB` : ''}</div>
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
                🔒 开始加密
              </button>
              <button className="btn btn-secondary" onClick={reset}>取消</button>
            </div>
          </div>
        );

      case 'encrypting':
        return (
          <div className="progress-view">
            <div className="file-card">
              <div className="file-card-icon">📄</div>
              <div className="file-card-name">{file?.name}</div>
            </div>
            <ProgressBar
              percent={progress?.percent ?? 0}
              speedMbps={progress?.speedMbps ?? 0}
              etaSecs={progress?.etaSecs ?? 0}
              label="正在加密..."
            />
            <div className="button-row" style={{ marginTop: 'var(--space-md)' }}>
              <button className="btn btn-secondary" onClick={reset}>取消</button>
            </div>
          </div>
        );

      case 'unlock':
        return (
          <div className="unlock-view">
            <div className="file-card">
              <div className="file-card-icon">🔐</div>
              <div className="file-card-name">{file?.name}</div>
            </div>
            <PasswordInput />
            <div className="button-row" style={{ marginTop: 'var(--space-md)' }}>
              <button className="btn btn-primary" onClick={() => startDecrypt()} disabled={!file}>
                🔓 开始解密
              </button>
              <button className="btn btn-secondary" onClick={reset}>取消</button>
            </div>
          </div>
        );

      case 'decrypting':
        return (
          <div className="progress-view">
            <div className="file-card">
              <div className="file-card-icon">🔐</div>
              <div className="file-card-name">{file?.name}</div>
            </div>
            <ProgressBar
              percent={progress?.percent ?? 0}
              speedMbps={progress?.speedMbps ?? 0}
              etaSecs={progress?.etaSecs ?? 0}
              label="正在解密..."
            />
            <div className="button-row" style={{ marginTop: 'var(--space-md)' }}>
              <button className="btn btn-secondary" onClick={reset}>取消</button>
            </div>
          </div>
        );

      case 'result':
        return (
          <div className="result-view">
            <div className="result-icon">✅</div>
            <div className="result-title">操作完成</div>
            <div className="result-subtitle">{file?.name}</div>
            <div className="button-row" style={{ marginTop: 'var(--space-md)' }}>
              <button className="btn btn-primary" onClick={reset}>继续</button>
            </div>
          </div>
        );
    }
  };

  return (
    <div className="app-window">
      <div className="titlebar">
        <div className="titlebar-left">
          <div className="titlebar-logo">🔒</div>
          <span className="titlebar-title">SecureDrop</span>
        </div>
        <div className="titlebar-right">
          <button className="titlebar-btn" title="帮助">?</button>
          <button className="titlebar-btn" title="切换主题">🌙</button>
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
