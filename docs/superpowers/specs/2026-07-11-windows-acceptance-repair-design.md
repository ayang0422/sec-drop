# Windows Acceptance Repair Design

## Goal

Make the Rust crypto test suite portable to Windows and produce an installable Windows `.exe` for manual acceptance.

## Scope

- Replace the decrypt-test helper's Unix-only `/tmp` path with a path derived from `std::env::temp_dir()`.
- Preserve unique, deterministic test filenames and existing cleanup behavior.
- Build only Tauri's `nsis` bundle for this Windows acceptance run, avoiding the WiX-dependent MSI target.

## Non-goals

- Do not alter encryption or decryption production behavior.
- Do not add or change MSI packaging.
- Do not change the application bundle identifier in this repair.

## Verification

1. Run the targeted decrypt integrity test on Windows; it must pass.
2. Run the complete Rust test suite; all tests must pass.
3. Run the production web build.
4. Run `tauri build --debug --bundles nsis` in the Visual C++ x64 environment.
5. Confirm the generated NSIS installer is an `.exe` under `src-tauri/target/debug/bundle/nsis/`.
