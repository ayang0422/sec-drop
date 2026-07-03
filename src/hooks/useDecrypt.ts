import { useCallback } from 'react';
import { invoke } from '@tauri-apps/api/core';
import { useAppStore } from '../store/app';

export function useDecrypt() {
  const setStatus = useAppStore((s) => s.setStatus);
  const addToast = useAppStore((s) => s.addToast);

  const startDecrypt = useCallback(async (
    path: string,
    password?: string,
    keyfilePath?: string,
    outputDir?: string,
  ) => {
    setStatus('decrypting');
    try {
      const result = await invoke<string>('decrypt_file', {
        path,
        password: password || null,
        keyfilePath: keyfilePath || null,
        outputDir: outputDir || null,
      });
      addToast({ type: 'success', message: `解密完成: ${result}` });
      setStatus('result');
    } catch (err) {
      addToast({ type: 'error', message: `解密失败: ${String(err)}` });
      setStatus('idle');
    }
  }, [setStatus, addToast]);

  return { startDecrypt };
}
