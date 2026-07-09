# SecureDrop 开发路线图

> **本路线图覆盖从原型设计到 v1.0 发布的完整开发周期。各阶段可并行推进的部分已标注。**

**PRD 参考**：`PRD.md`
**目标团队**：1 名全职开发者
**总预计工期**：12-16 周

---

## 阶段总览

```
Phase 0: 原型与交互设计 (W1-W2)       ← 先于代码，确认方向
Phase 1: 项目脚手架 (W2-W3)           ← Phase 0 第2周可并行开始
Phase 2: v0.1 MVP 开发 (W3-W8)        ← 核心加密闭环
Phase 3: v1.0 完整功能 (W9-W14)       ← 文件夹、密钥文件、分卷
Phase 4: v1.1+ 增强 (W15+)            ← 非阻塞增强
```

---

## Phase 0：原型与交互设计（第 1-2 周）

### 目标
在写任何代码之前，完成 UI 原型和关键交互流程的验证，确保设计方向正确。

### 0.1 低保真线框图（Wireframe）

**工具**：Excalidraw / Figma / 纸笔扫描均可

**产出物**：

| 线框图 | 覆盖状态 | PRD 参考 |
|--------|---------|---------|
| 主界面 — IDLE 空状态 | DropZone 虚线边框 + 居中引导文案"拖入文件或文件夹开始加密" | FR-06.2 |
| 主界面 — 拖入悬停态 | 实线高亮边框 + 背景色加深 + 中心图标缩放弹性动效 | FR-06.3 |
| 主界面 — CONFIGURE 密码模式 | 文件信息卡片 + 密码输入框 + 强度条 + [生成随机密码] + [复制密码] + [我已保存密码] + [加密] 按钮 | FR-04.1~FR-04.5 |
| 主界面 — CONFIGURE 分卷配置 | Toggle 开关 + 分卷大小选项（500MB/1GB/2GB） + 简短说明文字 | FR-05.1~FR-05.2, FR-06.9 |
| 主界面 — ENCRYPTING | 进度条（百分比 + MB/s + 预估剩余时间） + 取消按钮 | FR-06.4 |
| 主界面 — RESULT | 绿色 toast + ".enc 已生成" + [打开文件夹] 按钮 | FR-06.5 |
| 解密模式 — UNLOCK 密码 | 拖入 .enc → 密码输入框 + [解密] 按钮 + [解密到...] 按钮 | FR-03.1, FR-03.6 |
| 解密模式 — UNLOCK 密钥文件 | "请拖入 .key 密钥文件" 提示 | FR-03.1 (key_file mode) |
| 解密模式 — DECRYPTING | 进度条 + 取消按钮 | FR-06.4 |
| 解密模式 — RESULT | 绿色 toast + "解密完成" + [打开文件夹] | FR-06.5 |
| 错误状态 | Toast 红色（密码错误/文件损坏/磁盘空间不足等） | 7.1~7.5 |
| 暗黑/明亮主题对比 | 两套 CSS 变量的视觉差异对比 | FR-06.1 |

**审查 checkpoint**：逐屏走查，确认每种状态都有对应的线框图。

### 0.2 交互原型（Prototype）

**工具**：Figma 可交互原型 或 HTML/CSS 静态原型

**关键交互流程**：

```
流程 A：密码加密
拖入文件 → 显式文件信息 → 输入密码（或生成随机密码 → 复制 → 勾选"已保存"）
→ [加密] 按钮亮起 → 点击 → 进度条 → 完成 toast → 回到 IDLE

流程 B：密码解密
拖入 .enc → 输入密码 → [原路解密] → 进度条 → 完成 toast → 回到 IDLE

流程 C：密钥文件解密
拖入 .enc + .key → 自动匹配 → 进度条 → 完成 toast → 回到 IDLE

流程 D：解密到指定位置
拖入 .enc → 输入密码 → [解密到...] → 系统 File Dialog → 选择目录 → 进度条 → 完成

流程 E：文件夹打包加密
拖入文件夹 → UI 提示"检测到文件夹，正在执行流式打包加密..." → 密码输入 → 加密 → .enc

流程 F：分卷加密
拖入文件 → 打开[启用云同步分卷优化] → 选择 1GB → 密码输入 → 加密 → 同名前缀文件夹，内含 .enc.001, .enc.002...
```

