import { useEffect } from 'react';
import { listen } from '@tauri-apps/api/event';
import { invoke } from '@tauri-apps/api/core';
import { useAppStore } from '../store/app';

interface PathInfo {
  size: number;
  isDirectory: boolean;
}

export function useFileDrop() {
  const setFile = useAppStore((s) => s.setFile);
  const setMode = useAppStore((s) => s.setMode);
  const setStatus = useAppStore((s) => s.setStatus);
  const setKeyFilePath = useAppStore((s) => s.setKeyFilePath);
  const setCredentialMode = useAppStore((s) => s.setCredentialMode);

  useEffect(() => {
    const setup = async () => {
      const unlisten = await listen<{ paths: string[] }>('tauri://drag-drop', async (event) => {
        const paths = event.payload.paths;
        if (paths.length === 0) return;

        const encPath = paths.find((path) => path.endsWith('.enc') || /\.\d{3}$/.test(path));
        const keyPath = paths.find((path) => path.endsWith('.key'));
        const firstPath = encPath ?? paths[0];
        const isEncFile = firstPath.endsWith('.enc') || /\.\d{3}$/.test(firstPath);
        let size = 0;
        let type: 'file' | 'directory' = 'file';

        try {
          const info = await invoke<PathInfo>('get_path_info', { path: firstPath });
          size = info.size;
          type = info.isDirectory ? 'directory' : 'file';
        } catch {
          size = 0;
          type = 'file';
        }

        setFile({
          name: firstPath.split('/').pop() || firstPath,
          path: firstPath,
          size,
          type,
        });

        if (isEncFile) {
          setMode('decrypt');
          setCredentialMode(keyPath ? 'keyfile' : 'password');
          setKeyFilePath(keyPath ?? null);
          setStatus('unlock');
        } else {
          setMode('encrypt');
          setCredentialMode('password');
          setKeyFilePath(null);
          setStatus('configure');
        }
      });

      return unlisten;
    };

    const cleanup = setup();
    return () => {
      cleanup.then((fn) => fn && fn());
    };
  }, [setFile, setMode, setStatus, setKeyFilePath, setCredentialMode]);
}
