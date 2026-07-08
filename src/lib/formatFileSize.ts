const UNITS = ['bytes', 'KB', 'MB', 'GB', 'TB'] as const;

export function formatFileSize(bytes: number): string {
  if (!Number.isFinite(bytes) || bytes <= 0) return '0 bytes';

  let value = bytes;
  let unitIndex = 0;
  while (value >= 1000 && unitIndex < UNITS.length - 1) {
    value /= 1000;
    unitIndex += 1;
  }

  if (unitIndex === 0) return `${Math.round(value)} bytes`;
  return `${value.toFixed(value >= 10 ? 1 : 2)} ${UNITS[unitIndex]}`;
}
