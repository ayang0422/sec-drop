# SecureDrop Phase 0: Prototype & Interaction Design — Spec

**Date**: 2026-07-03
**Status**: Complete
**Deliverable**: `docs/design/phase0-prototype.html`

---

## Overview

Phase 0 delivers the complete UI prototype and interaction design for SecureDrop before any code is written. Per the [development roadmap](../plans/2026-06-16-securedrop-dev-roadmap.md), Phase 0 covers:

- **0.1 Low-fidelity wireframes** — All 12 screen states with visual fidelity per DESIGN.md tokens
- **0.2 Interactive prototype** — 6 key flows as click-through state transitions
- **0.3 Visual design system** — DESIGN.md tokens embedded as CSS custom properties with dark/light theme support

## Design Approach

**Single-page state machine prototype**: One self-contained HTML file that renders every screen state from the PRD, driven by a lightweight JS state machine. Dark mode is default, with CSS custom properties matching `docs/design/DESIGN.md` tokens exactly.

This directly mirrors what developers will build — React state → DOM transitions — so the prototype validates both UX flow and technical feasibility at once.

## Screen States (12 total)

| # | State | View ID | Description |
|---|-------|---------|-------------|
| 1 | **IDLE** | `view-idle` | Centered DropZone with dashed border, guide text, subtitle, footer hint |
| 2 | **DRAG-HOVER** | (CSS class on IDLE) | Border solid green + glow, icon scale-bounce, background deepens |
| 3 | **CONFIGURE (password)** | `view-configure` | FileCard + PasswordInput with strength meter + generate/copy buttons + credential gate + encrypt button |
| 4 | **CONFIGURE (split)** | `view-configure` | Same as #3 + split toggle, size dropdown, custom input, help text |
| 5 | **ENCRYPTING** | `view-encrypting` | FileCard + ProgressBar (% + MB/s + ETA) + cancel button + algorithm label |
| 6 | **RESULT (encrypt)** | `view-result-encrypt` | Green checkmark + heading + FileCard showing .enc + [打开文件夹] + [继续加密] |
| 7 | **UNLOCK (password)** | `view-unlock` | Mode badge + FileCard + PasswordInput + [原路解密] + [解密到...] + divider + key file drop zone |
| 8 | **UNLOCK (key file)** | `view-unlock` | Same as #7 with key file drop interaction active |
| 9 | **DECRYPTING** | `view-decrypting` | Same layout as #5, heading "正在解密..." |
| 10 | **RESULT (decrypt)** | `view-result-decrypt` | Same layout as #6, heading "解密完成！", shows original file |
| 11 | **ERROR** | (toast system) | Red/yellow toasts: wrong password, corrupted file, disk full, missing split volumes, key mismatch |
| 12 | **LIGHT THEME** | (CSS `.light` class) | All 11 states render correctly with light theme tokens |

## Interactive Flows (6 flows)

| Flow | Path | Demo Trigger |
|------|------|-------------|
| **F1: 密码加密** | IDLE → drag file → CONFIGURE → encrypt → ENCRYPTING → RESULT | `demoFlow('encrypt-password')` |
| **F2: 密码解密** | IDLE → drag .enc → UNLOCK → decrypt → DECRYPTING → RESULT | `demoFlow('decrypt-password')` |
| **F3: 密钥文件解密** | IDLE → drag .enc + .key → auto-match → DECRYPTING → RESULT | `demoFlow('decrypt-keyfile')` |
| **F4: 解密到指定位置** | UNLOCK → click [解密到...] → system dialog (simulated) → DECRYPTING → RESULT | `demoFlow('decrypt-custom')` |
| **F5: 文件夹加密** | IDLE → drag folder → "检测到文件夹" toast → CONFIGURE → ENCRYPTING → RESULT | `demoFlow('folder-encrypt')` |
| **F6: 分卷加密** | CONFIGURE → toggle split → select 1GB → encrypt → 同名前缀文件夹，内含 .enc.001/.002/.003 → RESULT | `demoFlow('split-encrypt')` |

## Visual Design System

All tokens sourced from `docs/design/DESIGN.md`:

### Colors
- **Dark theme** (default): `--bg-primary: #0d1117`, accent `#3fb950` (green, communicates security/success)
- **Light theme**: `--bg-primary: #ffffff`, accent `#2ea043`
- 17 semantic color tokens with dark/light dual-mode values
- Full token table in DESIGN.md §3

### Typography
- System font stack: `-apple-system, BlinkMacSystemFont, "Segoe UI", "Noto Sans", Helvetica, Arial, sans-serif`
- 6 levels: Display (18px/600), Body (14px/400), Caption (12px/400), Code (13px/500)
- Full spec in DESIGN.md §4

### Components
- **DropZone**: 620px max-width, dashed/solid border states, glow shadow on hover, icon bounce animation
- **PasswordInput**: 400px max-width, strength meter (4-segment bar), show/hide toggle
- **Button**: 4 variants (Primary/Secondary/Danger/Ghost), 40px default / 48px large
- **ProgressBar**: 8px height, animated fill, 3-column stats (%/MB/s/ETA)
- **Toast**: Top-right positioned, 320px width, auto-dismiss 3s, slide-in/out animation
- **FileCard**: Horizontal layout, icon + name + size + remove button

