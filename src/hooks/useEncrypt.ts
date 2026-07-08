import { useCallback } from 'react';
import { invoke } from '@tauri-apps/api/core';
import { listen } from '@tauri-apps/api/event';
import { useAppStore } from '../store/app';
import { toTauriSplitConfig } from '../lib/encryptPayload';

interface EncryptProgressEvent {
  bytesProcessed: number;
  totalBytes: number;
}

export function useEncrypt() {
  const file = useAppStore((s) => s.file);
  const password = useAppStore((s) => s.password);
  const credentialMode = useAppStore((s) => s.credentialMode);
  const savePasswordFile = useAppStore((s) => s.savePasswordFile);
  const outputDir = useAppStore((s) => s.encryptOutputDir);
  const splitConfig = useAppStore((s) => s.splitConfig);
  const setStatus = useAppStore((s) => s.setStatus);
  const setProgress = useAppStore((s) => s.setProgress);
  const addToast = useAppStore((s) => s.addToast);

  const canEncrypt = credentialMode === 'keyfile' || password.length >= 8;

  const startEncrypt = useCallback(async () => {
    if (!file || !canEncrypt) return;
    setStatus('encrypting');
    setProgress({ percent: 0, speedMbps: 0, etaSecs: 0 });
    const startedAt = performance.now();
    const unlisten = await listen<EncryptProgressEvent>('encrypt-progress', (event) => {
      const { bytesProcessed, totalBytes } = event.payload;
      const elapsedSecs = Math.max((performance.now() - startedAt) / 1000, 0.001);
      const speedMbps = bytesProcessed / 1_000_000 / elapsedSecs;
      const remainingBytes = Math.max(totalBytes - bytesProcessed, 0);
      const etaSecs = speedMbps > 0 ? remainingBytes / 1_000_000 / speedMbps : 0;
      setProgress({
        percent: totalBytes > 0 ? (bytesProcessed / totalBytes) * 100 : 100,
        speedMbps,
        etaSecs,
      });
    });
    try {
      const result = await invoke<string>('encrypt_file', {
        path: file.path,
        password: credentialMode === 'password' ? password : null,
        keyfilePath: null,
        splitConfig: toTauriSplitConfig(splitConfig),
        savePasswordFile: credentialMode === 'password' ? savePasswordFile : false,
        outputDir,
      });
      addToast({ type: 'success', message: `加密完成: ${result}` });
      setProgress({ percent: 100, speedMbps: 0, etaSecs: 0 });
      setStatus('result');
    } catch (err) {
      addToast({ type: 'error', message: `加密失败: ${String(err)}` });
      setProgress(null);
      setStatus('configure');
    } finally {
      unlisten();
    }
  }, [file, password, credentialMode, splitConfig, savePasswordFile, outputDir, canEncrypt, setStatus, setProgress, addToast]);

  return { startEncrypt, canEncrypt };
}
