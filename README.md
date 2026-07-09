# SecureDrop

SecureDrop is a local-first desktop file encryption tool for people who want a simple way to protect files before putting them on cloud drives, external disks, or shared folders.

The app runs on your machine, does not upload your files, and produces standalone encrypted outputs such as `.enc`, `.key`, and split-volume folders.

## Status

- macOS debug build: verified.
- Windows and Linux builds: planned validation, not yet accepted.
- Formal release signing and notarization: pending release credentials.

## Features

- Drag and drop files or folders for encryption.
- Decrypt `.enc` files with a password or a matching `.key` file.
- Package folders into an encrypted archive and restore their directory structure on decrypt.
- Save a password credential `.txt` file in password mode.
- Generate raw 32-byte `.key` files in key-file mode.
- Split large encrypted outputs into `.enc.001`, `.enc.002`, ... volumes for cloud retry granularity.
- Choose output folders and avoid overwriting existing files with browser-style suffixes.
- Light and dark themes with system theme following.
- English and Chinese UI text.

## Security Model

SecureDrop is designed as a zero-network local tool:

- File content is encrypted locally with AES-256-GCM.
- Password mode derives key material with Argon2id and HKDF-SHA256.
- Key-file mode uses a raw 32-byte master key material file.
- Encrypted headers and chunks are authenticated with AEAD.
- Passwords and key material must not be logged.
- Split volumes are for upload and retry granularity, not content-level incremental sync.

Important: losing both the password and the `.key` file means the encrypted data cannot be recovered.

## Split Volumes

When split-volume mode is enabled, SecureDrop writes a same-name folder that contains numbered volumes:

```text
video.mov.enc/
  video.mov.enc.001
  video.mov.enc.002
  video.mov.enc.003
```

Each volume includes metadata such as file id, volume index, total volume count, volume size, original size, and payload hash. Decryption currently expects the complete split-volume folder.

## Development

Requirements:

- Node.js and npm
- Rust toolchain
- Tauri 2 prerequisites for your platform

Install dependencies:

```bash
npm install
```

Run the web build:

```bash
npm run build
```

Run Rust tests:

```bash
cd src-tauri
cargo test
```

Build a debug desktop bundle:

```bash
npm run tauri build -- --debug
```

On macOS, DMG creation requires access to `hdiutil`; sandboxed environments may need elevated/local execution.

## Validation

Recently verified locally:

```text
npm run build
cargo test
npm run tauri build -- --debug --verbose
```

Windows and Linux validation should cover:

- Native package build.
- Password encryption and decryption.
- `.key` encryption and decryption.
- Folder round trip.
- Split-volume round trip.
- Cross-platform round trips between macOS, Windows, and Linux.

## Roadmap Notes

Current Phase 3 acceptance is macOS-focused. Windows/Linux builds and cross-platform round-trip validation are tracked as TODO items. Formal v1.0 release work still needs signing, notarization, and release permissions.

---

# SecureDrop 中文说明

SecureDrop 是一个本地优先的桌面文件加密工具，适合在文件放入网盘、移动硬盘或共享目录之前做加密保护。

应用在本机运行，不上传文件，并生成独立的加密产物，例如 `.enc`、`.key` 和分卷文件夹。

## 当前状态

- macOS debug 构建：已验收。
- Windows 和 Linux 构建：待验收。
- 正式发布签名与公证：等待发布证书和权限。

## 功能

- 拖拽文件或文件夹进行加密。
- 使用密码或匹配的 `.key` 文件解密 `.enc`。
- 文件夹会打包后加密，解密后还原目录结构。
- 密码模式可同步保存 `.txt` 凭证文件。
- `.key` 模式生成 raw 32 bytes 密钥文件。
- 大文件可输出 `.enc.001`、`.enc.002` 等分卷，降低网盘上传失败后的重试粒度。
- 可选择输出目录；同名文件按浏览器下载规则追加后缀，不覆盖原文件。
- 支持明暗主题，并跟随系统主题。
- 支持中英文界面文案。

## 安全模型

SecureDrop 的设计目标是零网络本地工具：

- 文件内容在本机使用 AES-256-GCM 加密。
- 密码模式使用 Argon2id 和 HKDF-SHA256 派生密钥。
- `.key` 模式使用 raw 32 bytes master key material。
- 加密头和数据块都通过 AEAD 认证。
- 密码和 `.key` 内容不得写入日志。
- 分卷只用于降低上传和重试粒度，不代表内容级增量同步。

注意：如果密码和 `.key` 文件都丢失，加密数据无法恢复。

## 分卷说明

启用分卷后，SecureDrop 会生成一个同名前缀文件夹，里面包含编号分卷：

```text
video.mov.enc/
  video.mov.enc.001
  video.mov.enc.002
  video.mov.enc.003
```

每个分卷包含 file id、分卷序号、总分卷数、分卷大小、原始大小和 payload hash 等元数据。当前解密需要拖入完整分卷文件夹。

## 开发

依赖：

- Node.js 和 npm
- Rust toolchain
- 当前平台对应的 Tauri 2 依赖

安装依赖：

```bash
npm install
```

前端构建：

```bash
npm run build
```

Rust 测试：

```bash
cd src-tauri
cargo test
```

构建 debug 桌面包：

```bash
npm run tauri build -- --debug
```

macOS 生成 DMG 需要访问 `hdiutil`；如果在沙箱环境中失败，需要在本机或提权环境中执行。

## 验收

最近已在本地验证：

```text
npm run build
cargo test
npm run tauri build -- --debug --verbose
```

Windows 和 Linux 后续验收应覆盖：

- 原生安装包构建。
- 密码模式加密与解密。
- `.key` 模式加密与解密。
- 文件夹往返。
- 分卷往返。
- macOS、Windows、Linux 之间的跨平台往返。

## 路线说明

当前 Phase 3 验收以 macOS 为准。Windows/Linux 构建和跨平台往返验证已作为 TODO 跟踪。正式 v1.0 发布仍需要签名、公证和 Release 权限。
