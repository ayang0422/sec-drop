# 产品需求文档 (PRD) —— SecureDrop 极简静态文件加密工具

**文档版本**：v1.0
**最后更新**：2026-06-16
**目标读者**：开发团队（前端、Rust 后端、QA）
**产品代号**：SecureDrop

---

## 目录

1. [问题与背景](#1-问题与背景)
2. [目标用户与画像](#2-目标用户与画像)
3. [用户故事](#3-用户故事)
4. [功能性需求](#4-功能性需求)
5. [技术架构](#5-技术架构)
6. [数据流与状态机](#6-数据流与状态机)
7. [错误处理与边界情况](#7-错误处理与边界情况)
8. [非功能性需求](#8-非功能性需求)
9. [测试策略](#9-测试策略)
10. [里程碑与版本规划](#10-里程碑与版本规划)
11. [待决问题与风险](#11-待决问题与风险)
12. [术语表](#12-术语表)

---

## 1. 问题与背景

### 1.1 为什么需要 SecureDrop

用户在将敏感文件（身份证扫描件、合同、私人照片、项目源码）上传至云端网盘（百度网盘、OneDrive、iCloud、Google Drive）时面临核心矛盾：

- **信任问题**：网盘服务商在服务端持有加密密钥，理论上可随时访问用户明文数据。即便承诺"端到端加密"，用户无法独立验证。
- **工具门槛**：现有本地加密工具（GPG、OpenSSL CLI）对普通用户不友好；Hat.sh 等网页工具依赖浏览器环境，无法处理超大文件（>4GB），且解密产物只能落入浏览器默认下载目录。
- **同步冲突**：将单个超大加密文件（如 50GB 视频工程）放入网盘同步目录后，某个分片上传失败、文件校验失败或客户端重传时，往往需要重新处理整个大文件，用户无法把失败范围控制在较小文件粒度内。

SecureDrop 的设计目标：**一个普通人看得懂、拖得动、信得过的本地文件加密工具**。代码全量本地运行，不发起任何网络请求，用 AEAD 加密和强 KDF 降低密文泄露后的离线破解风险；实际抗暴力破解能力仍取决于用户密码强度或 `.key` 文件保管安全性。

### 1.2 竞品分析

| 竞品 | 优势 | 劣势 | SecureDrop 差异化 |
|------|------|------|-------------------|
| **Hat.sh** | 浏览器即用，无需安装 | 依赖浏览器环境；无法处理 >4GB 文件；解密只能下载到默认目录 | 原生桌面应用，无文件大小上限，支持解密到任意路径 |
| **Cryptomator** | 虚拟磁盘驱动，透明加解密 | 安装复杂（需 FUSE/WebDAV），不支持分卷，不生成独立 .enc 文件 | 拖拽即用，零配置，输出独立 .enc 文件便于分发 |
| **Picocrypt** | 轻量级，Go 编写 | 不支持文件夹拖入自动打包，无分卷功能，UI 较简陋 | 文件夹自动流式打包，云同步分卷优化，高颜值现代 UI |
| **GPG / OpenSSL CLI** | 功能强大，行业标准 | 命令行门槛高，无 GUI，密钥管理复杂 | 图形化拖拽交互，密码 + 密钥文件双轨制 |

---

## 2. 目标用户与画像

### 2.1 画像 A：自由职业摄影师 / 视频创作者（主要用户）

- **年龄**：25-40
- **技术能力**：能熟练使用电脑和网盘客户端，不理解也不关心命令行
- **核心场景**：将 RAW 照片或未剪辑素材上传至百度网盘交付客户前，需要先加密
- **痛点**：视频工程动辄几十 GB，网盘同步频繁失败；不敢用不熟悉的命令行工具
- **使用频率**：每周 2-3 次
- **核心需求**：拖进去 → 加密 → 丢进网盘 → 完事；反向操作同样简单

### 2.2 画像 B：注重隐私的技术从业者（次要用户）

- **年龄**：25-35
- **技术能力**：开发者、安全工程师，理解加密原理，有能力审计工具行为
- **核心场景**：备份敏感配置文件（SSH 密钥、.env、数据库 dump）到云端
- **痛点**：对闭源加密工具有天然不信任，需要可验证的零知识架构
- **使用频率**：每周 1 次或更少
- **核心需求**：源代码可审计（开源），明确无网络调用，支持密钥文件模式代替手动输入密码

### 2.3 画像 C：普通上班族（长尾用户）

- **年龄**：22-50
- **技术能力**：基本的电脑操作，不知道"加密"和"压缩"有什么区别
- **核心场景**：偶尔需要加密身份证、合同等扫描件发给他人
- **痛点**："微信直接传不安全，但我不知道怎么加密"
- **使用频率**：每月 1-2 次
- **核心需求**：界面一看就懂，拖进去就加密，不要任何设置项

---

## 3. 用户故事

### 3.1 加密场景

| ID | 用户故事 | 验收标准 |
|----|---------|---------|
| US-ENC-01 | 作为摄影师，我拖入单个视频文件，系统可生成高强度随机密码并加密输出 `.enc` 文件，同时确保我先保存解密凭证 | 拖入 2GB .mov → 生成随机密码 → 导出或确认已保存凭证 → 点击"加密" → 同目录生成 `video.mov.enc`；密码强度 ≥ 16 位混合字符 |
| US-ENC-02 | 作为设计师，我拖入整个项目文件夹，系统自动打包并加密为单个 `.enc` 文件，不需要我手动压缩 | 拖入含 500 个子文件的文件夹 → 自动流式 tar 打包 → 输出 `project.enc`；解密后文件夹结构完整还原 |
| US-ENC-03 | 作为普通用户，我可以输入自己的简单密码，系统会告诉我密码强度并警告弱密码，但我仍可继续使用 | 输入 "123456" → 密码强度条显示红色"弱" → 弹出警告 toast → 用户确认后仍可加密 |
| US-ENC-04 | 作为注重安全的用户，我可以选择"密钥文件模式"生成 `.key` 文件，以后解密只需拖入 `.key` 文件，不需输入密码 | 选择密钥文件模式 → 导出 `video.key`（32 bytes 随机 key material）→ 解密时拖入 `.key` → 自动解锁，无密码输入环节 |
| US-ENC-05 | 作为视频创作者，我开启云同步分卷优化后，50GB 的素材包被加密为 50 个 1GB 的 `.enc.001`~`.enc.050` 分卷，丢进网盘目录后可按分卷上传和重试 | 开启分卷，选择 1GB → 加密 50GB 文件 → 输出 50 个分卷文件；任意一个分卷上传失败时，网盘客户端只需要重试该分卷文件 |

### 3.2 解密场景

| ID | 用户故事 | 验收标准 |
|----|---------|---------|
| US-DEC-01 | 作为摄影师，我拖入 `.enc` 文件，输入密码后文件解密到原文件同级目录 | 拖入 `video.mov.enc` → 输入正确密码 → 同目录生成 `video.mov`；`.enc` 文件保留不删除 |
| US-DEC-02 | 作为普通用户，我把解密后的文件直接存到外置 U 盘，而不是系统下载目录 | 点击"解密到..." → 选择 U 盘路径 → 文件解密写入 U 盘 |
| US-DEC-03 | 作为用户，我只需要拖入任意一个分卷文件（如 `.enc.001`），系统自动识别同目录下其余分卷并合并解密还原完整文件 | 拖入 `video.enc.001` → 系统扫描同目录 `video.enc.*` → 自动合并 → 解密输出完整 `video.mov` |
| US-DEC-04 | 作为用户，我用 `.key` 文件解密时不需要输入任何密码，拖入 `.key` + `.enc` 即可瞬间解锁 | 拖入 `.enc` 和 `.key` → 自动匹配 → 解密完成，无密码输入步骤 |

### 3.3 凭证管理场景

| ID | 用户故事 | 验收标准 |
|----|---------|---------|
| US-CRED-01 | 作为用户，我导出 `.txt` 凭证文件后，可以将其内容复制到 1Password 中保存 | 导出 `video_credentials.txt` → 文件内容包含：文件名、密码、加密时间、加密算法 |
| US-CRED-02 | 作为技术用户，我用密钥文件模式导出 `.key` 后可以在另一台电脑上使用，密钥文件与机器无关 | 在 Mac 上导出 `.key` → 发送 `.enc` + `.key` 到 Windows → 拖入两者即可解密 |

---

## 4. 功能性需求

### 4.1 拖拽输入（FR-01）

**优先级**：P0（MVP 必须）

- **FR-01.1** 应用主界面为一个常驻的全窗口拖拽热区（Drop Zone），接受文件与文件夹拖入
- **FR-01.2** 支持多文件同时拖入，按顺序逐个处理（非并行，防止 I/O 竞争）
- **FR-01.3** 拖入时 UI 显示视觉反馈：热区边框高亮 + 波纹动效 + 文件图标预览
- **FR-01.4** 仅允许拖入文件和文件夹，拒绝其他 MIME 类型（如图片片段、网页链接）
- **FR-01.5** 单文件处理流程：读取文件流 → 加密 → 写出 `.enc`
- **FR-01.6** 文件夹处理流程：流式 tar 打包（内存中，不落临时文件） → 加密 → 写出 `.enc`
- **FR-01.7** 文件夹拖入时 UI 提示"检测到文件夹，正在执行流式打包加密..."

**技术要点**：
- Tauri 前端通过 `@tauri-apps/api/window` 监听原生拖拽事件，获取文件路径列表
- Rust 后端通过 `tauri::Window::listen` 接收文件路径，执行实际 I/O 和加密操作
- 大文件（>100MB）读取采用分块流式处理，避免一次性加载到内存

### 4.2 加密引擎（FR-02）

**优先级**：P0

- **FR-02.1** 加密算法：v1.0 固定使用 AES-256-GCM；文件格式通过 `aead_alg` 字段预留 XChaCha20-Poly1305 兼容位，但 v1.0 不提供用户可选算法 UI。自定义算法选择规划在 v1.1+
- **FR-02.2** 密钥派生：
  - 密码模式：随机生成 256-bit `kdf_salt`，使用 Argon2id（内存成本 64MB，迭代次数 3，并行度 4）派生 256-bit master key；再随机生成独立的 256-bit `file_salt`，通过 HKDF-SHA256 从 master key + `file_salt` 派生最终 AEAD key
  - 密钥文件模式：`.key` 文件提供 256-bit 随机 master key，不经过 Argon2id；随机生成独立的 256-bit `file_salt`，最终 AEAD key 通过 HKDF-SHA256 从 master key + `file_salt` 派生
- **FR-02.3** 加密产物格式：
  ```
  [4 bytes: magic = "SDRP"]
  [1 byte: format_version = 1]
  [1 byte: credential_mode (0=password, 1=key_file)]
  [1 byte: aead_alg (1=AES-256-GCM, 2=XChaCha20-Poly1305)]
  [1 byte: kdf_alg (0=none, 1=Argon2id)]
  [4 bytes: header_len (LE)]
  [header_len bytes: canonical header CBOR]
  [variable: encrypted metadata record]
  [variable: encrypted AEAD chunk records]
  ```
- **FR-02.4** Header 必须包含并认证：file_id、`file_salt`、KDF 参数、分卷参数（如有）、创建时间、header schema version；密码模式还必须包含 `kdf_salt`。header 作为 AEAD AAD 参与认证，任何 header 篡改都必须导致解密失败
- **FR-02.5** 原始文件名、扩展名、输入类型（file/directory）、归档标记、原始大小等元数据必须写入 encrypted metadata record，不得明文暴露；解密成功后再据此决定是否还原扩展名或自动解包
- **FR-02.6** Payload 采用 chunked AEAD：
  - 每个 AEAD chunk record 包含 chunk_index、nonce、ciphertext、16-byte authentication tag
  - AEAD chunk 是单个 `.enc` 或单个分卷文件内部的协议层加密块，默认大小按 11.1 Q4 策略为 16KB~4MB；不得与 FR-05 的 split volume（分卷文件）混用概念
  - 每个 AEAD chunk 必须使用唯一 nonce；nonce 可随机生成，也可由 file_id + chunk_index 通过安全方式派生，但不得复用
  - 每个 AEAD chunk 的 AAD 必须包含 magic/version/file_id/chunk_index/total_aead_chunks/header_hash，防止重排、替换和跨文件拼接
- **FR-02.7** 加密进度通过 Tauri Event 实时推送前端（百分比 + 处理速度 MB/s）

### 4.3 解密引擎（FR-03）

**优先级**：P0

- **FR-03.1** 拖入 `.enc` 文件或任一分卷文件后，系统先读取 magic/version/header 和 `credential_mode`：
  - `credential_mode = 0 (password)` → 弹出密码输入框
  - `credential_mode = 1 (key_file)` → 提示拖入 `.key` 文件
- **FR-03.2** 密码验证流程：读取 magic/version/header → 校验格式版本和 header_hash → 根据 credential_mode 派生 AEAD key → 先解密并认证 metadata record
- **FR-03.3** 密码错误或 header/payload 被篡改时，AEAD tag 校验失败 → UI 显示"密码错误或文件已损坏"，不得在目标路径留下任何部分明文
- **FR-03.4** 解密写入必须使用临时文件/临时目录：所有 chunk 均认证通过后，再原子 rename 到最终路径；失败、取消或崩溃恢复时清理临时产物
- **FR-03.5** 解密成功后，根据 encrypted metadata 判断是否需要 tar 解包
- **FR-03.6** 提供两个动作按钮：
  - **[原路解密]**（默认高亮）：在同级目录输出明文
  - **[解密到...]**：调用系统原生 File Dialog，用户选择目标目录
- **FR-03.7** 解密产物文件名优先使用 encrypted metadata 中的原始文件名；若缺失或与当前文件系统不兼容，再使用 `.enc` 文件名推导并提示用户
- **FR-03.8** 若目标路径已存在同名文件，弹出确认覆盖对话框

### 4.4 密码与密钥管理（FR-04）

**优先级**：P1（v1.0；MVP 仅包含密码输入、密码强度评估、随机密码生成、复制随机密码和"我已保存密码"确认 gate）

- **FR-04.1** 密码输入框，支持显示/隐藏切换
- **FR-04.2** 集成 zxcvbn 密码强度评估算法，实时显示 0-4 级强度条
  - 0-1（弱，红色）：警告 toast "此密码可被快速破解，不建议使用"
  - 2（中等，黄色）：不警告，但不推荐
  - 3-4（强，绿色）：无警告
- **FR-04.3** [生成随机密码] 按钮：默认 16 位，包含 a-z、A-Z、0-9、特殊字符
- **FR-04.4** 随机密码可调长度（12-64 位），默认 16
- **FR-04.5** MVP 必须提供 [复制密码] 按钮和"我已保存密码"勾选框；用户使用随机密码时，只有复制密码并勾选确认后才允许开始加密
- **FR-04.6** **[导出 .txt 凭证]**：仅密码模式可导出纯文本凭证；密钥文件模式不导出明文 key 到 `.txt`。密码模式凭证格式如下：
  ```txt
  SecureDrop 加密凭证
  ====================
  加密时间：2026-06-16 14:30:00 UTC+8
  算法：AES-256-GCM + Argon2id
  文件名：video.mov
  加密产物：video.mov.enc
  密码：<明文密码>
  ```
- **FR-04.7** **[导出 .key 密钥文件]**：生成 256-bit 随机 master key，用于密钥文件解密模式
  - `.key` 文件本身是 32 bytes 随机字节，无结构、无 metadata、无用户密码
  - 使用 `.key` 模式加密时，`.enc` header 中 `credential_mode=key_file`，最终 AEAD key 由 `.key` 内容 + `file_salt` 派生
  - `.key` 文件不得保存用户输入密码；若用户选择密码模式，则导出 `.txt` 凭证而不是 `.key`
  - 解密时：拖入 `.key`，读取 32 bytes key material 并派生 AEAD key，跳过手动输入
- **FR-04.8** `.key` 文件与 `.enc` 匹配方式：不依赖文件名关联，而是尝试用 `.key` 内容解密 `.enc`，AEAD tag 成功即匹配
- **FR-04.9** 严禁在 `.enc` 文件或软件日志中存储明文密码或密码哈希
- **FR-04.10** 若用户使用系统生成的随机密码，开始加密前必须完成以下任一动作：导出 `.txt` 凭证、复制密码并勾选"我已保存密码"、或改用 `.key` 密钥文件模式；否则禁用加密按钮，避免用户生成无法解密的产物

### 4.5 云同步分卷加密（FR-05）

**优先级**：P2（v1.0）

- **FR-05.1** 加密配置面板提供 Toggle 开关：[启用云同步分卷优化]，默认关闭
- **FR-05.2** 预设分卷大小下拉菜单：500MB / 1GB / 2GB / 自定义（MB 输入框）
- **FR-05.3** 分卷文件命名规则：`{原文件名}.enc.{序号:03d}`，例如 `video.mov.enc.001`
- **FR-05.4** 每个 split volume（分卷文件）必须包含完整的可识别头部和分卷元数据：magic、format_version、file_id、volume_index、total_volumes、volume_size、original_size、header_hash、credential_mode、KDF/AEAD 参数
- **FR-05.5** 分卷元数据不得只写入第一个分卷；用户拖入任意一个分卷时，系统必须能识别 file_id 和 total_volumes，并据此扫描同目录其他分卷
- **FR-05.6** 加密时流式读取源文件 → 按分卷大小切割 → 每个 split volume 内部继续使用 FR-02.6 的 AEAD chunk record 加密 → 顺序写出
- **FR-05.7** 解密时拖入任意一个分卷（如 `.001`）：
  - 从当前 split volume 读取 file_id、total_volumes、volume_index 和 volume_size
  - 扫描同目录下匹配前缀的其余分卷
  - 若缺失分卷：UI 报错"缺失分卷：video.mov.enc.003, video.mov.enc.005"
  - 若分卷完整：按序号流式合并解密 → 输出完整原文件
- **FR-05.8** 也支持一次性拖入所有分卷文件
- **FR-05.9** 分卷优化只承诺降低云盘上传、失败重试和文件校验的最小文件粒度；不承诺源文件局部修改后只重传对应分卷。若源文件发生插入、删除或导致后续字节偏移变化，后续分卷密文通常都会变化，需要重新上传

### 4.6 UI/UX 规范（FR-06）

**优先级**：P1

- **FR-06.1** 双色主题：暗黑模式（默认）和现代白模式，跟随系统主题自动切换或手动切换
- **FR-06.2** 拖拽热区在无文件拖入时显示居中引导文案 + 虚线边框
- **FR-06.3** 拖拽悬停时：虚线边框变为实线高亮 + 背景色加深 + 中心图标缩放弹性动效
- **FR-06.4** 加密/解密进行中：显示进度条（百分比 + 当前速度 MB/s + 预估剩余时间）
- **FR-06.5** 操作完成：绿色 toast 通知 + 产物文件路径可点击打开所在文件夹
- **FR-06.6** 窗口尺寸：默认 900×640px，最小 600×400px，支持自由缩放
- **FR-06.7** 无菜单栏，所有操作通过主界面按钮和拖拽完成
- **FR-06.8** 加密和解密为两个 Tab 页签切换，或单界面根据拖入文件类型（普通文件 vs `.enc` 文件）自动判断模式
- **FR-06.9** 分卷配置面板必须展示简短说明：分卷用于降低云盘上传失败后的重试粒度，不保证源文件局部修改后只重传对应分卷

---

## 5. 技术架构

### 5.1 技术栈

| 层级 | 技术选型 | 理由 |
|------|---------|------|
| **桌面框架** | Tauri 2.x | 原生性能，极小体积（<5MB），Rust 后端直接调用 OS 级加密 API |
| **前端** | React 18 + TypeScript + Vite | 生态最成熟，TypeScript 支持最好，Tauri 官方模板首选 |
| **UI 组件库** | 无框架依赖，手写 CSS + CSS 变量主题系统 | 保持极小体积，避免引入整套组件库的冗余代码 |
| **加密库 (Rust)** | `aes-gcm` + `argon2` + `hkdf` + `sha2` + `rand` (RustCrypto 生态) | 纯 Rust 实现，无 C FFI 依赖；通过 AEAD + KDF/HKDF 组合支持密码模式和密钥文件模式 |
| **打包 (Rust)** | `tar` crate | 流式 tar 打包/解包，不落地临时文件 |
| **密码强度** | `zxcvbn-rs` (Rust crate) | 纯 Rust 移植，在前端通过 Tauri command 调用，无前端依赖 |
| **文件对话框** | `rfd` (Rust File Dialog) 或 Tauri 内置 dialog API | 调用系统原生文件选择器 |
| **构建目标** | macOS (aarch64 + x64)、Windows (x64)、Linux (AppImage + deb) | 覆盖主流桌面平台 |

### 5.2 项目结构

```
sec-drop/
├── src-tauri/                 # Rust 后端 (Tauri)
│   ├── src/
│   │   ├── main.rs            # Tauri 入口，注册命令
│   │   ├── crypto/
│   │   │   ├── mod.rs
│   │   │   ├── encrypt.rs     # AES-256-GCM 加密逻辑
│   │   │   ├── decrypt.rs     # AES-256-GCM 解密逻辑
│   │   │   ├── key.rs         # Argon2id 密钥派生
│   │   │   └── format.rs      # .enc 文件格式序列化/反序列化
│   │   ├── archive/
│   │   │   ├── mod.rs
│   │   │   ├── pack.rs        # 文件夹流式 tar 打包
│   │   │   └── unpack.rs      # tar 解包还原文件夹
│   │   ├── split/
│   │   │   ├── mod.rs
│   │   │   ├── chunk.rs       # 分卷切割与合并
│   │   │   └── metadata.rs    # 分卷元数据读写
│   │   ├── commands.rs        # Tauri #[command] 暴露给前端的所有函数
│   │   └── error.rs           # 统一错误类型定义
│   ├── Cargo.toml
│   └── tauri.conf.json        # Tauri 配置（窗口、权限、安全策略）
├── src/                       # React 前端
│   ├── App.tsx
│   ├── main.tsx
│   ├── components/
│   │   ├── DropZone.tsx       # 拖拽热区组件
│   │   ├── PasswordInput.tsx  # 密码输入 + 强度条组件
│   │   ├── ProgressBar.tsx    # 加密/解密进度组件
│   │   ├── ModeSwitch.tsx     # 加密/解密模式切换
│   │   ├── SplitConfig.tsx    # 分卷配置面板
│   │   └── Toast.tsx          # 通知组件
│   ├── hooks/
│   │   ├── useEncrypt.ts      # 加密逻辑 hook
│   │   ├── useDecrypt.ts      # 解密逻辑 hook
│   │   └── useFileDrop.ts     # 文件拖拽 hook
│   ├── store/
│   │   └── app.ts             # Zustand 全局状态
│   ├── styles/
│   │   ├── variables.css      # CSS 变量（主题色、间距、圆角）
│   │   ├── theme-dark.css     # 暗黑主题变量值
│   │   ├── theme-light.css    # 明亮主题变量值
│   │   └── animations.css     # 关键帧动画定义
│   └── types/
│       └── index.ts           # TypeScript 类型定义
├── tests/                     # 集成测试
│   ├── encrypt-decrypt.rs     # Rust 端加密解密往返测试
│   ├── split-merge.rs         # 分卷合并往返测试
│   └── fixtures/              # 测试用固定文件
├── package.json
├── vite.config.ts
└── tsconfig.json
```

### 5.3 架构图（文字描述）

```
┌─────────────────────────────────────────────────┐
│                    React 前端                       │
│  ┌──────────┐ ┌──────────┐ ┌──────────────────┐  │
│  │ DropZone │ │Password  │ │ ProgressBar      │  │
│  │          │ │Input     │ │ SplitConfig       │  │
│  └────┬─────┘ └────┬─────┘ └────────┬─────────┘  │
│       │             │               │             │
│       └─────────────┼───────────────┘             │
│                     │ Tauri invoke()               │
└─────────────────────┼─────────────────────────────┘
                      │ IPC (JSON serialized)
┌─────────────────────┼─────────────────────────────┐
│              Rust 后端 (Tauri)                      │
│                     │                              │
│  ┌──────────────────┴──────────────────────────┐  │
│  │              commands.rs                     │  │
│  │  #[tauri::command] fn encrypt_file(...)      │  │
│  │  #[tauri::command] fn decrypt_file(...)      │  │
│  │  #[tauri::command] fn generate_password(...) │  │
│  └──┬───────────┬──────────┬───────────────────┘  │
│     │           │          │                       │
│  ┌──▼──┐  ┌────▼────┐ ┌──▼──────────┐            │
│  │crypto│  │archive  │ │split        │            │
│  │module│  │module   │ │module       │            │
│  └──────┘  └─────────┘ └─────────────┘            │
│                                                    │
│  Network Access: DENIED (CSP + capability allowlist)│
└────────────────────────────────────────────────────┘
```

### 5.4 安全沙盒配置

`tauri.conf.json` 中必须配置：

```json
{
  "app": {
    "security": {
      "csp": "default-src 'none'; script-src 'self'; style-src 'self'; img-src 'self'; font-src 'self'"
    }
  }
}
```

- 禁用前端远程内容加载（`default-src 'none'`），并显式限制脚本、样式、图片和字体只能加载本地打包资源
- Tauri capability allowlist 只开放必要的 window、dialog、filesystem 读写权限；不启用 HTTP client、shell、notification、updater 等网络或命令执行相关 plugin
- 构建产物签名：macOS 进行代码签名 + 公证（Notarization），Windows 进行 Authenticode 签名
- 发布前必须通过运行期网络审计确认 Rust 后端和前端均无主动网络连接；CSP 不得被视为完整网络隔离方案

---

## 6. 数据流与状态机

### 6.1 加密数据流

```
用户拖入文件/文件夹
        │
        ▼
[前端] 获取文件路径列表 (Tauri DragDropEvent)
        │
        ▼ invoke('encrypt_file', { paths, password, split_config })
        │
        ▼
[Rust] 1. 判断路径是文件还是目录
        │
        ├── 文件 → 直接打开 File
        └── 目录 → 创建 tar Builder，递归添加目录条目
        │
        ▼
[Rust] 2. 凭证处理与密钥派生
       - 密码模式：生成 256-bit kdf_salt，password + kdf_salt → Argon2id → master key
       - 密钥文件模式：读取 32 bytes .key 作为 master key
       - 生成独立的 256-bit file_salt，master key + file_salt → HKDF-SHA256 → AEAD key
        │
        ▼
[Rust] 3. 写入认证头部和加密元数据
       - header 明文但作为 AAD 认证
       - 文件名、文件类型、原始大小、归档标记写入 encrypted metadata
        │
        ▼
[Rust] 4. Chunked AEAD 流式加密 (动态 AEAD chunk)
       - 根据文件大小选择最优 AEAD chunk（16KB ~ 4MB，见 11.1 Q4 AEAD chunk 策略表）
       - 每块: read AEAD chunk → unique nonce → encrypt with AAD → write AEAD chunk record
       - 通过 emit 推送进度到前端
        │
        ▼ (若启用分卷)
[Rust] 5. 分卷写出
       - 每个分卷写入自描述头部和分卷元数据
       - 顺序写出 .enc.001, .enc.002...
        │
        ▼
[前端] 收到完成事件 → 显示绿色 toast + 文件路径
```

### 6.2 解密数据流

```
用户拖入 .enc 文件 + 输入密码 (或拖入 .key)
        │
        ▼
[前端] invoke('decrypt_file', { enc_path, password, output_dir })
        │
        ▼
[Rust] 1. 读取 .enc 头部
       - 校验 magic/version/header_len
       - 提取 credential_mode、KDF/AEAD 参数、file_id、header_hash
       - (若分卷) 扫描同目录其余分卷，验证完整性
        │
        ▼
[Rust] 2. 密钥派生
       - 密码模式：password + kdf_salt → Argon2id → master key
       - 密钥文件模式：.key 32 bytes → master key
       - master key + file_salt → HKDF-SHA256 → AEAD key
        │
        ▼
[Rust] 3. 认证并解密 metadata 和 AEAD chunk records
       - (若分卷) 按 file_id 和序号排序
       - 每个 AEAD chunk 先验证 AEAD tag，再写入临时文件
        │
        ├── 校验失败 → 返回 Err(DecryptError::WrongPassword)
        └── 校验成功 → 继续
        │
        ▼
[Rust] 4. 所有 chunk 认证通过后，根据 encrypted metadata 判断是否需要 tar 解包
        │
        ├── input_type = directory → tar 解包到目标目录
        └── input_type = file → 直接写出原始文件
        │
        ▼
[前端] 收到完成事件 → 显示绿色 toast + 打开文件夹按钮
```

### 6.3 应用状态机

```
                    ┌─────────┐
       启动应用 →   │  IDLE   │
                    └────┬────┘
                         │
           拖入普通文件/文件夹
                         │
                         ▼
                    ┌─────────┐
                    │CONFIGURE│  ← 密码输入 / 分卷配置 / 随机密码保存确认
                    └────┬────┘
                         │ 点击"加密"且凭证门控通过
                         ▼
                    ┌─────────┐
                    │ENCRYPTING│ ← 进度条展示
                    └────┬────┘
                         │ 完成 / 取消 / 出错
                         ▼
                    ┌─────────┐
                    │  RESULT │  ← toast + 打开文件夹
                    └────┬────┘
                         │
                         ▼
                    ┌─────────┐
                    │  IDLE   │
                    └─────────┘

                    ┌─────────┐
       拖入 .enc  → │  IDLE   │
                    └────┬────┘
                         │
                         ▼
                    ┌─────────┐
                    │UNLOCK   │  ← 密码输入 / 拖入 .key
                    └────┬────┘
                         │ 验证通过
                         ▼
                    ┌──────────┐
                    │DECRYPTING│ ← 进度条展示
                    └────┬─────┘
                         │ 完成 / 取消 / 出错
                         ▼
                    ┌─────────┐
                    │  RESULT │
                    └────┬────┘
                         │
                         ▼
                    ┌─────────┐
                    │  IDLE   │
                    └─────────┘
```

---

## 7. 错误处理与边界情况

### 7.1 密码/密钥错误

| 场景 | 处理方式 | 用户提示 |
|------|---------|---------|
| 输入错误密码 | AEAD tag 校验失败 → 终止解密，清理临时文件，不在目标路径留下任何部分明文 | "密码错误或文件已损坏" |
| 拖入错误的 `.key` 文件 | AEAD tag 校验失败 → 同上 | "此密钥文件与加密文件不匹配" |
| 连续 3 次密码错误 | 无锁定（本地工具不需要防暴力破解锁定），但记录尝试次数 toast 提示 | "已尝试 3 次，请确认密码正确" |

### 7.2 文件系统错误

| 场景 | 处理方式 | 用户提示 |
|------|---------|---------|
| 源文件不存在（拖入后删除） | 加密前检查文件是否存在，不存在则终止 | "文件不存在：/path/to/file" |
| 目标路径已有同名文件 | 弹出确认对话框：覆盖 / 重命名 / 取消 | "xxx 已存在，是否覆盖？" |
| 磁盘空间不足 | 写入前尽最大努力按平台能力预估可用空间；若预估失败、不可靠或写入中收到 ENOSPC / 磁盘已满等 OS 错误，终止操作并清理临时产物 | "目标磁盘空间不足（需要 X GB，可用 Y GB）" |
| 无写入权限 | 捕获 `PermissionDenied` 错误 | "无法写入目标路径，请检查文件夹权限" |
| 源文件被占用（Windows 文件锁） | 捕获 OS 错误，提示用户关闭占用程序 | "文件正在被其他程序使用，请关闭后重试" |
| 路径包含非法字符 | 加密前校验路径合法性 | "文件名包含不支持的字符" |

### 7.3 文件格式错误

| 场景 | 处理方式 | 用户提示 |
|------|---------|---------|
| 拖入非 `.enc` 文件到解密模式 | 读取 magic/version/header_len 并解析 header，不是合法 SecureDrop 格式则拒绝 | "此文件不是 SecureDrop 加密文件" |
| `.enc` 文件头部损坏 | 解析头部时捕获反序列化错误 | "加密文件已损坏：无法读取文件头" |
| 分卷文件缺失 | 扫描不全时列举缺失文件 | "缺失分卷：xxx.enc.003, xxx.enc.005" |
| 分卷序号不连续 | 检测到序号跳跃或 file_id 不一致 → 硬失败，不允许继续解密 | "分卷不完整，缺失：xxx.enc.003" |

### 7.4 特殊文件处理

| 场景 | 处理方式 |
|------|---------|
| 空文件 (0 bytes) | 正常加密，输出仅含头部的 `.enc`；解密后还原空文件 |
| 超长文件名 (>255 bytes) | 加密时在 encrypted metadata 中记录完整文件名，解密时若当前文件系统不支持则要求用户确认截断或重命名 |
| 符号链接 | 默认保存符号链接条目本身，不解引用目标；若平台不支持恢复符号链接，则提示用户改为普通文本说明文件或跳过该条目 |
| 隐藏文件（`.` 开头） | 正常包含在文件夹打包中，不过滤 |
| `.DS_Store` / `Thumbs.db` | 文件夹打包时排除常见系统垃圾文件 |
| 超大文件 (>100GB) | 全程流式处理，内存占用保持恒定（≤128MB，动态 AEAD chunk 最大 4MB），依赖 OS 文件缓存 |

### 7.5 用户操作边界

| 场景 | 处理方式 |
|------|---------|
| 加密/解密进行中用户关闭窗口 | 弹出确认框："操作正在进行中，关闭将丢失进度" |
| 加密/解密进行中再次拖入文件 | 忽略，toast 提示"当前操作进行中，请等待完成" |
| 密码输入框粘贴操作 | 允许粘贴，但不在输入框中保持密码历史 |
| 窗口失去焦点 | 无影响，后台继续处理 |

---

## 8. 非功能性需求

### 8.1 安全性

| 需求 | 规范 |
|------|------|
| **零知识原则** | 应用不上传、不传输、不遥测用户文件、密码、密钥或操作记录；通过 CSP、Tauri capability allowlist、禁用网络插件和运行期网络审计共同验证 |
| **加密算法** | v1.0 固定 AES-256-GCM；格式预留 XChaCha20-Poly1305；密钥大小 256 bits |
| **密钥派生** | Argon2id，参数：memory = 64MB, iterations = 3, parallelism = 4 |
| **随机数生成** | 使用 OS 级 CSPRNG（`getrandom` crate → `/dev/urandom` on Unix, `BCryptGenRandom` on Windows） |
| **内存安全** | 密码/密钥使用后立即 zeroize 内存（`zeroize` crate）；不在日志中输出任何密钥相关信息 |
| **认证标签** | 每个 metadata record 和 AEAD chunk record 都必须有 16-byte authentication tag；认证通过前不得写入最终明文路径 |
| **代码签名** | macOS: Apple Developer 签名 + 公证；Windows: Authenticode 签名 |
| **依赖审计** | CI 中运行 `cargo audit`，禁止已知漏洞的依赖版本 |
| **供应链安全** | 最小化依赖树，优先选择 RustCrypto 官方生态 crate |

### 8.2 性能

| 指标 | 目标 | 测量方法 |
|------|------|---------|
| 纯加密吞吐量 | ≥ 200 MB/s (SSD, 单线程，不含 Argon2id、tar、UI 事件) | 1GB 随机数据加密计时 |
| 端到端单文件吞吐量 | ≥ 150 MB/s (SSD, 单线程，含文件 I/O 和 chunk 认证) | 1GB 随机数据完整加密/解密计时 |
| 文件夹小文件吞吐量 | ≥ 20 MB/s 或 ≥ 500 files/s（二者满足其一） | 5000 个小文件打包加密计时 |
| 内存占用（加密/解密） | ≤ 128 MB（恒定，不随文件大小增长） | 处理 50GB 文件时观察 RSS |
| 应用冷启动时间 | ≤ 2 秒 | 从点击图标到 DropZone 可交互 |
| 安装包大小 | ≤ 10 MB（压缩后） | macOS .dmg / Windows .msi |
| UI 响应延迟 | ≤ 100ms（按钮点击到界面反馈） | 进度事件推送延迟 |

### 8.3 兼容性

| 平台 | 最低版本 | 架构 |
|------|---------|------|
| macOS | 11.0 (Big Sur) | aarch64, x86_64 |
| Windows | 10 (build 1809+) | x86_64 |
| Linux | Ubuntu 20.04+ / Debian 11+ / Fedora 36+ | x86_64 |

### 8.4 可用性

- 国际化：v1.0 仅支持中文和英文
- 无障碍：密码输入框支持屏幕阅读器标签；拖拽热区支持键盘导航（Tab 键聚焦 + Enter 打开文件选择器）
- 帮助入口：界面角落提供 `?` 按钮，点击展开简短使用说明（3-5 条核心操作 + GIF 动图）

### 8.5 可维护性

- Rust 代码：`#![deny(unsafe_code)]` 禁止 unsafe 代码（除非加密库内部需要）
- 前端代码：TypeScript strict mode，ESLint 禁止 `any` 类型
- 日志：使用 `tracing` crate，仅写本地日志文件，不包含文件内容或密码
- 错误信息：所有用户可见错误提供中英文双语

---

## 9. 测试策略

### 9.1 测试金字塔

```
        ┌──────────┐
        │  E2E     │  少量手工验证 + 自动截图对比
        │  (5%)    │
       ┌┴──────────┴┐
       │ Integration │  Rust 端往返测试 (加密→解密)
       │   (20%)     │  前端 → Rust IPC 调用测试
      ┌┴──────────────┴┐
      │   Unit Tests    │  crypto::encrypt, crypto::decrypt
      │    (75%)        │  archive::pack, archive::unpack
      └─────────────────┘  split::chunk, password validation
```

### 9.2 关键测试用例

#### 加密往返测试（Rust 端，CI 自动化）

```
test encrypt_decrypt_small_file        // 1KB
test encrypt_decrypt_medium_file       // 10MB
test encrypt_decrypt_large_file        // 1GB (CI 可选)
test encrypt_decrypt_empty_file        // 0 bytes
test encrypt_decrypt_binary_file       // 随机字节，确保逐字节还原
test encrypt_decrypt_unicode_filename  // 中文/emoji 文件名
test encrypt_decrypt_folder            // 多层级目录，含子文件夹
test encrypt_decrypt_symlink           // 符号链接处理
test wrong_password_rejected           // AEAD tag 校验失败
test corrupted_enc_rejected            // 篡改密文 1 bit → 解密失败
test tampered_kdf_salt_rejected        // 篡改 kdf_salt → 解密失败
test tampered_file_salt_rejected       // 篡改 file_salt → 解密失败
test invalid_magic_rejected            // 非 SDRP magic → 格式错误
test tampered_header_rejected          // 篡改 header 任意字段 → 解密失败
test tampered_metadata_rejected        // 篡改 encrypted metadata → 解密失败
test no_partial_plaintext_on_failure   // 密码错误/篡改时目标路径无部分明文
test unique_nonce_per_aead_chunk       // 同一文件内 AEAD chunk nonce 不重复
test decrypt_to_custom_path            // 指定输出目录 → 文件正确写入
test decrypt_to_removable_like_path    // 外置盘/可移动存储等路径 → 正常写入或给出明确 OS 错误
```

#### 分卷往返测试

```
test split_encrypt_decrypt_1gb         // 1GB 文件 → 2×500MB split volumes → 合并解密
test split_missing_volume_error        // 删除中间分卷 → 预期报错
test split_wrong_order_ok              // 乱序拖入分卷 → 自动排序 → 成功解密
test split_single_volume               // 文件小于分卷大小 → 仅一个分卷
test split_exact_boundary              // 文件大小 = 分卷大小整数倍 → 边界正确处理
test split_arbitrary_volume_drag       // 拖入 .enc.003（非首个分卷） → 自动扫描其余分卷
test split_mixed_file_id_rejected      // 混入其他文件分卷 → 硬失败
test split_non_contiguous_rejected     // 分卷序号不连续 → 硬失败
test split_volume_tamper_rejected      // 篡改单个分卷 → 解密失败且无部分明文
```

#### 密码/密钥测试

```
test zxcvbn_weak_password_warning      // "123456" → 红色警告
test zxcvbn_strong_password_no_warning // 随机 16 位 → 绿色
test key_file_decrypt                  // .key 文件解密正确
test wrong_key_file_rejected           // 不匹配的 .key 文件
test key_file_is_raw_32_bytes          // .key 为 32 bytes 随机 key material，不含密码或 metadata
test password_mode_rejects_key_file    // 密码模式产物不接受 .key 解密
test txt_credential_format             // .txt 凭证文件内容完整
```

### 9.3 前端测试

- React 组件单元测试（Vitest + @testing-library/react）：DropZone 拖入事件模拟、PasswordInput 强度条渲染
- 状态管理测试：Zustand store 加密/解密状态流转
- 快照测试：关键组件视觉回归

### 9.4 安全测试

- 加密产物无明文特征：对 `.enc` 文件运行 `ent`（熵检测），确认接近 8 bits/byte
- 网络隔离验证：运行应用后 `lsof` / `tcpdump` 监听 60 秒，确认无外联网络连接
- 内存残留检测：解密完成后 dump 进程内存，搜索原始明文密码和 `.key` 内容（确认已被 zeroize）
- 格式认证验证：篡改 header、metadata、chunk_index、total_aead_chunks、file_id、nonce 任一字段，必须导致解密失败

---

## 10. 里程碑与版本规划

### v0.1 — MVP（核心加密解密闭环）

**预计工期**：4-6 周（1 名全职开发者）

| 交付物 | 描述 |
|--------|------|
| 单文件拖拽加密 | AES-256-GCM，Argon2id 密钥派生，.enc 格式 v1 |
| 单文件拖拽解密 | 密码输入 → 解密 → 原路输出 |
| 密码强度检测 | zxcvbn 集成，实时强度条 |
| 随机密码生成 | 16 位，可调长度；提供复制密码和"我已保存密码"确认 gate |
| 基础 UI | DropZone + 暗黑主题 + 进度条 |
| macOS 构建 | .dmg 安装包 |
| 核心往返测试 | encrypt_decrypt 所有用例通过 |

### v1.0 — 完整功能

**预计工期**：+4-6 周

| 交付物 | 描述 |
|--------|------|
| 文件夹拖入自动打包 | 流式 tar + 加密，解密后自动解包 |
| 解密到指定位置 | [原路解密] + [解密到...] 双按钮 |
| .key 密钥文件导出/使用 | 拖入 .key 免密码解密 |
| .txt 凭证导出 | 明文凭证文件 |
| 云同步分卷加密 | 分卷大小配置 + 智能合并解密 |
| 明亮主题 | CSS 变量切换 |
| Windows + Linux 构建 | .msi + .AppImage / .deb |
| 多语言 | 中文 + 英文 i18n |
| 完整测试套件 | 所有 9.2 节测试用例通过 |

### v1.1+ — 增强

| 特性 | 优先级 | 说明 |
|------|--------|------|
| 拖拽历史记录 | P3 | 最近 10 次操作的文件名和时间（不含密码） |
| 命令行模式 | P3 | `secdrop encrypt ./file` 支持终端调用 |
| 右键菜单集成 | P3 | Windows "发送到" / macOS Services |
| 自定义加密算法选项 | P4 | 允许高级用户选择 XChaCha20-Poly1305 |
| 加密文件预览 | P4 | 不解密时查看 .enc 内原始文件名和加密时间 |
| 自动更新 | P2 | 仅在用户明确开启后启用 Tauri updater plugin，签名验证更新；启用该能力前需重新评审零网络承诺 |

---

## 11. 待决问题与风险

### 11.1 待决技术决策

| # | 问题 | 选项 | 当前倾向 | 决策截止 |
|---|------|------|---------|---------|
| Q1 | 前端框架 | React vs Vue 3 vs Svelte | React（生态最成熟，TypeScript 支持最好，Tauri 官方模板首选） | 已定 |
| Q2 | 文件夹打包算法 | tar vs zip (deflate) | tar（更简单，不引入压缩复杂度；加密后压缩无意义） | 已定 |
| Q3 | zxcvbn 集成方式 | WASM 编译 vs 纯 Rust 移植 `zxcvbn-rs` | `zxcvbn-rs` crate（减少前端依赖，密码强度评估在 Rust 端完成） | 已定 |
| Q4 | AEAD chunk size | 64KB vs 1MB vs 动态 | 动态 AEAD chunk（根据文件大小自适应，见下方 AEAD chunk 策略表） | 已定 |
| Q5 | 是否需要文件压缩层 | 加密前先压缩 vs 直接加密 | 直接加密（密文不可压缩，压缩无意义且增加复杂度） | 已定 |

**Q4 动态 AEAD chunk 策略**：根据源文件大小自动选择最优 AEAD chunk size，平衡内存占用、进度更新频率和 I/O 吞吐：

| 文件大小 | AEAD chunk size | 理由 |
|---------|-----------|------|
| ≤ 1 MB | 16 KB | 小文件需要细粒度进度反馈，内存开销可忽略 |
| 1 MB – 100 MB | 256 KB | 中等文件，进度更新 ~400 次，UI 流畅 |
| 100 MB – 1 GB | 1 MB | 较大文件，吞吐优先，进度更新 ~1000 次 |
| > 1 GB | 4 MB | 超大文件，最大化 I/O 吞吐，减少系统调用开销 |

### 11.2 已知风险

| 风险 | 可能性 | 影响 | 缓解措施 |
|------|--------|------|---------|
| Rust 加密 crate 有未发现的安全漏洞 | 低 | 严重 | 使用 RustCrypto 官方审计过的 crate；CI 运行 `cargo audit`；关注 CVE |
| 跨平台文件路径差异导致 tar 解包路径穿越 | 中 | 严重 | tar 解包前校验每个条目路径，拒绝绝对路径和 `../` 前缀 |
| 超大文件（>100GB）在低内存机器上 OOM | 低 | 中等 | 严格流式处理，单次内存分配上限 128MB；CI 测试 1GB 文件 |
| 用户误解分卷等于内容级增量同步 | 中 | 中等 | UI 和帮助文档明确说明：分卷只优化上传/重试粒度，不保证源文件局部修改后只重传对应分卷 |
| macOS 公证被拒（无 Developer ID） | 中 | 低 | 早期使用自签名；正式发布前申请 Apple Developer 账号 |
| Tauri 2.x API 不稳定 | 低 | 中等 | 锁定 minor 版本，升级前在 CI 跑全量测试 |

---

## 12. 术语表

| 术语 | 定义 |
|------|------|
| **.enc 文件** | SecureDrop 加密产物的文件后缀，包含 magic、format version、认证头部、加密元数据和 chunked AEAD 密文 |
| **.key 文件** | 密钥文件，包含 32 bytes 随机 master key material；不包含用户密码或 metadata，拖入即可解密密钥文件模式产物 |
| **.txt 凭证** | 明文记录加密信息（文件名、密码、时间）的文本文件，供用户存入密码管理器 |
| **Argon2id** | 密钥派生函数（KDF），抗 GPU/ASIC 暴力破解，2015 年密码哈希竞赛冠军 |
| **AES-256-GCM** | 256-bit 密钥的 AES 加密算法，GCM 模式提供加密 + 完整性校验（AEAD） |
| **GCM tag** | AES-GCM 生成的 16 字节认证标签，解密时校验失败意味着密码错误或密文被篡改 |
| **AEAD chunk record** | 协议层加密块，存在于单个 `.enc` 或单个 split volume 内部；默认大小 16KB~4MB，每块使用唯一 nonce 进行 AEAD 加密/认证 |
| **流式处理** | 分块读取源文件并写入 AEAD chunk records，内存占用恒定，不随文件大小增长 |
| **零知识 (Zero-Knowledge)** | 服务提供方（SecureDrop）不知道、不存储、不传输用户的密码或明文 |
| **分卷 / split volume** | 文件层输出分卷，例如 `.enc.001`、`.enc.002`；每个 split volume 包含自描述头部和认证元数据，用于优化上传/重试粒度，不等同于源文件内容级增量同步 |
| **原路解密** | 在 `.enc` 文件所在的同一目录下输出解密产物 |
| **tar 打包** | 将文件夹内所有文件和子目录序列化为单一字节流，保留目录结构和文件元数据 |