**交互细节验证**：
- FR-04.10 gate：随机密码未保存时 [加密] 按钮 disabled + tooltip
- FR-03.1 自动模式识别：拖入 `.enc` 自动切到解密模式；拖入普通文件自动切到加密模式
- 拖入悬停时动效：边框从 dashed → solid，背景色 transition，图标 scale bounce
- 进度条：百分比 + MB/s + ETA，三行并排

**审查 checkpoint**：找 1-2 名非技术人员走通 5 个核心流程，记录困惑点。

### 0.3 视觉设计（Visual Design）

**工具**：Figma

**产出物**：

| 设计资产 | 说明 |
|---------|------|
| 色彩系统 | 暗黑主题：背景 #0d1117, 卡片 #161b22, 主色选择（建议蓝绿系 #3fb950 或蓝紫系 #58a6ff） |
| 字体系统 | 系统默认字体栈：`-apple-system, BlinkMacSystemFont, "Segoe UI", "Noto Sans", Helvetica, Arial, sans-serif` |
| 圆角系统 | ROUND_FOUR：卡片/按钮 4px，输入框 4px，Toast 8px |
| 阴影系统 | DropZone 悬停 glow 效果，Toast 浮动阴影 |
| 图标 | DropZone 中心图标、进度完成 ✓、错误 ✗、警告 ⚠、? 帮助 |
| 动效规范 | 拖入悬停 200ms ease-out 边框过渡、图标弹性缩放 300ms spring、Toast 滑入 300ms |

**审查 checkpoint**：暗黑/明亮双主题截图对比。

---

## Phase 1：项目脚手架与基础设施（第 2-3 周）

### 目标
搭建 Tauri + React + TypeScript 工程骨架，跑通 Rust ↔ 前端 IPC 通信，配置安全沙盒。

### 1.1 项目初始化

**工具链准备**：

```bash
# 安装 Rust toolchain
curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh
rustup target add aarch64-apple-darwin x86_64-apple-darwin

# 安装 Tauri CLI
cargo install tauri-cli --version "^2"

# 创建项目
npm create tauri-app@latest sec-drop -- --template react-ts
```

**产出物**：

```
sec-drop/
├── src-tauri/          # Tauri Rust 后端（脚手架生成）
├── src/                # React 前端（脚手架生成）
├── package.json
├── vite.config.ts
└── tsconfig.json
```

### 1.2 安全沙盒配置

**文件**：`src-tauri/tauri.conf.json`

```json
{
  "app": {
    "security": {
      "csp": "default-src 'none'; script-src 'self'; style-src 'self'; img-src 'self'; font-src 'self'"
    }
  }
}
```

**Capability allowlist**：`src-tauri/capabilities/default.json` — 仅开放：
- `core:window:default`
- `dialog:default`
- `fs:read-all`, `fs:write-all`
- 禁止：`http`, `shell`, `notification`, `updater`

**验证**：`npm run tauri build -- --debug` 后运行，`lsof -i -P -n | grep sec-drop` 确认零网络连接。

### 1.3 Rust 端骨架

**项目依赖**（`src-tauri/Cargo.toml`）：

```toml
[dependencies]
tauri = { version = "2", features = [] }
aes-gcm = "0.10"
argon2 = "0.5"
hkdf = "0.12"
sha2 = "0.10"
rand = "0.8"
tar = "0.4"
zxcvbn-rs = "0.1"
zeroize = "1"
serde = { version = "1", features = ["derive"] }
serde_json = "1"
tracing = "0.1"
thiserror = "2"
```

**模块骨架**（`src-tauri/src/`）：

