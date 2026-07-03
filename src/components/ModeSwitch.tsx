import React from 'react';

interface ModeSwitchProps {
  activeMode: 'encrypt' | 'decrypt';
  onChange: (mode: 'encrypt' | 'decrypt') => void;
}

export const ModeSwitch: React.FC<ModeSwitchProps> = ({ activeMode, onChange }) => {
  return (
    <div className="mode-switch">
      <button
        className={`mode-btn ${activeMode === 'encrypt' ? 'active' : ''}`}
        onClick={() => onChange('encrypt')}
      >
        🔒 加密
      </button>
      <button
        className={`mode-btn ${activeMode === 'decrypt' ? 'active' : ''}`}
        onClick={() => onChange('decrypt')}
      >
        🔓 解密
      </button>
    </div>
  );
};
