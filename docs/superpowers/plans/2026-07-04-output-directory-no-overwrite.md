# Output Directory and No-Overwrite Implementation Plan

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:subagent-driven-development (recommended) or superpowers:executing-plans to implement this plan task-by-task. Steps use checkbox (`- [ ]`) syntax for tracking.

**Goal:** Let encrypt and decrypt choose an output directory while never overwriting an existing output file.

**Architecture:** Keep the overwrite protection in the Tauri command layer so every UI path gets the same behavior. React stores one optional output directory per mode and passes it to Rust; docs and the prototype mirror the shipped interaction.

**Tech Stack:** React 19, Zustand, Tauri v2 dialog plugin, Rust 2021.

## Global Constraints

- Default output directory remains the source file directory when the user does not choose one.
- Existing files are preserved by appending browser-style suffixes: `name.ext`, `name (1).ext`, `name (2).ext`.
- Toast notifications render below the titlebar controls.
- Design docs and `docs/design/phase0-prototype.html` stay aligned with React behavior.

---

### Task 1: Design Sync

**Files:**
- Modify: `docs/design/DESIGN.md`
- Modify: `docs/design/phase0-prototype.html`

**Interfaces:**
- Produces: visible prototype rows labeled `输出目录` and Toast position rule `titlebar 下方`.

- [ ] Update Toast guidance to titlebar-below right positioning.
- [ ] Add encrypt and decrypt output directory controls to the prototype.
- [ ] Change decrypt CTA copy from `原路解密` to `解密`.

### Task 2: Tauri Output Paths

**Files:**
- Modify: `src-tauri/src/commands.rs`

**Interfaces:**
- Produces: `available_output_path(candidate: &Path) -> PathBuf`.
- Produces: `encrypt_file(..., output_dir: Option<String>)`.

- [ ] Write failing Rust tests for browser-style suffixes and output directory routing.
- [ ] Implement `candidate_with_index` and `available_output_path`.
- [ ] Use the helper for encrypted files, decrypted files, and credential files.

### Task 3: React Directory Picker

**Files:**
- Modify: `src/store/app.ts`
- Modify: `src/App.tsx`
- Modify: `src/hooks/useEncrypt.ts`
- Modify: `src/hooks/useDecrypt.ts`
- Modify: `src/styles/layout.css`

**Interfaces:**
- Consumes: Tauri `encrypt_file` accepts `outputDir`.
- Produces: `encryptOutputDir` and `decryptOutputDir` store fields.

- [ ] Add output directory state and reset behavior.
- [ ] Add Tauri dialog directory picker rows to configure and unlock views.
- [ ] Pass selected output directories to `encrypt_file` and `decrypt_file`.
- [ ] Move Toast container below the titlebar.

### Task 4: Verification

**Files:**
- Verify all touched code and docs.

- [ ] Run targeted Rust tests for output path helpers.
- [ ] Run full Rust tests.
- [ ] Run TypeScript/Vite build.
- [ ] Run formatting and whitespace checks.