```
src-tauri/src/
├── main.rs
├── lib.rs                # 注册所有 Tauri commands
├── crypto/
│   ├── mod.rs
│   ├── encrypt.rs        # encrypt_stream()
│   ├── decrypt.rs        # decrypt_stream()
│   ├── key.rs            # derive_key_password(), derive_key_keyfile()
│   └── format.rs         # write_header(), read_header(), EncHeader, EncMetadata
├── archive/
│   ├── mod.rs
│   ├── pack.rs           # pack_to_tar_stream()
│   └── unpack.rs         # unpack_from_tar_stream()
├── split/
│   ├── mod.rs
│   ├── chunk.rs          # split_write(), merge_read()
│   └── metadata.rs       # SplitMeta
├── commands.rs           # #[tauri::command] 入口
└── error.rs              # SecDropError enum
```

### 1.4 前端骨架

**依赖**（`package.json`）：

```json
{
  "dependencies": {
    "react": "^18",
    "react-dom": "^18",
    "@tauri-apps/api": "^2",
    "zustand": "^4"
  },
  "devDependencies": {
    "@testing-library/react": "^14",
    "vitest": "^1",
    "typescript": "^5",
    "vite": "^5",
    "@vitejs/plugin-react": "^4"
  }
}
```

**组件骨架**（`src/`）：

```
src/
├── App.tsx
├── main.tsx
├── components/
│   ├── DropZone.tsx       # 空壳：接收拖入事件，显示文件名
│   ├── PasswordInput.tsx  # 空壳：密码输入框
│   ├── ProgressBar.tsx    # 空壳：静态进度条
│   ├── ModeSwitch.tsx     # 空壳：两个 Tab
│   ├── SplitConfig.tsx    # 空壳：Toggle + 下拉
│   └── Toast.tsx          # 空壳：通知弹出
├── hooks/
│   ├── useEncrypt.ts
│   ├── useDecrypt.ts
│   └── useFileDrop.ts
├── store/
│   └── app.ts             # Zustand: { mode, status, progress, toast }
├── styles/
│   ├── variables.css
│   ├── theme-dark.css
│   ├── theme-light.css
│   └── animations.css
└── types/
    └── index.ts
```

### 1.5 IPC 通信验证

**目标**：验证 Rust ↔ 前端 IPC 通道正常工作。

**Rust 端**（`commands.rs`）：

```rust
#[tauri::command]
fn ping(message: String) -> String {
    format!("pong: {}", message)
}
```

**前端调用**（`App.tsx`）：

```tsx
import { invoke } from '@tauri-apps/api/core';

function App() {
  const [resp, setResp] = useState('');
  useEffect(() => {
    invoke('ping', { message: 'hello' }).then(setResp);
  }, []);
  return <div>Rust says: {resp}</div>;
}
```

**审查 checkpoint**：`npm run tauri dev` 启动，页面显示 "Rust says: pong: hello"。

---

## Phase 2：v0.1 MVP 开发（第 3-8 周）

### 目标
实现单文件加密解密闭环：拖入 → 加密 → .enc；拖入 .enc → 密码解密 → 原文件。

### 2.1 Crypto 核心（第 3-4 周）

**任务顺序**（严格 TDD）：

| 序号 | 任务 | 产出物 |
|------|------|--------|
| 2.1.1 | `crypto::format::EncHeader` — 写入/读取 .enc 头部 | `format.rs` |
| 2.1.2 | `crypto::format::EncMetadata` — 加密/解密 metadata record | `format.rs` |
| 2.1.3 | `crypto::key` — Argon2id 密钥派生（密码模式） | `key.rs` |
| 2.1.4 | `crypto::encrypt` — 单文件流式 AES-256-GCM 加密 | `encrypt.rs` |
| 2.1.5 | `crypto::decrypt` — 单文件流式 AES-256-GCM 解密 | `decrypt.rs` |
| 2.1.6 | Rust 端往返测试全绿（9.2 节所有用例） | `tests/encrypt-decrypt.rs` |

### 2.2 前端 UI — 加密流程（第 4-5 周）

