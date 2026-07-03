import { useCallback } from 'react';
import { invoke } from '@tauri-apps/api/core';
import { useAppStore } from '../store/app';
import { toTauriSplitConfig } from '../lib/encryptPayload';

export function useEncrypt() {
  const file = useAppStore((s) => s.file);
  const password = useAppStore((s) => s.password);
  const passwordSaved = useAppStore((s) => s.passwordSaved);
  const splitConfig = useAppStore((s) => s.splitConfig);
  const setStatus = useAppStore((s) => s.setStatus);
  const addToast = useAppStore((s) => s.addToast);

  const canEncrypt = password.length >= 8 && passwordSaved;

  const startEncrypt = useCallback(async () => {
    if (!file || !canEncrypt) return;
    setStatus('encrypting');
    try {
      const result = await invoke<string>('encrypt_file', {
        path: file.path,
        password,
        keyfilePath: null,
        splitConfig: toTauriSplitConfig(splitConfig),
      });
      addToast({ type: 'success', message: `加密完成: ${result}` });
      setStatus('result');
    } catch (err) {
      addToast({ type: 'error', message: `加密失败: ${String(err)}` });
      setStatus('configure');
    }
  }, [file, password, splitConfig, canEncrypt, setStatus, addToast]);

  return { startEncrypt, canEncrypt };
}
