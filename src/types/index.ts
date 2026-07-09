export type AppStatus = 'idle' | 'configure' | 'encrypting' | 'decrypting' | 'result' | 'unlock';

export type AppMode = 'encrypt' | 'decrypt';

export type CredentialMode = 'password' | 'keyfile';

export type Theme = 'dark' | 'light';

export type Language = 'zh' | 'en';

export interface Toast {
  id: string;
  type: 'success' | 'error' | 'warning' | 'info';
  message: string;
  createdAt?: number;
}

export interface NotificationRecord {
  id: string;
  type: Toast['type'];
  message: string;
  createdAt: number;
}

export interface ProgressPayload {
  percent: number;
  speedMbps: number;
  etaSecs: number;
}

export interface FileInfo {
  name: string;
  path: string;
  size: number;
  type: 'file' | 'directory';
}

export interface SplitConfig {
  enabled: boolean;
  volumeSizeMb: number;
}