| 序号 | 任务 | 产出物 |
|------|------|--------|
| 2.2.1 | DropZone 组件：拖入监听 + 文件信息展示 | `DropZone.tsx` |
| 2.2.2 | PasswordInput 组件：密码输入 + 显示/隐藏 + zxcvbn 强度条 | `PasswordInput.tsx` |
| 2.2.3 | 随机密码生成 + [复制密码] + "我已保存" gate | `PasswordInput.tsx` |
| 2.2.4 | ProgressBar 组件：百分比 + MB/s + ETA | `ProgressBar.tsx` |
| 2.2.5 | Toast 组件：绿色成功 / 红色错误 / 黄色警告 | `Toast.tsx` |
| 2.2.6 | useEncrypt hook：串联 invoke + 进度事件 + 状态更新 | `useEncrypt.ts` |
| 2.2.7 | Zustand store：mode/status/progress/toast 状态管理 | `app.ts` |
| 2.2.8 | 加密端到端走通：拖入 → 配置 → 加密 → .enc → toast | 集成 |

### 2.3 前端 UI — 解密流程（第 5-6 周）

| 序号 | 任务 | 产出物 |
|------|------|--------|
| 2.3.1 | ModeSwitch 组件：根据拖入文件类型自动切换加密/解密 | `ModeSwitch.tsx` |
| 2.3.2 | 解密密码输入界面 + [原路解密] 按钮 | `App.tsx` |
| 2.3.3 | useDecrypt hook：解密 invoke + 进度事件 | `useDecrypt.ts` |
| 2.3.4 | 解密端到端走通：拖入 .enc → 密码 → 解密 → 原文件 | 集成 |

### 2.4 暗黑主题 & 动效（第 6-7 周）

| 序号 | 任务 | 产出物 |
|------|------|--------|
| 2.4.1 | CSS 变量设计：暗黑主题全套变量 | `theme-dark.css` |
| 2.4.2 | DropZone 拖入悬停动效：border transition + 背景色 + icon bounce | `animations.css` |
| 2.4.3 | Toast 滑入/滑出动画 | `animations.css` |
| 2.4.4 | 进度条平滑过渡 | `ProgressBar.tsx` |
| 2.4.5 | DropZone 波纹动效（拖入瞬间） | `DropZone.tsx` |

### 2.5 MVP 集成测试（第 7-8 周）

| 序号 | 任务 |
|------|------|
| 2.5.1 | 手动跑通加密完整流程 x3（1KB / 10MB / 1GB 文件） |
| 2.5.2 | 手动跑通解密完整流程 x3 |
| 2.5.3 | 错误密码 / 错误 .key / corrupted .enc 错误提示验证 |
| 2.5.4 | macOS .dmg 构建 + 安装测试 |
| 2.5.5 | 零网络审计：`lsof -i` 确认无外联连接 |
| 2.5.6 | 内存残留检测：解密后 dump 进程内存搜索密码 |
| 2.5.7 | Bug 修复 + 代码清理 |
| 2.5.8 | `v0.1.0` tag + Release Notes |

**MVP 交付物 checklist**（对齐 PRD 10.1）：
- [ ] 单文件拖拽加密
- [ ] 单文件拖拽解密
- [ ] 密码强度检测（zxcvbn-rs）
- [ ] 随机密码生成 + 复制 + 保存确认 gate
- [ ] 暗黑主题 + DropZone 动效 + 进度条
- [ ] macOS .dmg
- [ ] Rust 端往返测试全绿

---

## Phase 3：v1.0 完整功能（第 9-14 周）

### 目标
MVP 基础上叠加：文件夹打包、解密到指定位置、.key/.txt 凭证、云同步分卷、明亮主题、macOS 构建、i18n。

### 2026-07-08 执行状态

