# SecureDrop Design System

> 基于 PRD.md 和开发路线图的视觉设计文档，包含暗黑模式和明亮模式。

---

## 1. 设计理念

SecureDrop 是一款**本地文件加密工具**，面向普通用户和技术用户。设计应传达三个核心感受：

- **安全感**：深色为主，加密质感，让人信赖——通过色彩、圆角、卡片层次传达"你的数据是安全的"
- **简单直观**：拖拽即用，零配置，无菜单栏——主界面只有一个 DropZone 和必要控件
- **现代专业**：精致但不浮夸，适合 macOS/Windows/Linux 原生桌面应用风格

---

## 2. 应用状态与屏幕

根据 PRD 6.3 状态机和 0.1 线框图规划：

| 状态 | 屏幕描述 |
|------|---------|
| **IDLE** | 空状态：虚线边框 DropZone + 居中引导文案"拖入文件或文件夹开始加密" |
| **CONFIGURE (密码模式)** | 文件信息卡片 + 密码输入框 + 强度条 + [生成随机密码并复制] + [保存密钥文件] + [加密] 按钮 |
| **ENCRYPTING** | 进度条（百分比 + MB/s + ETA） + [取消] 按钮 |
| **RESULT (加密完成)** | 绿色 Toast 通知 + ".enc 已生成" + [打开文件夹] 按钮 |
| **UNLOCK (密码)** | 拖入 .enc → 密码输入框 + [解密] 按钮 + [解密到...] 按钮 |
| **UNLOCK (.key)** | 同时拖入 .enc 或分卷文件夹 + .key → 显示已附加密钥文件 + [解密] 按钮 |
| **DECRYPTING** | 真实进度条（百分比 + MB/s + ETA）+ [取消]，进度来自 Rust `decrypt-progress` 事件 |
| **RESULT (解密完成)** | 绿色 Toast 通知 + "解密完成" + [打开文件夹] 按钮 |

---

## 3. 色彩系统

### 3.1 暗黑模式 (Dark Mode) — 默认

| Token | 色值 | 用途 |
|-------|------|------|
| `--bg-primary` | `#0d1117` | 主背景色 |
| `--bg-secondary` | `#161b22` | 卡片/面板背景 |
| `--bg-tertiary` | `#21262d` | 输入框/控件背景 |
| `--border-default` | `#30363d` | 默认边框（虚线 DropZone） |
| `--border-hover` | `#3fb950` | 拖拽悬停高亮边框 |
| `--text-primary` | `#f0f6fc` | 主文本色 |
| `--text-secondary` | `#8b949e` | 次要文本/说明 |
| `--text-muted` | `#484f58` | 占位符/禁用文本 |
| `--accent-primary` | `#3fb950` | 主色调（绿色，代表安全/成功） |
| `--accent-primary-hover` | `#2ea043` | 主色调悬停 |
| `--accent-danger` | `#f85149` | 错误/危险（红色） |
| `--accent-warning` | `#d29922` | 警告（黄色） |
| `--accent-info` | `#58a6ff` | 信息（蓝色） |
| `--toast-success-bg` | `#1a3a2a` | 成功 Toast 背景 |
| `--toast-error-bg` | `#3a1a1a` | 错误 Toast 背景 |
| `--progress-bg` | `#21262d` | 进度条背景 |
| `--progress-fill` | `#3fb950` | 进度条填充 |
| `--shadow-glow` | `rgba(63, 185, 80, 0.15)` | DropZone 悬停光晕 |

### 3.2 明亮模式 (Light Mode)

| Token | 色值 | 用途 |
|-------|------|------|
| `--bg-primary` | `#ffffff` | 主背景色 |
| `--bg-secondary` | `#f6f8fa` | 卡片/面板背景 |
| `--bg-tertiary` | `#e8eaed` | 输入框/控件背景 |
| `--border-default` | `#d0d7de` | 默认边框（虚线 DropZone） |
| `--border-hover` | `#2ea043` | 拖拽悬停高亮边框 |
| `--text-primary` | `#1f2328` | 主文本色 |
| `--text-secondary` | `#656d76` | 次要文本/说明 |
| `--text-muted` | `#8c959f` | 占位符/禁用文本 |
| `--accent-primary` | `#2ea043` | 主色调（绿色） |
| `--accent-primary-hover` | `#238636` | 主色调悬停 |
| `--accent-danger` | `#d1242f` | 错误/危险（红色） |
| `--accent-warning` | `#9a6700` | 警告（黄色） |
| `--accent-info` | `#0969da` | 信息（蓝色） |
| `--toast-success-bg` | `#dafbe1` | 成功 Toast 背景 |
| `--toast-error-bg` | `#ffebe9` | 错误 Toast 背景 |
| `--progress-bg` | `#e8eaed` | 进度条背景 |
| `--progress-fill` | `#2ea043` | 进度条填充 |
| `--shadow-glow` | `rgba(46, 160, 67, 0.12)` | DropZone 悬停光晕 |

---

## 4. 字体系统

遵循 PRD FR-06 规范：

