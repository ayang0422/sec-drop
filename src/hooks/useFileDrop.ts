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

  useEffect(() => {
    const setup = async () => {
      const unlisten = await listen<{ paths: string[] }>('tauri://drag-drop', async (event) => {
        const paths = event.payload.paths;
        if (paths.length === 0) return;

        const firstPath = paths[0];
        const isEncFile = firstPath.endsWith('.enc');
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
          setStatus('unlock');
        } else {
          setMode('encrypt');
          setStatus('configure');
        }
      });

      return unlisten;
    };

    const cleanup = setup();
    return () => {
      cleanup.then((fn) => fn && fn());
    };
  }, [setFile, setMode, setStatus]);
}
