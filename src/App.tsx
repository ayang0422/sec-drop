import { useCallback } from 'react';
import { open } from '@tauri-apps/plugin-dialog';

import { DropZone } from './components/DropZone';
import { PasswordInput } from './components/PasswordInput';
import { ProgressBar } from './components/ProgressBar';
import { SplitConfig } from './components/SplitConfig';
import { ToastContainer } from './components/Toast';
import { useAppStore } from './store/app';
import { useFileDrop } from './hooks/useFileDrop';
import { useEncrypt } from './hooks/useEncrypt';
import { useDecrypt } from './hooks/useDecrypt';
import { formatFileSize } from './lib/formatFileSize';

const ONE_GIB_BYTES = 1024 * 1024 * 1024;

function sourceDirectoryLabel(path?: string) {
  if (!path) return '源文件所在目录';
  const separator = path.includes('\\') ? '\\' : '/';
  const index = path.lastIndexOf(separator);
  if (index <= 0) return '源文件所在目录';
  return path.slice(0, index);
}

function App() {
  const status = useAppStore((s) => s.status);
  const file = useAppStore((s) => s.file);
  const password = useAppStore((s) => s.password);
  const progress = useAppStore((s) => s.progress);
  const splitConfig = useAppStore((s) => s.splitConfig);
  const encryptOutputDir = useAppStore((s) => s.encryptOutputDir);
  const decryptOutputDir = useAppStore((s) => s.decryptOutputDir);
  const toasts = useAppStore((s) => s.toasts);
  const setSplitConfig = useAppStore((s) => s.setSplitConfig);
  const setEncryptOutputDir = useAppStore((s) => s.setEncryptOutputDir);
  const setDecryptOutputDir = useAppStore((s) => s.setDecryptOutputDir);
  const removeToast = useAppStore((s) => s.removeToast);
  const addToast = useAppStore((s) => s.addToast);
  const reset = useAppStore((s) => s.reset);

  useFileDrop();
  const { startEncrypt, canEncrypt } = useEncrypt();
  const { startDecrypt } = useDecrypt();
  const canDecrypt = status === 'unlock' && !!file && password.length > 0;

  const chooseOutputDir = useCallback(async (mode: 'encrypt' | 'decrypt') => {
    try {
      const selected = await open({
        directory: true,
        multiple: false,
        title: mode === 'encrypt' ? '选择加密输出目录' : '选择解密输出目录',
      });
      if (typeof selected !== 'string') return;
      if (mode === 'encrypt') {
        setEncryptOutputDir(selected);
      } else {
        setDecryptOutputDir(selected);
      }
    } catch (err) {
      addToast({ type: 'error', message: `选择输出目录失败: ${String(err)}` });
    }
  }, [addToast, setEncryptOutputDir, setDecryptOutputDir]);

  const renderContent = () => {
    switch (status) {
      case 'idle':
        return (
          <DropZone />
        );

      case 'configure':
        return (
          <div className="view-container view-configure-layout">
            <div className="configure-scroll">
              <div className="filecard">
                <div className="filecard-icon" style={{ color: 'var(--accent-info)' }}>📄</div>
                <div className="filecard-info">
                  <div className="filecard-name">{file?.name}</div>
                  <div className="filecard-meta">{file ? formatFileSize(file.size) : ''}</div>
                </div>
                <button className="filecard-remove" onClick={reset}>✕</button>
              </div>
              <PasswordInput mode="encrypt" />
              <SplitConfig
                enabled={splitConfig.enabled}
                volumeSizeMb={splitConfig.volumeSizeMb}
                defaultExpanded={!!file && file.size > ONE_GIB_BYTES}
                onToggle={(enabled) => setSplitConfig({ enabled })}
                onChangeSize={(volumeSizeMb) => setSplitConfig({ volumeSizeMb })}
              />
              <div className="output-directory">
                <div className="output-directory-copy">
                  <div className="output-directory-label">输出目录</div>
                  <div className="output-directory-path">{encryptOutputDir ?? sourceDirectoryLabel(file?.path)}</div>
                </div>
                <button className="btn btn-secondary" onClick={() => chooseOutputDir('encrypt')}>
                  📁 选择
                </button>
              </div>
              <div className="configure-action">
                <button className="btn btn-primary btn-large" onClick={startEncrypt} disabled={!canEncrypt}>
                  🔒 加密
                </button>
              </div>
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
            <PasswordInput mode="decrypt" />
            <div className="output-directory">
              <div className="output-directory-copy">
                <div className="output-directory-label">输出目录</div>
                <div className="output-directory-path">{decryptOutputDir ?? sourceDirectoryLabel(file?.path)}</div>
              </div>
              <button className="btn btn-secondary" onClick={() => chooseOutputDir('decrypt')}>
                📁 选择
              </button>
            </div>
            <div className="button-row" style={{ marginTop: 'var(--space-md)' }}>
              <button className="btn btn-primary btn-large" onClick={startDecrypt} disabled={!canDecrypt}>
                🔓 解密
              </button>
              <button className="btn btn-secondary btn-large" onClick={reset}>
                放弃解密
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
        <div className="titlebar-left" />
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
