import React from 'react';
import { useAppStore } from '../store/app';
import { formatFileSize } from '../lib/formatFileSize';
import { t } from '../lib/i18n';

export const DropZone: React.FC = () => {
  const status = useAppStore((s) => s.status);
  const file = useAppStore((s) => s.file);
  const language = useAppStore((s) => s.language);
  if (status !== 'idle') return null;
  return (
    <div className="dropzone" role="button" tabIndex={0}>
      <div className="dropzone-icon">📁</div>
      <div className="dropzone-title">{file ? file.name : t(language, 'dropTitle')}</div>
      <div className="dropzone-subtitle">{file ? formatFileSize(file.size) : t(language, 'dropSubtitle')}</div>
      <div className="dropzone-hint">{t(language, 'dropHint')}</div>
    </div>
  );
};
