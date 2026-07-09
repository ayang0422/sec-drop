import { useCallback, useRef } from 'react';
import { invoke } from '@tauri-apps/api/core';
import { listen } from '@tauri-apps/api/event';
import { useAppStore } from '../store/app';

interface DecryptProgressEvent {
  bytesProcessed: number;
  totalBytes: number;
}

const SPLIT_FOLDER_DECRYPT_MESSAGE = '分卷文件解密需要选择加密后的文件夹进行才能进行解密';

function formatDecryptError(err: unknown) {
  const message = String(err);
  if (message.includes('Missing split volumes') || message.includes('请拖入完整分卷文件夹')) {
    return SPLIT_FOLDER_DECRYPT_MESSAGE;
  }
  return message;
}

export function useDecrypt() {
  const canceledRef = useRef(false);
  const file = useAppStore((s) => s.file);
  const password = useAppStore((s) => s.password);
  const credentialMode = useAppStore((s) => s.credentialMode);
  const keyFilePath = useAppStore((s) => s.keyFilePath);
  const outputDir = useAppStore((s) => s.decryptOutputDir);
  const setStatus = useAppStore((s) => s.setStatus);
  const setProgress = useAppStore((s) => s.setProgress);
  const addToast = useAppStore((s) => s.addToast);
  const reset = useAppStore((s) => s.reset);

  const startDecrypt = useCallback(async () => {
    if (!file) return;
    canceledRef.current = false;
    setStatus('decrypting');
    setProgress({ percent: 0, speedMbps: 0, etaSecs: 0 });
    const startedAt = performance.now();
    const unlisten = await listen<DecryptProgressEvent>('decrypt-progress', (event) => {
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
      const result = await invoke<string>('decrypt_file', {
        path: file.path,
        password: credentialMode === 'password' ? password || null : null,
        keyfilePath: credentialMode === 'keyfile' ? keyFilePath : null,
        outputDir,
      });
      if (canceledRef.current) {
        setProgress(null);
        return;
      }
      setProgress({ percent: 100, speedMbps: 0, etaSecs: 0 });
      addToast({ type: 'success', message: `解密完成: ${result}` });
      setStatus('result');
    } catch (err) {
      if (canceledRef.current || String(err).includes('Operation canceled')) {
        addToast({ type: 'info', message: '已取消解密' });
        setProgress(null);
        return;
      }
      addToast({ type: 'error', message: `解密失败: ${formatDecryptError(err)}` });
      setProgress(null);
      setStatus('unlock');
    } finally {
      unlisten();
    }
  }, [file, password, credentialMode, keyFilePath, outputDir, setStatus, setProgress, addToast]);

  const cancelDecrypt = useCallback(async () => {
    canceledRef.current = true;
    try {
      await invoke('cancel_current_operation');
    } finally {
      setProgress(null);
      reset();
    }
  }, [setProgress, reset]);

  return { startDecrypt, cancelDecrypt };
}
