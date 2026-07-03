import React from 'react';

interface SplitConfigProps {
  enabled: boolean;
  volumeSizeMb: number;
  onToggle: (enabled: boolean) => void;
  onChangeSize: (sizeMb: number) => void;
}

export const SplitConfig: React.FC<SplitConfigProps> = ({
  enabled,
  volumeSizeMb,
  onToggle,
  onChangeSize,
}) => {
  return (
    <div className="split-config">
      <div className="split-toggle">
        <span className="split-toggle-label">☁️ 启用云同步分卷优化</span>
        <label className="toggle-switch">
          <input
            type="checkbox"
            checked={enabled}
            onChange={(e) => onToggle(e.target.checked)}
          />
          <span className="toggle-slider" />
        </label>
      </div>
      {enabled && (
        <>
          <div className="split-options">
            <select
              className="split-select"
              value={volumeSizeMb}
              onChange={(e) => onChangeSize(Number(e.target.value))}
            >
              <option value={500}>500 MB</option>
              <option value={1000}>1 GB</option>
              <option value={2000}>2 GB</option>
            </select>
          </div>
          <div className="split-hint">
            💡 分卷可降低云盘上传失败后的重试粒度。不保证源文件局部修改后只重传对应分卷。
          </div>
        </>
      )}
    </div>
  );
};
