import { create } from 'zustand';
import type { AppStatus, AppMode, Theme, Toast, FileInfo, SplitConfig, CredentialMode, ProgressPayload, Language } from '../types';

interface AppState {
  status: AppStatus;
  mode: AppMode;
  theme: Theme;
  language: Language;
  credentialMode: CredentialMode;
  file: FileInfo | null;
  keyFilePath: string | null;
  password: string;
  passwordScore: number;
  savePasswordFile: boolean;
  encryptOutputDir: string | null;
  decryptOutputDir: string | null;
  splitConfig: SplitConfig;
  progress: ProgressPayload | null;
  toasts: Toast[];

  setStatus: (status: AppStatus) => void;
  setMode: (mode: AppMode) => void;
  setTheme: (theme: Theme) => void;
  setLanguage: (language: Language) => void;
  setCredentialMode: (cm: CredentialMode) => void;
  setFile: (file: FileInfo | null) => void;
  setKeyFilePath: (path: string | null) => void;
  setPassword: (pw: string) => void;
  setPasswordScore: (score: number) => void;
  setSavePasswordFile: (save: boolean) => void;
  setEncryptOutputDir: (dir: string | null) => void;
  setDecryptOutputDir: (dir: string | null) => void;
  setSplitConfig: (config: Partial<SplitConfig>) => void;
  setProgress: (progress: ProgressPayload | null) => void;
  addToast: (toast: Omit<Toast, 'id'>) => void;
  removeToast: (id: string) => void;
  reset: () => void;
}

const initialState = {
  status: 'idle' as AppStatus,
  mode: 'encrypt' as AppMode,
  theme: 'dark' as Theme,
  language: 'zh' as Language,
  credentialMode: 'password' as CredentialMode,
  file: null,
  keyFilePath: null,
  password: '',
  passwordScore: 0,
  savePasswordFile: false,
  encryptOutputDir: null,
  decryptOutputDir: null,
  splitConfig: { enabled: false, volumeSizeMb: 1000 },
  progress: null,
  toasts: [],
};

export const useAppStore = create<AppState>((set) => ({
  ...initialState,

  setStatus: (status) => set({ status }),
  setMode: (mode) => set({ mode }),
  setTheme: (theme) => set({ theme }),
  setLanguage: (language) => set({ language }),
  setCredentialMode: (credentialMode) => set({ credentialMode }),
  setFile: (file) => set({ file }),
  setKeyFilePath: (keyFilePath) => set({ keyFilePath }),
  setPassword: (password) => set({ password }),
  setPasswordScore: (passwordScore) => set({ passwordScore }),
  setSavePasswordFile: (savePasswordFile) => set({ savePasswordFile }),
  setEncryptOutputDir: (encryptOutputDir) => set({ encryptOutputDir }),
  setDecryptOutputDir: (decryptOutputDir) => set({ decryptOutputDir }),
  setSplitConfig: (config) =>
    set((state) => ({ splitConfig: { ...state.splitConfig, ...config } })),
  setProgress: (progress) => set({ progress }),
  addToast: (toast) =>
    set((state) => ({
      toasts: [
        ...state.toasts,
        { ...toast, id: crypto.randomUUID() },
      ],
    })),
  removeToast: (id) =>
    set((state) => ({
      toasts: state.toasts.filter((t) => t.id !== id),
    })),
  reset: () => set(initialState),
}));
