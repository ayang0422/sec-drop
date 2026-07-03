import { useEffect } from 'react';
import { listen } from '@tauri-apps/api/event';
import { useAppStore } from '../store/app';

export function useFileDrop() {
  const setFile = useAppStore((s) => s.setFile);
  const setMode = useAppStore((s) => s.setMode);
  const setStatus = useAppStore((s) => s.setStatus);

  useEffect(() => {
    const setup = async () => {
      const unlisten = await listen<{ paths: string[] }>('tauri://drag-drop', (event) => {
        const paths = event.payload.paths;
        if (paths.length === 0) return;

        const firstPath = paths[0];
        const isEncFile = firstPath.endsWith('.enc');

        setFile({
          name: firstPath.split('/').pop() || firstPath,
          path: firstPath,
          size: 0,
          type: 'file',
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
