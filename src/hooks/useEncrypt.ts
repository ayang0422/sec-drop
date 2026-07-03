import { useCallback } from 'react';
import { invoke } from '@tauri-apps/api/core';
import { useAppStore } from '../store/app';

export function useEncrypt() {
  const setStatus = useAppStore((s) => s.setStatus);
  const setProgress = useAppStore((s) => s.setProgress);
  const addToast = useAppStore((s) => s.addToast);

  const startEncrypt = useCallback(async (
    path: string,
    password?: string,
    keyfilePath?: string,
  ) => {
    setStatus('encrypting');
    try {
      const result = await invoke<string>('encrypt_file', {
        path,
        password: password || null,
        keyfilePath: keyfilePath || null,
        splitConfig: null,
      });
      addToast({ type: 'success', message: `加密完成: ${result}` });
      setStatus('result');
    } catch (err) {
      addToast({ type: 'error', message: `加密失败: ${String(err)}` });
      setStatus('idle');
    }
  }, [setStatus, setProgress, addToast]);

  return { startEncrypt };
}
