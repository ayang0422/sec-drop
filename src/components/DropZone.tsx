import React from 'react';
import { useAppStore } from '../store/app';
import { formatFileSize } from '../lib/formatFileSize';

export const DropZone: React.FC = () => {
  const status = useAppStore((s) => s.status);
  const file = useAppStore((s) => s.file);
  if (status !== 'idle') return null;
  return (
    <div className="dropzone" role="button" tabIndex={0}>
      <div className="dropzone-icon">📁</div>
      <div className="dropzone-title">{file ? file.name : '拖入文件或文件夹开始加密'}</div>
      <div className="dropzone-subtitle">{file ? formatFileSize(file.size) : '支持任意文件类型和大小'}</div>
      <div className="dropzone-hint">端到端加密 · 零知识架构 · 完全本地运行</div>
    </div>
  );
};
