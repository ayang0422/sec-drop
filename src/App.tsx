import { useCallback, useEffect } from 'react';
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
import { t } from './lib/i18n';

const ONE_GIB_BYTES = 1024 * 1024 * 1024;
const BYTES_PER_MIB = 1024 * 1024;

function sourceDirectoryLabel(path: string | undefined, fallback: string) {
  if (!path) return fallback;
  const separator = path.includes('\\') ? '\\' : '/';
  const index = path.lastIndexOf(separator);
  if (index <= 0) return fallback;
  return path.slice(0, index);
}

function App() {
  const status = useAppStore((s) => s.status);
  const file = useAppStore((s) => s.file);
  const password = useAppStore((s) => s.password);
  const credentialMode = useAppStore((s) => s.credentialMode);
  const keyFilePath = useAppStore((s) => s.keyFilePath);
  const progress = useAppStore((s) => s.progress);
  const splitConfig = useAppStore((s) => s.splitConfig);
  const encryptOutputDir = useAppStore((s) => s.encryptOutputDir);
  const decryptOutputDir = useAppStore((s) => s.decryptOutputDir);
  const theme = useAppStore((s) => s.theme);
  const language = useAppStore((s) => s.language);
  const toasts = useAppStore((s) => s.toasts);
  const notificationHistory = useAppStore((s) => s.notificationHistory);
  const notificationPanelOpen = useAppStore((s) => s.notificationPanelOpen);
  const notificationVisibleCount = useAppStore((s) => s.notificationVisibleCount);
  const setSplitConfig = useAppStore((s) => s.setSplitConfig);
  const setEncryptOutputDir = useAppStore((s) => s.setEncryptOutputDir);
  const setDecryptOutputDir = useAppStore((s) => s.setDecryptOutputDir);
  const setTheme = useAppStore((s) => s.setTheme);
  const setLanguage = useAppStore((s) => s.setLanguage);
  const removeToast = useAppStore((s) => s.removeToast);
  const addToast = useAppStore((s) => s.addToast);
  const toggleNotificationPanel = useAppStore((s) => s.toggleNotificationPanel);
  const showMoreNotifications = useAppStore((s) => s.showMoreNotifications);
  const clearNotifications = useAppStore((s) => s.clearNotifications);
  const reset = useAppStore((s) => s.reset);

  useFileDrop();
  const { startEncrypt, cancelEncrypt, canEncrypt } = useEncrypt();
  const { startDecrypt, cancelDecrypt } = useDecrypt();
  const splitVolumeBytes = splitConfig.volumeSizeMb * BYTES_PER_MIB;
  const splitSizeInvalid = !!file && file.type === 'file' && file.size <= splitVolumeBytes;
  const splitDisabledReason = splitSizeInvalid
    ? '文件大小未超过当前分卷大小，无法启用分卷加密。'
    : undefined;
  const canStartEncrypt = canEncrypt && !(splitConfig.enabled && splitSizeInvalid);
  const canDecrypt = status === 'unlock' && !!file && (
    credentialMode === 'keyfile' ? !!keyFilePath : password.length > 0
  );

  useEffect(() => {
    document.documentElement.classList.remove('dark', 'light');
    document.documentElement.classList.add(theme);
  }, [theme]);

  useEffect(() => {
    if (!window.matchMedia) return undefined;
    const query = window.matchMedia('(prefers-color-scheme: dark)');
    const syncSystemTheme = (event: MediaQueryList | MediaQueryListEvent) => {
      setTheme(event.matches ? 'dark' : 'light');
    };
    syncSystemTheme(query);
    query.addEventListener('change', syncSystemTheme);
    return () => query.removeEventListener('change', syncSystemTheme);
  }, [setTheme]);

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
            <div className="configure-grid">
              <section className="configure-pane configure-pane-primary">
                <div className="filecard">
                  <div className="filecard-icon" style={{ color: 'var(--accent-info)' }}>📄</div>
                  <div className="filecard-info">
                    <div className="filecard-name">{file?.name}</div>
                    <div className="filecard-meta">
                      {file?.type === 'directory' ? t(language, 'folderArchiveHint') : file ? formatFileSize(file.size) : ''}
                    </div>
                  </div>
                  <button className="filecard-remove" onClick={reset}>✕</button>
                </div>
                <div className="output-directory">
                  <div className="output-directory-copy">
                    <div className="output-directory-label">{t(language, 'outputDir')}</div>
                    <div className="output-directory-path">{encryptOutputDir ?? sourceDirectoryLabel(file?.path, t(language, 'sourceDir'))}</div>
                  </div>
                  <button className="btn btn-secondary" onClick={() => chooseOutputDir('encrypt')}>
                    📁 {t(language, 'choose')}
                  </button>
                </div>
                <SplitConfig
                  enabled={splitConfig.enabled}
                  volumeSizeMb={splitConfig.volumeSizeMb}
                  defaultExpanded={!!file && file.size > ONE_GIB_BYTES}
                  disabled={splitSizeInvalid}
                  disabledReason={splitDisabledReason}
                  onToggle={(enabled) => {
                    if (enabled && splitSizeInvalid) return;
                    setSplitConfig({ enabled });
                  }}
                  onChangeSize={(volumeSizeMb) => setSplitConfig({ volumeSizeMb })}
                />
              </section>
              <section className="configure-pane configure-pane-action">
                <PasswordInput mode="encrypt" />
                <div className="configure-action">
                  <button
                    className="btn btn-primary btn-large"
                    onClick={startEncrypt}
                    disabled={!canStartEncrypt}
                    title={splitConfig.enabled && splitSizeInvalid ? splitDisabledReason : undefined}
                  >
                    🔒 {t(language, 'encrypt')}
                  </button>
                </div>
              </section>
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
                <div className="filecard-meta">{t(language, 'encrypting')}</div>
              </div>
            </div>
            <ProgressBar
              percent={progress?.percent ?? 0}
              speedMbps={progress?.speedMbps ?? 0}
              etaSecs={progress?.etaSecs ?? 0}
            />
            <div className="progress-label">AES-256-GCM · Argon2id · Chunked AEAD</div>
            <button className="btn btn-danger" style={{ marginTop: 'var(--space-md)' }} onClick={cancelEncrypt}>取消</button>
          </div>
        );

      case 'unlock':
        return (
          <div className="view-container">
            <div className="mode-badge">🔓 {t(language, 'decryptMode')}</div>
            <div className="filecard">
              <div className="filecard-icon" style={{ color: 'var(--accent-primary)' }}>🔐</div>
              <div className="filecard-info">
                <div className="filecard-name">{file?.name}</div>
                <div className="filecard-meta">
                  AES-256-GCM · {credentialMode === 'keyfile' ? t(language, 'keyFileMode') : t(language, 'passwordMode')}
                  {keyFilePath ? ` · ${t(language, 'keyFileAttached')}` : ''}
                </div>
              </div>
              <button className="filecard-remove" onClick={reset}>✕</button>
            </div>
            <PasswordInput mode="decrypt" />
            <div className="output-directory">
              <div className="output-directory-copy">
                <div className="output-directory-label">{t(language, 'outputDir')}</div>
                <div className="output-directory-path">{decryptOutputDir ?? sourceDirectoryLabel(file?.path, t(language, 'sourceDir'))}</div>
              </div>
              <button className="btn btn-secondary" onClick={() => chooseOutputDir('decrypt')}>
                📁 {t(language, 'choose')}
              </button>
            </div>
            <div className="button-row" style={{ marginTop: 'var(--space-md)' }}>
              <button className="btn btn-primary btn-large" onClick={startDecrypt} disabled={!canDecrypt}>
                🔓 {t(language, 'decrypt')}
              </button>
              <button className="btn btn-secondary btn-large" onClick={reset}>
                {t(language, 'cancelDecrypt')}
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
                <div className="filecard-meta">{t(language, 'decrypting')}</div>
              </div>
            </div>
            <ProgressBar
              percent={progress?.percent ?? 0}
              speedMbps={progress?.speedMbps ?? 0}
              etaSecs={progress?.etaSecs ?? 0}
            />
            <button className="btn btn-danger" style={{ marginTop: 'var(--space-md)' }} onClick={cancelDecrypt}>取消</button>
          </div>
        );

      case 'result':
        return (
          <div className="view-container">
            <div className="result-icon success">✓</div>
            <div className="result-title">{t(language, 'done')}</div>
            <div className="result-subtitle">{file?.name}</div>
            <div className="button-row" style={{ marginTop: 'var(--space-lg)' }}>
              <button className="btn btn-primary" onClick={reset}>{t(language, 'continue')}</button>
            </div>
          </div>
        );
    }
  };

  return (
    <div className={`app-window ${theme}`}>
      <div className="titlebar" data-tauri-drag-region>
        <div className="titlebar-left" />
        <div className="titlebar-right">
          <button
            className="titlebar-btn"
            title={t(language, 'help')}
            onClick={() => addToast({ type: 'info', message: '帮助中心已列入 Phase 4，当前版本请按页面流程完成加密/解密。' })}
          >
            ?
          </button>
          <button
            className="titlebar-btn"
            title={t(language, 'language')}
            onClick={() => setLanguage(language === 'zh' ? 'en' : 'zh')}
          >
            {language === 'zh' ? '中' : 'EN'}
          </button>
          <button
            className="titlebar-btn"
            title={t(language, 'theme')}
            onClick={() => setTheme(theme === 'dark' ? 'light' : 'dark')}
          >
            {theme === 'dark' ? '☾' : '☀'}
          </button>
          <button
            className={`titlebar-btn notification-bell ${notificationPanelOpen ? 'active' : ''}`}
            title="通知历史"
            onClick={toggleNotificationPanel}
          >
            <svg className="bell-icon" viewBox="0 0 24 24" aria-hidden="true">
              <path d="M18 8a6 6 0 0 0-12 0c0 7-3 7-3 9h18c0-2-3-2-3-9" />
              <path d="M13.7 21a2 2 0 0 1-3.4 0" />
            </svg>
            {notificationHistory.length > 0 && (
              <span className="notification-dot">
                {notificationHistory.length > 9 ? '9+' : notificationHistory.length}
              </span>
            )}
          </button>
        </div>
      </div>

      {notificationPanelOpen && (
        <div className="notification-layer" onClick={toggleNotificationPanel}>
          <div className="notification-panel" onClick={(event) => event.stopPropagation()}>
            <div className="notification-panel-header">
              <div>
                <div className="notification-panel-title">通知历史</div>
                <div className="notification-panel-subtitle">最近 {Math.min(notificationVisibleCount, notificationHistory.length)} / {notificationHistory.length} 条</div>
              </div>
              <button className="btn btn-secondary btn-compact" onClick={clearNotifications}>
                清除通知
              </button>
            </div>
            <div className="notification-list">
              {notificationHistory.length === 0 ? (
                <div className="notification-empty">暂无通知</div>
              ) : notificationHistory.slice(0, notificationVisibleCount).map((item) => (
                <div className={`notification-item ${item.type}`} key={item.id}>
                  <div className="notification-item-main">
                    <div className="notification-message">{item.message}</div>
                    <div className="notification-time">
                      {new Date(item.createdAt).toLocaleTimeString([], { hour: '2-digit', minute: '2-digit' })}
                    </div>
                  </div>
                </div>
              ))}
            </div>
            {notificationVisibleCount < notificationHistory.length && (
              <button className="btn btn-secondary notification-more" onClick={showMoreNotifications}>
                查看更多
              </button>
            )}
          </div>
        </div>
      )}

      <div className="main-content">
        {renderContent()}
      </div>

      <ToastContainer toasts={toasts} onDismiss={removeToast} />
    </div>
  );
}

export default App;