```css
font-family: -apple-system, BlinkMacSystemFont, "Segoe UI", "Noto Sans", Helvetica, Arial, sans-serif;
```

| 层级 | 字号 | 字重 | 用途 |
|------|------|------|------|
| Display | 24px / 1.75rem | 600 (Semi Bold) | 主标题/引导文案 |
| Headline | 18px / 1.125rem | 600 | 卡片标题/模式标签 |
| Body | 14px / 0.875rem | 400 | 正文/说明文字 |
| Body Strong | 14px | 600 | 标签/强调文本 |
| Caption | 12px / 0.75rem | 400 | 辅助信息/进度数据 |
| Code | 13px / 0.8125rem | 500 | 文件名/密码等代码字体 (SF Mono / Consolas) |

---

## 5. 形状与圆角

| Token | 值 | 用途 |
|-------|---|------|
| `--radius-sm` | `4px` | 按钮、输入框、标签 |
| `--radius-md` | `8px` | 卡片、DropZone、Toast |
| `--radius-lg` | `12px` | 大面板、模态框 |
| `--radius-full` | `9999px` | 进度条、Pill 标签 |

---

## 6. 间距系统

基于 4px 递增：

| Token | 值 |
|-------|---|
| `--space-xs` | `4px` |
| `--space-sm` | `8px` |
| `--space-md` | `16px` |
| `--space-lg` | `24px` |
| `--space-xl` | `32px` |
| `--space-2xl` | `48px` |
| `--space-3xl` | `64px` |

---

## 7. 阴影系统

### 暗黑模式

| Token | 值 | 用途 |
|-------|---|------|
| `--shadow-card` | `0 1px 3px rgba(0,0,0,0.3)` | 卡片浮动 |
| `--shadow-toast` | `0 4px 12px rgba(0,0,0,0.4)` | Toast 弹出 |
| `--shadow-glow` | `0 0 0 2px rgba(63,185,80,0.15)` | DropZone 悬停光晕 |
| `--shadow-button` | `0 1px 2px rgba(0,0,0,0.2)` | 按钮投影 |

### 明亮模式

| Token | 值 | 用途 |
|-------|---|------|
| `--shadow-card` | `0 1px 3px rgba(0,0,0,0.08)` | 卡片浮动 |
| `--shadow-toast` | `0 4px 12px rgba(0,0,0,0.1)` | Toast 弹出 |
| `--shadow-glow` | `0 0 0 3px rgba(46,160,67,0.12)` | DropZone 悬停光晕 |
| `--shadow-button` | `0 1px 2px rgba(0,0,0,0.06)` | 按钮投影 |

---

## 8. 动效规范

| 动效 | 时长 | 缓动 | 说明 |
|------|------|------|------|
| DropZone 边框过渡 | 200ms | ease-out | 拖入悬停时 dashed → solid 高亮 |
| 图标弹性缩放 | 300ms | spring | DropZone 中心图标 bounce 效果 |
| Toast 滑入 | 300ms | ease-out | 从右侧滑入 + 淡入 |
| Toast 消退 | 200ms | ease-in | 3秒后自动消退 |
| 进度条填充 | 400ms | ease-out | 百分比增长动画 |
| 按钮悬停 | 150ms | ease-out | 背景色/投影变化 |
| 模式切换 | 250ms | ease-in-out | 加密/解密模式切换过渡 |

---

## 9. 组件规范

### 9.1 DropZone（拖拽热区）

- 尺寸：窗口 900×640px 内，DropZone 占主要区域，四周留 48px padding
- IDLE 状态：虚线边框 `2px dashed var(--border-default)`，圆角 `var(--radius-md)`
- 悬停状态：实线边框 `2px solid var(--border-hover)` + 背景微亮 + `box-shadow: var(--shadow-glow)`
- 中心图标：大号加密/解密图标（64×64px）+ 引导文案
- 文件信息卡片：在 DropZone 顶部或内部横向展示，包含文件名、大小、类型图标

### 9.2 密码输入框

- 宽度：360px, 居中
- 右侧显示/隐藏切换使用 CSS 图标按钮，必须使用 `--text-secondary` / `--accent-info` 等主题变量适配明暗主题，禁止使用 emoji 作为功能图标
- 下方：zxcvbn 强度条（4段，红→黄→绿渐变）
- 密码强度等级文字：弱(红) / 中等(黄) / 强(绿)

### 9.3 按钮

| 类型 | 背景 | 文字 | 用途 |
|------|------|------|------|
| Primary | `--accent-primary` | `#fff` | 主要操作：加密、解密 |
| Secondary | `--bg-tertiary` | `--text-primary` | 次要操作：生成密码、复制 |
| Danger | `transparent` | `--accent-danger` | 取消、关闭 |
| Ghost | `transparent` | `--text-secondary` | 帮助 ?、主题切换 |

按钮高度：36px (默认) / 44px (大按钮，用于 DropZone 下方主操作)
按钮圆角：`var(--radius-sm)` = 4px

### 9.4 进度条