| 范围 | 状态 |
|------|------|
| 3.1 文件夹打包加密 | 已实现 Rust 内存 tar 打包/解包，并接入加密 metadata 自动解包。 |
| 3.2 解密到指定位置 | 已接入 `output_dir`，同名文件按浏览器下载规则避让。 |
| 3.3 `.key` 密钥文件模式 | 已实现 raw 32 bytes `.key` 生成、HKDF 派生、拖入 `.enc` + `.key` 解密链路。 |
| 3.4 `.txt` 凭证导出 | 已实现密码模式下同目录写出 `源文件名-密钥.txt`，`.key` 模式不显示该入口。 |
| 3.5 云同步分卷加密 | 调整为同名前缀文件夹承载分卷；解密只接受用户拖入的完整分卷文件夹，不允许单分卷触发同目录扫描。 |
| 3.6 明亮主题 & i18n | 已实现明暗主题切换与轻量中英核心文案切换。 |
| 3.7 macOS 构建 | 当前 Phase 3 只验收 macOS；Windows/Linux 构建转入后续代办。 |
| 3.8 v1.0 发布 | 需要签名证书、公证/AuthentiCode 和 GitHub Release 权限；当前工作区不可完成真实发布。 |

### 3.1 文件夹打包加密（第 9 周）

| 序号 | 任务 | 产出物 |
|------|------|--------|
| 3.1.1 | `archive::pack` — 流式 tar 打包（内存，不落盘） | `pack.rs` |
| 3.1.2 | `archive::unpack` — 流式 tar 解包 | `unpack.rs` |
| 3.1.3 | 加密流程适配：判断目录 → tar → 加密（复用 encrypt） | `commands.rs` |
| 3.1.4 | 解密流程适配：解密 → 判断 flags → tar 解包 | `commands.rs` |
| 3.1.5 | Rust 端往返测试 | `tests/encrypt-decrypt.rs` |
| 3.1.6 | 前端 UI："检测到文件夹，正在执行流式打包加密..." 提示 | `DropZone.tsx` |

### 3.2 解密到指定位置（第 10 周）

| 序号 | 任务 |
|------|------|
| 3.2.1 | Rust `tauri::command` 接收 `output_dir: Option<String>` |
| 3.2.2 | 前端 [原路解密] + [解密到...] 双按钮 |
| 3.2.3 | [解密到...] 调用 Tauri dialog API 打开系统文件夹选择器 |
| 3.2.4 | 目标路径已有同名文件 → 按浏览器下载规则追加后缀避让 |

### 3.3 .key 密钥文件模式（第 10-11 周）

| 序号 | 任务 | 产出物 |
|------|------|--------|
| 3.3.1 | `key::derive_key_keyfile()` — 32 bytes master key + file_salt → HKDF-SHA256 → AEAD key | `key.rs` |
| 3.3.2 | 加密时生成 .key 文件：32 bytes 随机 key material，credential_mode=key_file | `commands.rs` |
| 3.3.3 | 解密时拖入 .key + .enc：读取 credential_mode → 读取 .key 32 bytes → HKDF → 解密 | `commands.rs` |
| 3.3.4 | 前端：密钥文件模式 UI（勾选"使用密钥文件" → [导出 .key] 按钮） | `PasswordInput.tsx` |
| 3.3.5 | 前端：解密时拖入 .key 提示 + 拖入热区 | `DropZone.tsx` |
| 3.3.6 | 密码模式 vs 密钥文件模式互斥测试 | 测试 |

### 3.4 .txt 凭证导出（第 11 周）

| 序号 | 任务 |
|------|------|
| 3.4.1 | Rust 端生成 .txt 凭证内容（文件名、密码、加密时间、算法） |
| 3.4.2 | 前端 [导出 .txt 凭证] 按钮（仅密码模式） + 保存路径选择 |
| 3.4.3 | 密钥文件模式不显示 .txt 导出按钮 |

### 3.5 云同步分卷加密（第 11-12 周）

| 序号 | 任务 | 产出物 |
|------|------|--------|
| 3.5.1 | `split::metadata::SplitMeta` 读写（file_id, volume_index, total_volumes, volume_size, original_size） | `metadata.rs` |
| 3.5.2 | `split::chunk::split_write()` — 按分卷大小切割到同名前缀文件夹 | `chunk.rs` |
| 3.5.3 | `split::chunk::merge_read()` — 仅从用户拖入的分卷文件夹读取、排序、合并解密 | `chunk.rs` |
| 3.5.4 | 前端 SplitConfig 组件：Toggle + 500MB/1GB/2GB 预设 + 简短说明 | `SplitConfig.tsx` |
| 3.5.5 | 分卷缺失/序号不连续 → 硬失败错误提示 | `commands.rs` |
| 3.5.6 | Rust 端分卷往返测试全绿 | `tests/split-merge.rs` |

