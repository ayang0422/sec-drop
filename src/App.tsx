import { useEffect, useState } from 'react';
import { invoke } from '@tauri-apps/api/core';
import { DropZone } from './components/DropZone';
import { ToastContainer } from './components/Toast';
import { useAppStore } from './store/app';

function App() {
  const [pingResult, setPingResult] = useState('');

  const toasts = useAppStore((s) => s.toasts);
  const removeToast = useAppStore((s) => s.removeToast);

  useEffect(() => {
    invoke<string>('ping', { message: 'hello' })
      .then((resp) => setPingResult(`Rust says: ${resp}`))
      .catch((err) => setPingResult(`IPC error: ${err}`));
  }, []);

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
        <DropZone />

        <div style={{
          position: 'absolute',
          bottom: '16px',
          left: '50%',
          transform: 'translateX(-50%)',
          fontSize: '13px',
          color: 'var(--text-secondary)',
          fontFamily: 'var(--font-mono)',
        }}>
          {pingResult || '正在连接 Rust 后端...'}
        </div>
      </div>

      <ToastContainer toasts={toasts} onDismiss={removeToast} />
    </div>
  );
}

export default App;