### Animations
| Element | Duration | Easing | Property |
|---------|----------|--------|----------|
| DropZone border | 200ms | ease-out | border-color, background, box-shadow |
| DropZone icon | 300ms | cubic-bezier bounce | transform: scale(1.15) |
| Toast slide-in | 300ms | ease-out | transform: translateX(100%) → 0 |
| Toast slide-out | 200ms | ease-in | transform: 0 → translateX(100%) |
| Progress fill | 400ms | ease-out | width |
| Button hover | 150ms | ease-out | background |
| Theme toggle | 300ms | ease | background, color |

## Prototype Architecture

```
phase0-prototype.html
├── <style> — DESIGN.md CSS tokens + component styles + animations
├── <body class="app-window">
│   ├── .titlebar — logo, title, theme toggle, help button
│   ├── .main-content — 7 view panels (position: absolute)
│   │   ├── #view-idle (active by default)
│   │   ├── #view-configure (file card + password + split config + encrypt button)
│   │   ├── #view-encrypting (file card + progress bar + cancel)
│   │   ├── #view-result-encrypt (checkmark + file card + actions)
│   │   ├── #view-unlock (file card + password + decrypt buttons + key file zone)
│   │   ├── #view-decrypting (file card + progress bar + cancel)
│   │   └── #view-result-decrypt (checkmark + file card + actions)
│   ├── .toast-container — positioned top-right, z-index 100
│   └── .flow-bar — demo navigation buttons
└── <script> — state machine, view transitions, progress simulation, toast system
```

### State Machine
```js
state = {
  currentView: 'idle',        // which view panel is active
  mode: 'encrypt',            // 'encrypt' | 'decrypt'
  credentialMode: 'password', // 'password' | 'keyfile'
  splitEnabled: false,
  splitSize: 1000,
  password: '',
  isFolder: false,
  theme: 'dark',
}
```

## Key Interaction Details

### Credential Gate (FR-04.5, FR-04.10)
- [加密] button is **disabled** until either:
  - User checks "我已保存密码" (for all passwords), OR
  - Password strength ≥ 3 (strong) — allows encryption without explicit save
- [复制密码] button enables after password is set (generated or typed)
- Gate prevents users from encrypting files they can never decrypt

### Automatic Mode Detection (FR-03.1)
- Clicking DropZone with "file" simulation → transitions to CONFIGURE (encrypt mode)
- Clicking DropZone with "enc" simulation → transitions to UNLOCK (decrypt mode)
- In production: Tauri DragDropEvent inspects file extension

### Split Volume Workflow (FR-05)
- Toggle reveals split size dropdown (500MB/1GB/2GB/custom)
- Help text explains split ≠ incremental sync
- Result screen shows a same-prefix split folder containing `.enc.001`, `.enc.002`, `.enc.003` when split enabled

### Error States (PRD §7)
- Wrong password → red toast "密码错误或文件已损坏 — AEAD tag 验证失败"
- Key file mismatch → red toast "此密钥文件与加密文件不匹配"
- Disk full → red toast with size requirements
- Missing split volumes → warning toast listing missing files
- 3 consecutive failures → toast "已尝试 3 次，请确认密码正确"

## Design Decisions

1. **Single HTML file over multi-file**: Phase 0 is a validation tool. One file means zero build step, instant browser preview, trivial sharing.
2. **CSS custom properties over CSS Modules**: DESIGN.md tokens map 1:1 to CSS variables. The React app will use the same approach.
3. **Simulated progress over real crypto**: Phase 0 validates UX flow, not encryption correctness. Real progress will come from Tauri events in Phase 2.
4. **Click simulation over real drag-drop**: Browser security prevents real file system drag-drop. Tauri's native DragDropEvent will replace this in implementation.
5. **Green accent (#3fb950)**: Communicate security/success; align with GitHub's design language familiar to target users.

## What's NOT in Scope

- Real file I/O or encryption — this is UX validation only
- Accessibility (screen reader, keyboard nav) — deferred to Phase 2 UI implementation
- i18n framework — demo is Chinese-only; English strings in Phase 3
- Windows/Linux title bar chrome — macOS-first for prototype
- Responsive/mobile layout — desktop-only app
- Real Tauri event integration — simulated via setTimeout

## Review Checklist

- [x] All 12 screen states visually represented
- [x] 6 interactive flows click-through functional
- [x] Dark/light theme toggle works across all states
- [x] Password strength meter updates in real-time
- [x] Credential gate (encrypt button disabled until saved)
- [x] Split config toggle reveals/hides options
- [x] Progress bar animates with %/MB/s/ETA
- [x] Toast notifications appear, auto-dismiss, can be manually closed
- [x] Error toasts for password mismatch, disk full, missing volumes
- [x] Color tokens match DESIGN.md exactly
- [x] Typography uses system font stack per DESIGN.md
- [x] Animations use specified durations and easings
