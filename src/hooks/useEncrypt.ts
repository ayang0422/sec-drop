import { useCallback, useRef } from 'react';
import { invoke } from '@tauri-apps/api/core';
import { listen } from '@tauri-apps/api/event';
import { useAppStore } from '../store/app';
import { toTauriSplitConfig } from '../lib/encryptPayload';

interface EncryptProgressEvent {
  bytesProcessed: number;
  totalBytes: number;
}

function baseName(path: string) {
  const normalized = path.trim().replace(/\\/g, '/');
  const trimmed = normalized.endsWith('/') ? normalized.slice(0, -1) : normalized;
  return trimmed.split('/').pop() || trimmed;
}

function parentFolderName(path: string) {
  const normalized = path.trim().replace(/\\/g, '/');
  const parent = normalized.slice(0, normalized.lastIndexOf('/'));
  return baseName(parent || normalized);
}

function formatEncryptSuccess(result: string, splitEnabled: boolean) {
  const lines = result.split(/\r?\n/).map((line) => line.trim()).filter(Boolean);
  if (splitEnabled && lines.length > 0) {
    return `分卷加密完成: ${parentFolderName(lines[0])}`;
  }
  return `加密完成: ${baseName(lines[0] ?? result)}`;
}

export function useEncrypt() {
  const canceledRef = useRef(false);
  const file = useAppStore((s) => s.file);
  const password = useAppStore((s) => s.password);
  const credentialMode = useAppStore((s) => s.credentialMode);
  const savePasswordFile = useAppStore((s) => s.savePasswordFile);
  const outputDir = useAppStore((s) => s.encryptOutputDir);
  const splitConfig = useAppStore((s) => s.splitConfig);
  const setStatus = useAppStore((s) => s.setStatus);
  const setProgress = useAppStore((s) => s.setProgress);
  const addToast = useAppStore((s) => s.addToast);
  const reset = useAppStore((s) => s.reset);

  const canEncrypt = credentialMode === 'keyfile' || password.length >= 8;

  const startEncrypt = useCallback(async () => {
    if (!file || !canEncrypt) return;
    canceledRef.current = false;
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
      if (canceledRef.current) {
        setProgress(null);
        return;
      }
      addToast({ type: 'success', message: formatEncryptSuccess(result, splitConfig.enabled) });
      setProgress({ percent: 100, speedMbps: 0, etaSecs: 0 });
      setStatus('result');
    } catch (err) {
      if (canceledRef.current || String(err).includes('Operation canceled')) {
        addToast({ type: 'info', message: '已取消加密' });
        setProgress(null);
        return;
      }
      addToast({ type: 'error', message: `加密失败: ${String(err)}` });
      setProgress(null);
      setStatus('configure');
    } finally {
      unlisten();
    }
  }, [file, password, credentialMode, splitConfig, savePasswordFile, outputDir, canEncrypt, setStatus, setProgress, addToast]);

  const cancelEncrypt = useCallback(async () => {
    canceledRef.current = true;
    try {
      await invoke('cancel_current_operation');
    } finally {
      setProgress(null);
      reset();
    }
  }, [setProgress, reset]);

  return { startEncrypt, cancelEncrypt, canEncrypt };
}
