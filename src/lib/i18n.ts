import type { Language } from '../types';

type MessageKey =
  | 'help'
  | 'theme'
  | 'language'
  | 'dropTitle'
  | 'dropSubtitle'
  | 'dropHint'
  | 'encrypt'
  | 'decrypt'
  | 'decryptMode'
  | 'choose'
  | 'outputDir'
  | 'sourceDir'
  | 'encrypting'
  | 'decrypting'
  | 'done'
  | 'continue'
  | 'cancelDecrypt'
  | 'folderArchiveHint'
  | 'keyFileAttached'
  | 'keyFileMissing'
  | 'passwordMode'
  | 'keyFileMode';

const messages: Record<Language, Record<MessageKey, string>> = {
  zh: {
    help: '帮助',
    theme: '切换主题',
    language: '切换语言',
    dropTitle: '拖入文件或文件夹开始加密',
    dropSubtitle: '支持任意文件类型、文件夹和分卷',
    dropHint: '端到端加密 · 零知识架构 · 完全本地运行',
    encrypt: '加密',
    decrypt: '解密',
    decryptMode: '解密模式',
    choose: '选择',
    outputDir: '输出目录',
    sourceDir: '源文件所在目录',
    encrypting: '正在加密...',
    decrypting: '正在解密...',
    done: '操作完成',
    continue: '继续',
    cancelDecrypt: '放弃解密',
    folderArchiveHint: '检测到文件夹，将执行内存 tar 打包后加密',
    keyFileAttached: '已附加 .key 密钥文件',
    keyFileMissing: '请同时拖入 .key 密钥文件',
    passwordMode: '密码模式',
    keyFileMode: '.key 模式',
  },
  en: {
    help: 'Help',
    theme: 'Toggle theme',
    language: 'Toggle language',
    dropTitle: 'Drop a file or folder to encrypt',
    dropSubtitle: 'Supports files, folders, and split volumes',
    dropHint: 'End-to-end encryption · zero knowledge · fully local',
    encrypt: 'Encrypt',
    decrypt: 'Decrypt',
    decryptMode: 'Decrypt mode',
    choose: 'Choose',
    outputDir: 'Output directory',
    sourceDir: 'Source directory',
    encrypting: 'Encrypting...',
    decrypting: 'Decrypting...',
    done: 'Operation complete',
    continue: 'Continue',
    cancelDecrypt: 'Cancel decrypt',
    folderArchiveHint: 'Folder detected; SecureDrop will tar in memory before encryption',
    keyFileAttached: '.key file attached',
    keyFileMissing: 'Drop the matching .key file as well',
    passwordMode: 'Password',
    keyFileMode: '.key file',
  },
};

export function t(language: Language, key: MessageKey): string {
  return messages[language][key];
}
