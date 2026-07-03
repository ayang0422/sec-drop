import React from 'react';

interface ProgressBarProps {
  percent: number;
  speedMbps: number;
  etaSecs: number;
  label?: string;
}

export const ProgressBar: React.FC<ProgressBarProps> = ({
  percent,
  speedMbps,
  etaSecs,
  label,
}) => {
  return (
    <div className="progress-section">
      <div className="progress-track">
        <div
          className="progress-fill"
          style={{ width: `${Math.min(percent, 100)}%` }}
        />
      </div>
      <div className="progress-stats">
        <div className="progress-stat">
          <span className="progress-stat-value">{Math.round(percent)}%</span>
          <span style={{ fontSize: '11px', color: 'var(--text-muted)' }}>进度</span>
        </div>
        <div className="progress-stat">
          <span className="progress-stat-value">{Math.round(speedMbps)}</span>
          <span style={{ fontSize: '11px', color: 'var(--text-muted)' }}>MB/s</span>
        </div>
        <div className="progress-stat">
          <span className="progress-stat-value">
            {etaSecs < 60 ? `${Math.round(etaSecs)} 秒` : `${Math.round(etaSecs / 60)} 分钟`}
          </span>
          <span style={{ fontSize: '11px', color: 'var(--text-muted)' }}>剩余时间</span>
        </div>
      </div>
      {label && <div className="progress-label">{label}</div>}
    </div>
  );
};
