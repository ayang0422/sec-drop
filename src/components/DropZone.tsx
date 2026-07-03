import React from 'react';

interface DropZoneProps {
  onFilesDropped?: (paths: string[]) => void;
}

export const DropZone: React.FC<DropZoneProps> = ({ onFilesDropped: _onFilesDropped }) => {
  return (
    <div className="dropzone" role="button" tabIndex={0}>
      <div className="dropzone-icon">📁</div>
      <div className="dropzone-title">拖入文件或文件夹开始加密</div>
      <div className="dropzone-subtitle">支持任意文件类型和大小</div>
      <div className="dropzone-hint">🔒 端到端加密 · 零知识架构 · 完全本地运行</div>
    </div>
  );
};
