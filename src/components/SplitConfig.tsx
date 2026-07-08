import React, { useEffect, useState } from 'react';

interface SplitConfigProps {
  enabled: boolean;
  volumeSizeMb: number;
  defaultExpanded: boolean;
  disabled?: boolean;
  disabledReason?: string;
  onToggle: (enabled: boolean) => void;
  onChangeSize: (sizeMb: number) => void;
}

const sizeOptions = [
  { value: 500, label: '500 MB' },
  { value: 1000, label: '1 GB' },
  { value: 2000, label: '2 GB' },
];

export const SplitConfig: React.FC<SplitConfigProps> = ({
  enabled,
  volumeSizeMb,
  defaultExpanded,
  disabled = false,
  disabledReason,
  onToggle,
  onChangeSize,
}) => {
  const [expanded, setExpanded] = useState(defaultExpanded);

  useEffect(() => {
    if (defaultExpanded) setExpanded(true);
  }, [defaultExpanded]);

  return (
    <section className="split-config">
      <button
        className="advanced-settings-toggle"
        type="button"
        aria-expanded={expanded}
        onClick={() => setExpanded((value) => !value)}
      >
        <span>高级设置</span>
        <span className="advanced-settings-summary">
          {disabled ? '不可用' : enabled ? `分卷 ${sizeOptions.find((option) => option.value === volumeSizeMb)?.label}` : '可选'}
        </span>
        <span className="advanced-settings-chevron">{expanded ? '⌃' : '⌄'}</span>
      </button>

      {expanded && (
        <div className="advanced-settings-panel">
          <div className="split-toggle">
            <span className="split-toggle-label">云同步分卷优化</span>
            <label className="toggle-switch">
              <input
                type="checkbox"
                checked={enabled}
                disabled={disabled}
                onChange={(e) => onToggle(e.target.checked)}
              />
              <span className="toggle-slider" />
            </label>
          </div>

          {enabled && (
            <div className="split-size-options" aria-label="分卷大小">
              {sizeOptions.map((option) => (
                <button
                  key={option.value}
                  type="button"
                  className={`split-size-option ${volumeSizeMb === option.value ? 'active' : ''}`}
                  disabled={disabled}
                  onClick={() => onChangeSize(option.value)}
                >
                  {option.label}
                </button>
              ))}
            </div>
          )}

          <div className={`split-hint ${disabled ? 'is-warning' : ''}`}>
            {disabled && disabledReason ? disabledReason : '降低上传失败后的重试粒度，修改源文件后需要重新上传所有分卷。'}
          </div>
        </div>
      )}
    </section>
  );
};
