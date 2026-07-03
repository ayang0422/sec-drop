import type { SplitConfig } from '../types';

export interface TauriSplitConfig {
  enabled: boolean;
  volume_size_mb: number;
}

export function toTauriSplitConfig(config: SplitConfig): TauriSplitConfig | null {
  if (!config.enabled) return null;

  return {
    enabled: true,
    volume_size_mb: config.volumeSizeMb,
  };
}
