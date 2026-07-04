import { useCallback } from 'react';
import { invoke } from '@tauri-apps/api/core';
import { useAppStore } from '../store/app';

export function useDecrypt() {
  const file = useAppStore((s) => s.file);
  const password = useAppStore((s) => s.password);
  const outputDir = useAppStore((s) => s.decryptOutputDir);
  const setStatus = useAppStore((s) => s.setStatus);
  const addToast = useAppStore((s) => s.addToast);

  const startDecrypt = useCallback(async () => {
    if (!file) return;
    setStatus('decrypting');
    try {
      const result = await invoke<string>('decrypt_file', { path: file.path, password: password || null, keyfilePath: null, outputDir });
      addToast({ type: 'success', message: `解密完成: ${result}` });
      setStatus('result');
    } catch (err) {
      addToast({ type: 'error', message: `解密失败: ${String(err)}` });
      setStatus('unlock');
    }
  }, [file, password, outputDir, setStatus, addToast]);

  return { startDecrypt };
}