- 高度：8px
- 背景：`--progress-bg`
- 填充：`--progress-fill`
- 圆角：`--radius-full`
- 下方显示：百分比 (左) + MB/s (中) + ETA (右)
- 右侧：[取消] 文字按钮

### 9.5 Toast 通知

- 位置：标题栏下方右侧，距离右边缘 16px，避免遮挡帮助/主题切换按钮
- 宽度：320px
- 圆角：`var(--radius-md)`
- 包含：图标 + 文字 + 关闭按钮
- 成功：绿色背景 `--toast-success-bg`
- 错误：红色背景 `--toast-error-bg`
- 自动消退：3秒
- 标题栏主题按钮右侧提供通知铃铛，点击展开通知历史。
- 通知铃铛与标题栏其它 ghost 图标一致：无独立圆角底板、无边框，使用 `currentColor` 线性 SVG bell 和红色数字角标，明暗主题跟随标题栏变量，禁止使用 emoji。
- 通知历史展开后，点击通知框外任意位置收起，点击通知框内操作不收起。
- 通知历史默认显示最近 5 条；[查看更多] 每次追加 5 条，也可在面板内滚动查看。
- 通知历史面板提供 [清除通知]，仅清除历史，不影响当前正在显示的 toast。
- 分卷加密成功通知只显示生成的同名前缀文件夹名，不展示所有分卷路径；文件名过长时最多显示 3 行并断词保护。

### 9.6 分卷配置面板

- Toggle 开关：[启用云同步分卷优化]
- 下拉菜单：500MB / 1GB / 2GB / 自定义
- 说明文字：caption 字号，text-secondary 颜色
- 仅当源文件大小大于当前分卷大小时允许开启分卷；否则开关置灰并显示原因。
- 如果已开启分卷后文件/分卷大小变化导致配置无效，主加密按钮置灰，避免生成无意义的单分卷输出。
- 输出结果：普通 `.enc` 会被拆进同名前缀文件夹，例如 `video.mov.enc/video.mov.enc.001`、`video.mov.enc/video.mov.enc.002`。
- 密码模式下若启用“同步保存密码凭证 .txt”，凭证文件写在分卷文件夹的上一级目录，而不是分卷文件夹内。
- 解密分卷时只能拖入分卷文件夹；单独拖入 `.enc.001` 等分卷文件必须失败并提示“分卷文件解密需要选择加密后的文件夹进行才能进行解密”。
- 分卷文件夹内缺失分卷、序号不连续、混入非本组分卷时硬失败，不输出部分明文。
- 隐私边界：软件不得因为用户拖入单个分卷文件，就自动读取该文件所在目录的其它文件。

### 9.7 输出目录

- 加密和解密配置区均显示：[输出目录] + 当前目录路径 + [选择]
- 默认：源文件所在目录
- 选择后：文件输出到用户指定目录
- 同名文件：不覆盖，按浏览器下载规则生成 `文件名 (1).扩展名`、`文件名 (2).扩展名`
- 保存密钥文件：跟随最终加密产物目录，同样不覆盖同名文件

### 9.8 Phase 3 凭证与目录模式

- 加密配置区使用分段控件切换：密码模式 / `.key` 模式。
- 密码模式：显示密码框、强度条、[生成随机密码]、[同步保存密码凭证 .txt]。
- `.key` 模式：不显示密码框；加密时在 `.enc` 同目录写出 raw 32 bytes `.key` 文件。
- 解密 `.key` 文件：用户同时拖入 `.enc`（或分卷文件夹）与 `.key`，界面显示“已附加 .key 密钥文件”；未附加时解密按钮禁用。
- 文件夹加密：拖入目录后显示“检测到文件夹，将执行内存 tar 打包后加密”；解密时按 metadata 自动解包到目标目录。
- 主题：右上角月亮/太阳按钮切换 `.dark` / `.light` 主题。
- i18n：右上角语言按钮在中文和英文之间切换核心操作文案；中文为默认语言。

---

## 10. 窗口规范

- 默认尺寸：900×640px，运行时应用容器填满当前窗口
- 最小尺寸：600×400px
- 支持自由缩放
- 无标题栏菜单，所有操作在主界面完成
- 窗口标题："SecureDrop"
- 主题切换按钮：右上角小图标（太阳/月亮），点击切换暗黑/明亮模式

---

## 11. 设计交付物清单

### Stitch 设计产出

| # | 屏幕 | 暗黑模式 | 明亮模式 |
|---|------|---------|---------|
| 1 | IDLE — 空状态 DropZone | ✓ | ✓ |
| 2 | CONFIGURE — 密码模式（文件已拖入） | ✓ | ✓ |
| 3 | ENCRYPTING — 加密进度 | ✓ | ✓ |
| 4 | RESULT — 加密完成 | ✓ | ✓ |
| 5 | UNLOCK — 解密密码输入 | ✓ | ✓ |

### 后续 Figma 产出（Phase 0 参考 roadmap）

线框图、交互原型、最终视觉稿 — 使用 Figma 制作，详见 roadmap 0.1~0.3。
