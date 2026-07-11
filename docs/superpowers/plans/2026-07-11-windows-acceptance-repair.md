# Windows Acceptance Repair Implementation Plan

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:executing-plans to implement this plan task-by-task. Steps use checkbox (`- [ ]`) syntax for tracking.

**Goal:** Make the decrypt tests portable to Windows and create an installable NSIS `.exe` for manual acceptance.

**Architecture:** The test-only `test_path` helper will derive all fixture paths from the operating system temporary directory rather than a Unix-only absolute path. Packaging remains configuration-free: Tauri is invoked with the NSIS bundle override so the WiX-dependent MSI path is skipped.

**Tech Stack:** Rust 2021, Tauri 2, Cargo, Node.js/npm, NSIS bundle target, Visual Studio 2022 Build Tools.

## Global Constraints

- Do not change encryption or decryption production behavior.
- Do not change the MSI target or the Tauri bundle identifier.
- Validate on Windows with the x64 Visual C++ developer environment.
- Deliver an NSIS installer `.exe` under `src-tauri/target/debug/bundle/nsis/`.

---

### Task 1: Make decrypt fixture paths platform-neutral

**Files:**
- Modify: `src-tauri/src/crypto/decrypt.rs:297-299`
- Test: `src-tauri/src/crypto/decrypt.rs:578-605`

**Interfaces:**
- Consumes: `std::env::temp_dir() -> PathBuf`.
- Produces: `test_path(name: &str) -> String`, returning a unique fixture path usable by `fs::write` on Windows and Unix-like hosts.

- [ ] **Step 1: Confirm the existing test fails on Windows**

Run from `src-tauri` inside the x64 Visual C++ environment:

```powershell
cargo test crypto::decrypt::tests::test_decrypt_chunk_integrity --lib
```

Expected: FAIL at `fs::write(&input, &data)` with Windows error code 3 because `/tmp` does not exist.

- [ ] **Step 2: Change only the test helper**

Replace the helper body with:

```rust
fn test_path(name: &str) -> String {
    std::env::temp_dir()
        .join(format!("secdrop_{}", name))
        .to_string_lossy()
        .into_owned()
}
```

- [ ] **Step 3: Verify the targeted regression test passes**

Run:

```powershell
cargo test crypto::decrypt::tests::test_decrypt_chunk_integrity --lib
```

Expected: PASS with one test passed and zero failed.

- [ ] **Step 4: Verify the complete Rust suite**

Run:

```powershell
cargo test
```

Expected: 43 tests passed and zero failed.

- [ ] **Step 5: Commit the repair**

```powershell
git add src-tauri/src/crypto/decrypt.rs
git commit -m "fix: use platform temp directory in decrypt tests"
```

### Task 2: Produce the Windows NSIS installer

**Files:**
- No source-file modifications.
- Artifact: `src-tauri/target/debug/bundle/nsis/*.exe`

**Interfaces:**
- Consumes: passing Rust suite, Node.js/npm, Tauri CLI, and Visual Studio x64 developer environment.
- Produces: an installable NSIS `.exe` for manual Windows acceptance.

- [ ] **Step 1: Verify the web production build**

Run from the repository root:

```powershell
npm run build
```

Expected: `tsc && vite build` exits 0.

- [ ] **Step 2: Build the NSIS debug installer**

Run from the repository root in the x64 Visual C++ environment:

```powershell
npm run tauri -- build --debug --bundles nsis
```

Expected: Tauri reports an NSIS installer path under `src-tauri/target/debug/bundle/nsis/` and exits 0.

- [ ] **Step 3: Verify the artifact exists**

Run:

```powershell
Get-ChildItem src-tauri/target/debug/bundle/nsis/*.exe
```

Expected: exactly one installer `.exe` with a non-zero length.
