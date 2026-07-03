# SecureDrop Figma 手动设计指南

> 基于 `docs/design/DESIGN.md`，在 Figma 免费版中逐步构建设计系统。
> 预计耗时：2-3 小时（首次完整走通）

---

## 前置准备

1. 打开 [Figma 文件](https://www.figma.com/design/xM5XTJOXlZBLCFasBGjVdI)
2. 确保已登录 Figma 账号（免费版即可）
3. 准备好 `docs/design/DESIGN.md` 在旁边参考

---

## 第一步：文件结构（5 分钟）

### 1.1 创建页面

Figma 的页面列表是扁平的——没有文件夹、没有子页面、没有分组。所以用**特殊命名的空页面**当分隔线和标题。

**操作方法**：左侧 Layers 面板顶部，点击页面名旁边的 `+` 按钮，每点一次新建一个页面，双击名称重命名。

**实际页面名、按顺序创建**（中括号里是用途说明，不要打进去）：

```
#1   ---                        [改名 "Page 1"，一个空页当分隔线]
#2   === Foundations ===        [空页，视觉标题，提示下面几个页属于"基础"组]
#3   Color Tokens               [真正放内容的页面]
#4   Typography                  [真正放内容的页面]
#5   Spacing & Radius            [真正放内容的页面]
#6   ---                        [空页，又一条分隔线]
#7   === Components ===         [空页，视觉标题]
#8   Button                      [真正放内容的页面]
#9   DropZone                    [真正放内容的页面]
#10  PasswordInput               [真正放内容的页面]
#11  ProgressBar                 [真正放内容的页面]
#12  Toast                       [真正放内容的页面]
#13  FileCard                    [真正放内容的页面]
#14  ---                        [空页，分隔线]
#15  === Screens ===            [空页，视觉标题]
#16  Dark - IDLE                 [真正放内容的页面]
#17  Dark - CONFIGURE            [真正放内容的页面]
#18  Dark - ENCRYPTING           [真正放内容的页面]
#19  Dark - RESULT               [真正放内容的页面]
#20  Dark - UNLOCK               [真正放内容的页面]
#21  Light - IDLE                [真正放内容的页面]
#22  Light - CONFIGURE           [真正放内容的页面]
#23  Light - ENCRYPTING          [真正放内容的页面]
#24  Light - RESULT              [真正放内容的页面]
#25  Light - UNLOCK              [真正放内容的页面]
```

创建完 25 页后，左侧 Layers 面板看起来是：

```
---                              ← 灰字（空页），分隔线
=== Foundations ===              ← 灰字（空页），分组标题
Color Tokens
Typography
Spacing & Radius
---                              ← 分隔线
=== Components ===               ← 分组标题
Button
DropZone
PasswordInput
ProgressBar
Toast
FileCard
---                              ← 分隔线
=== Screens ===                  ← 分组标题
Dark - IDLE
Dark - CONFIGURE
Dark - ENCRYPTING
Dark - RESULT
Dark - UNLOCK
Light - IDLE
Light - CONFIGURE
Light - ENCRYPTING
Light - RESULT
Light - UNLOCK
```

> 页名带有 `---` 和 `=== ===` 的只管留着当分隔线和标题，不用往里面放任何东西。实际的设计内容放在它们下面的具体页里。

---

## 第二步：创建 Design Tokens / Variables（30 分钟）

Figma Variables 是比 Styles 更现代的做法，支持 Light/Dark 模式切换。

### 2.1 打开 Variables 面板

右侧面板 → 点击顶部 `Local variables` 图标（六边形），或右键画布空白处 → `Variables` → `Open variables modal`。

### 2.2 创建 Primitives 集合（原始色值）

在 Variables 面板，点击 `+` → `Create variable` → `Color`：

按以下顺序逐个创建（名称 + 色值）：

```
gray/950    #0d1117
gray/900    #161b22
gray/800    #21262d
gray/700    #30363d
gray/500    #484f58
gray/400    #8b949e
gray/200    #d0d7de
gray/100    #f0f6fc
white       #ffffff

green/900   #1a3a2a
green/600   #238636
green/500   #2ea043
green/400   #3fb950
green/100   #dafbe1

red/900     #3a1a1a
red/500     #d1242f
red/400     #f85149
red/50      #ffebe9

yellow/600  #9a6700
yellow/400  #d29922

blue/600    #0969da
blue/400    #58a6ff
```

> 操作：每创建一个变量，双击名称重命名，双击色块粘贴 hex 值。

### 2.3 创建 Color 集合（语义化，Light + Dark 双模式）

这是核心！一个变量有两种模式值，组件绑定它后，整文件一键切换主题。

在 Variables 面板，点击 `+` → `Variable collection` → 命名为 `Color`。

创建 2 个 Mode：`Dark`（默认）和 `Light`。

逐个创建以下变量，**每个变量填两个模式的值**：

| 变量名 | Dark 值 | Light 值 |
|--------|---------|----------|
| `color/bg/primary` | `#0d1117` | `#ffffff` |
| `color/bg/secondary` | `#161b22` | `#f6f8fa` |
| `color/bg/tertiary` | `#21262d` | `#e8eaed` |
| `color/border/default` | `#30363d` | `#d0d7de` |
| `color/border/hover` | `#3fb950` | `#2ea043` |
| `color/text/primary` | `#f0f6fc` | `#1f2328` |
| `color/text/secondary` | `#8b949e` | `#656d76` |
| `color/text/muted` | `#484f58` | `#8c959f` |
| `color/accent/primary` | `#3fb950` | `#2ea043` |
| `color/accent/hover` | `#2ea043` | `#238636` |
| `color/accent/danger` | `#f85149` | `#d1242f` |
| `color/accent/warning` | `#d29922` | `#9a6700` |
| `color/accent/info` | `#58a6ff` | `#0969da` |
| `color/toast/success` | `#1a3a2a` | `#dafbe1` |
| `color/toast/error` | `#3a1a1a` | `#ffebe9` |
| `color/progress/bg` | `#21262d` | `#e8eaed` |
| `color/progress/fill` | `#3fb950` | `#2ea043` |

### 2.4 创建 Spacing 集合

点击 `+` → `Variable collection` → 命名为 `Spacing`，1 个 Mode `Value`。

创建 Number 类型变量：

```
spacing/xs   = 4
spacing/sm   = 8
spacing/md   = 16
spacing/lg   = 24
spacing/xl   = 32
spacing/2xl  = 48
spacing/3xl  = 64
```

### 2.5 创建 Radius 集合

同 Spacing，创建 Number 变量：

```
radius/sm   = 4
radius/md   = 8
radius/lg   = 12
radius/full = 999
```

### 2.6 验证

1. 在 Variables 面板确认有 **4 个 Collection**：Primitives(22 vars)、Color(17 vars, 2 modes)、Spacing(7 vars)、Radius(4 vars)
2. 试试切换 Color collection 的 Mode（Dark ↔ Light），观察色值变化

---

## 第三步：创建组件（60 分钟）

### 3.1 Button 组件

导航到 `Button` 页面。

#### 创建 Primary Button（基础）

1. 按 `F`（Frame tool），画一个 200×44 的 frame
2. 右侧面板 → `Auto layout` → 点 `+`，设置：
   - Direction: Horizontal
   - Align: Center（水平 + 垂直）
   - Padding: 16px 左右, 10px 上下
3. 填充背景：选中 frame → Fill → 点 `⚬` → `Apply variable` → 选 `color/accent/primary`
4. 按 `T`（Text tool），输入"加密"，字体 Inter, Semi Bold, 14px
5. 文字颜色绑定变量 `color/text/primary`（Dark 模式是白色）
6. Corner radius: 点 `⚬` → `Apply variable` → `radius/sm`

#### 创建 Variants（变体）

1. 选中刚做的按钮，复制 3 份（Cmd+D × 3）
2. 分别改为：
   - **Secondary**: 背景绑定 `color/bg/tertiary`，文字 `color/text/primary`
   - **Danger**: 无背景，文字绑定 `color/accent/danger`
   - **Ghost**: 无背景，文字绑定 `color/text/secondary`
3. 选中全部 4 个 → 右键 → `Combine as variants`
4. Property 1 改为 `Variant`，值分别设为 `Primary / Secondary / Danger / Ghost`
5. 给组件集命名为 `Button`

### 3.2 DropZone 组件

导航到 `DropZone` 页面。

1. 画一个 804×496 的 frame（给 48px padding 后等于窗口 900×640 的内容区）
2. Auto layout: Vertical, Center, Gap: 24px
3. Fill: 绑定 `color/bg/secondary`
4. Stroke: 2px, Dash: 6-4（Figma 虚线），颜色绑定 `color/border/default`
5. Corner radius: 绑定 `radius/md`

**内容**：
- 用 `T` 创建文本"拖入文件或文件夹开始加密"，字体 Inter, Semi Bold, 20px，色值绑定 `color/text/primary`
- 下一行："支持任意文件类型和大小"，字体 Inter, Regular, 14px，色值绑定 `color/text/secondary`

**变体**：
- Default（虚线边框）
- Hover（实线边框，颜色 `color/accent/primary`，添加一个 glow shadow）

### 3.3 PasswordInput 组件

1. 画一个 360×44 的 frame → Auto layout: Horizontal, Center
2. Fill: 绑定 `color/bg/tertiary`，Stroke: 1px，绑定 `color/border/default`，Corner: `radius/sm`
3. 内部放一个 Text："输入密码..."（占位符色），再加一个眼睛 icon
4. 下方加一个 360×4 的 frame 作为强度条：
   - 4 个 90×4 的小矩形排成一排
   - 前 2 个填充 `color/accent/warning`（中等强度），后 2 个灰色

**变体**：
- Empty
- Typing（有文字，强度条更新）
- Strong（4 格全绿）

### 3.4 ProgressBar 组件

1. 画 600×8 的 frame → Corner: `radius/full`，Fill: 绑定 `color/progress/bg`
2. 内部画一个 frame 作为 fill → Width 设为 45%（模拟进度），Fill: 绑定 `color/progress/fill`
3. 下方三行小字："45%" / "156 MB/s" / "剩余 8 秒"

### 3.5 Toast 组件

1. 画 320×56 的 frame → Auto layout: Horizontal, Padding: 16px, Corner: `radius/md`
2. 内容：绿色勾 icon + 文字"video.mov.enc 已生成" + 关闭 ✕
3. **变体**：Success（背景 `color/toast/success`）、Error（背景 `color/toast/error`）

### 3.6 FileCard 组件

1. 画 500×64 的 frame → Auto layout: Horizontal, Padding: 16px, Gap: 12px, Corner: `radius/md`
2. Fill: 绑定 `color/bg/secondary`，Stroke: 绑定 `color/border/default`
3. 内容：文件 icon + 文件名（绑定 `color/text/primary`）+ 文件大小（绑定 `color/text/secondary`）+ ✕ 移除

---

## 第四步：组装屏幕（45 分钟）

### 4.1 技巧：用 Frame 的 Mode 切换 Light/Dark

任意 Frame → 右侧面板 → `Layer` → `Variable mode` → 选择 `Color: Dark` 或 `Color: Light`。

### 4.2 Dark - IDLE 屏幕

导航到 `Screens - Dark → IDLE`：
1. 画 900×640 的 frame → Fill: 绑定 `color/bg/primary`
2. 顶部：文字"SecureDrop" + 月亮 icon + 问号 icon（用 Auto layout）
3. 主体：拖入 DropZone 组件的 Default 变体，居中
4. 设置此 frame 的 Color mode = "Dark"

### 4.3 Dark - CONFIGURE 屏幕

1. 复制 IDLE 的 frame
2. 替换 DropZone 区域为：
   - FileCard（显示 video.mov · 2.3 GB）
   - PasswordInput（Empty 变体，含强度条）
   - Button / Secondary "生成随机密码"
   - Checkbox "我已保存密码"
   - Button / Primary "加密"（Disabled）
3. 底部提示文字

### 4.4 Dark - ENCRYPTING 屏幕

- FileCard + ProgressBar + Button / Danger "取消"

### 4.5 Dark - RESULT 屏幕

- 绿色大勾 icon + "加密完成！" + FileCard（显示产物路径）+ Button / Primary "打开文件夹" + Toast / Success

### 4.6 Dark - UNLOCK 屏幕

- 蓝色"解密模式"标签 + FileCard（显示 video.mov.enc）+ PasswordInput + 分隔线 + 虚线框"拖入 .key 文件" + 两个 Button（原路解密 / 解密到...）

### 4.7 Light 模式屏幕

1. 选中已完成的 5 个 Dark 屏幕 frame
2. Cmd+D 复制到 `Screens - Light` 页面
3. 每个 frame → 右侧面板 → `Variable mode` → 切换 `Color: Dark` → `Color: Light`
4. 主题切换 icon 改为太阳 icon
5. 检查所有颜色是否正确自动切换

> 这就是 Variables 带双模式的威力——一个组件实例，改一个 mode 设置，所有颜色自动切换。

---

## 第五步：交互原型（20 分钟，可选）

### 5.1 连线

Figma 右上角切换到 `Prototype` 模式：
1. IDLE 的 DropZone → 拖线到 CONFIGURE → 触发：`On click`
2. CONFIGURE 的 [加密] 按钮 → 拖线到 ENCRYPTING → `On click`
3. ENCRYPTING → 自动延迟 2 秒 → RESULT
4. RESULT → [打开文件夹] → IDLE
5. 同理，解密流程也连线

### 5.2 预览

点击 `▶` Play 按钮，在 Figma 内置浏览器里走通完整流程。

---

## 第六步：导出给前端使用

### 6.1 导出 Variables 为 CSS

1. 安装插件：Figma 社区搜索 `Design Tokens` 或 `Tokens Studio`
2. 或手动对照 DESIGN.md 的 CSS 变量表写 `variables.css`

### 6.2 导出组件标注

1. 选中组件 → 右侧 `Inspect` 面板
2. 查看尺寸、间距、颜色（自动显示变量名）
3. 开发时直接参考

### 6.3 导出切图

选中 icon → 右下 `Export` → `SVG` → 导出。

---

## 快捷操作备忘

| 操作 | 快捷键 |
|------|--------|
| 画 Frame | `F` |
| 画文字 | `T` |
| 画矩形 | `R` |
| Auto Layout | `Shift+A` |
| 复制 | `Cmd+D` |
| 组合为变体 | 选中多个 → 右键 → `Combine as variants` |
| 绑定变量 | 选中属性值 → 点 `⚬` → 选择变量 |
| 切换 Mode | 选中 frame → 右侧 Layer → Variable mode |
| 预览原型 | `▶` 按钮 或 `Cmd+Opt+Enter` |

---

## 完成检查清单

- [ ] 所有颜色使用了 Variables（非硬编码 hex）
- [ ] Color collection 有 Dark / Light 两个 Mode
- [ ] 切换 Frame Mode 时所有颜色正确切换
- [ ] 7 个组件都有完整的变体
- [ ] 10 个屏幕（5 Dark + 5 Light）布局一致
- [ ] Auto Layout 正确（内容变化时不崩）
- [ ] 交互原型可点击走通全流程