### 3.6 明亮主题 & i18n（第 12-13 周）

| 序号 | 任务 |
|------|------|
| 3.6.1 | `theme-light.css` 完整明亮主题变量值 |
| 3.6.2 | 前端主题切换按钮 + `matchMedia('(prefers-color-scheme: dark)')` 自动跟随 |
| 3.6.3 | i18n 框架集成（react-i18next 或轻量自建） |
| 3.6.4 | 中文翻译文件 |
| 3.6.5 | 英文翻译文件 |

### 3.7 macOS 构建（第 13-14 周）

| 序号 | 任务 |
|------|------|
| 3.7.1 | macOS aarch64 debug 构建 + .app/.dmg 打包 |
| 3.7.2 | macOS 本机安装包冒烟验收 |
| 3.7.3 | TODO：Windows 构建环境搭建 + .msi 打包 |
| 3.7.4 | TODO：Linux 构建环境搭建 + .AppImage / .deb 打包 |
| 3.7.5 | TODO：Windows/Linux 安装测试与跨平台解密往返测试 |

### 3.8 v1.0 发布（第 14 周）

| 序号 | 任务 |
|------|------|
| 3.8.1 | 全量测试套件通过（9.2 节 25+ 用例） |
| 3.8.2 | 安全审计 checklist（8.1 节逐项确认） |
| 3.8.3 | Performance benchmark（8.2 节性能指标验证） |
| 3.8.4 | macOS 代码签名 + 公证 |
| 3.8.5 | Windows Authenticode 签名 |
| 3.8.6 | `v1.0.0` tag + Release Notes + GitHub Release |

---

## Phase 4：v1.1+ 增强（第 15 周起）

**优先级排序**（对齐 PRD 10.3）：

| 优先级 | 特性 | 预计工期 |
|--------|------|---------|
| P2 | 自动更新（Tauri updater plugin，需重新评审零网络承诺） | 1 周 |
| P3 | 拖拽历史记录（最近 10 次，不含密码） | 0.5 周 |
| P3 | 命令行模式 `secdrop encrypt ./file` | 1 周 |
| P3 | 右键菜单集成（Windows "发送到" / macOS Services） | 1 周 |
| P3 | 帮助中心/快捷说明面板（承接标题栏 `?` 入口，包含分卷、密钥文件、取消操作说明） | 0.5 周 |
| P4 | 自定义加密算法（XChaCha20-Poly1305） | 1 周 |
| P4 | 加密文件预览（不解密查看 .enc 内文件名和时间） | 0.5 周 |

---

## 开发规范

### Git 工作流

```
main
  ├── develop
  │     ├── feat/v0.1-core-crypto
  │     ├── feat/v0.1-ui-encrypt
  │     ├── feat/v0.1-ui-decrypt
  │     ├── feat/v1.0-folder-pack
  │     ├── feat/v1.0-key-file
  │     ├── feat/v1.0-split-volumes
  │     └── ...
  └── release/v0.1.0
  └── release/v1.0.0
```

### Commit 规范

```
feat: use HKDF-SHA256 to derive AEAD key from master key and file_salt
fix: zeroize password buffer after Argon2id derivation
test: add tampered_kdf_salt_rejected test case
chore: configure Windows build CI
```

### Code Review Checklist

- [ ] Rust: 无 `unsafe` 代码（`#![deny(unsafe_code)]`）
- [ ] Rust: 密钥/密码使用后调用 `zeroize`
- [ ] Rust: 无 `println!` 输出密钥信息（使用 `tracing` 不包含密钥）
- [ ] 前端: TypeScript strict mode，无 `any` 类型
- [ ] 加密: 每次加密使用新 salt + 唯一 nonce
- [ ] 解密: AEAD tag 认证通过后才写入文件
- [ ] 解密: 使用临时文件 + 原子 rename
- [ ] 网络: 无 HTTP/shell/notification plugin 依赖
