import React from 'react';

interface PasswordInputProps {
  value: string;
  onChange: (value: string) => void;
  showStrength?: boolean;
  placeholder?: string;
}

export const PasswordInput: React.FC<PasswordInputProps> = ({
  value,
  onChange,
  showStrength = false,
  placeholder = '输入密码...',
}) => {
  return (
    <div className="password-section">
      <div className="password-wrapper">
        <input
          type="password"
          className="password-input"
          value={value}
          onChange={(e) => onChange(e.target.value)}
          placeholder={placeholder}
        />
        <button className="password-toggle" tabIndex={-1} aria-label="Toggle password visibility">
          👁
        </button>
      </div>
      {showStrength && (
        <>
          <div className="strength-meter">
            {[0, 1, 2, 3].map((i) => (
              <div key={i} className="strength-segment" />
            ))}
          </div>
          <div className="strength-label" />
        </>
      )}
    </div>
  );
};
