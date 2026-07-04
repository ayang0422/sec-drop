# SecureDrop Agent Guide

本文件给后续开发 agent 使用，精简自 `PRD.md` 和 roadmap。

## Source Of Truth

- `PRD.md` 是产品行为、文件格式、安全边界、验收标准的唯一真源。
- roadmap 只用于阶段顺序和任务拆分；若与 PRD 冲突，必须按 PRD 执行。
- 不要提前实现 v1.1+ 功能，除非用户明确要求。

## Change Workflow
- 修改需求时，先检查 roadmap 是否需要同步更新产品路线和阶段拆分。
- 再按新需求更新设计文档和设计稿 `docs/design/DESIGN.md` 和 `docs/design/phase0-prototype.html`。
- 最后改代码并测试；文档变更和代码变更必须分步提交。

## Superpowers

- 开发过程必须使用 Superpowers 技能。
- 新功能/行为变更先用 brainstorming 或现有计划确认范围。
- 加密、文件格式、错误处理等实现必须按 test-driven-development 推进。
- 遇到 bug/test failure 先用 systematic-debugging；完成前用 verification-before-completion。

## Scope

v0.1 MVP:

- 单文件拖拽加密、单文件拖拽解密。
- 密码输入、强度检测、随机密码生成。
- 随机密码点击生成后必须立即尝试复制到剪切板。
- 暗黑主题、DropZone、进度条、macOS 构建、核心往返测试。

v1.0:

- 文件夹 tar 打包/解包、解密到指定位置。
- `.key` 模式、`.txt` 凭证导出。
- split volumes、明亮主题、i18n、Windows/Linux 构建。

## Crypto Rules

- 不要简化 PRD 的 `.enc` 格式。
- `.enc` 必须包含 magic/version/credential_mode/aead_alg/kdf_alg/header_len/header/encrypted metadata/encrypted AEAD chunk records。
- header 明文但必须作为 AEAD AAD 认证，篡改必须导致解密失败。
- 密码模式：`password + kdf_salt -> Argon2id -> master key`，再用 `master key + file_salt -> HKDF-SHA256 -> AEAD key`。
- `.key` 模式：`.key` 是 32 bytes 随机 master key material，不含密码和 metadata；再用 `file_salt` 经 HKDF 派生 AEAD key。
- v1.0 固定 AES-256-GCM；XChaCha20-Poly1305 只是格式预留。
- 每个 AEAD chunk 必须使用唯一 nonce。
- AEAD chunk AAD 必须绑定 magic/version/file_id/chunk_index/total_aead_chunks/header_hash。
- 认证通过前不得写入最终明文路径；使用临时文件/目录，成功后原子 rename。
- 失败、取消、密码错误时清理临时产物。
- 密码、`.key` 内容、派生 key 使用后 zeroize；不得写入日志。

## Split Volumes

- AEAD chunk record 是协议层加密块；split volume 是文件级分卷，如 `.enc.001`。
- 不要混用这两个概念，代码命名也要区分。
- 每个 split volume 必须自描述，包含 file_id、volume_index、total_volumes、volume_size、original_size、header_hash、credential_mode、KDF/AEAD 参数。
- 拖入任意一个 split volume 时，应扫描同目录其他分卷。
- 缺失、不连续、混入其他 file_id 时必须硬失败。
- 不输出截断视频或部分明文。
- split volume 只优化上传/重试粒度，不承诺源文件局部修改后只重传对应分卷。

## UI Rules

- 默认做可用应用界面，不做营销页。
- 状态包含 IDLE、CONFIGURE、ENCRYPTING、UNLOCK、DECRYPTING、RESULT。
- 加密按钮不再依赖“我已保存密码”确认 gate；密码长度达标即可加密。
- 若用户勾选保存密钥文件，同步在加密产物同目录写出 `源文件名-密钥.txt`。
- 解密时先读 credential_mode：password 显示密码框，key_file 提示拖入 `.key`。
- 分卷配置必须说明：优化上传/重试粒度，不是内容级增量同步。
- 进度显示百分比、MB/s、ETA；错误提示必须具体。

## Tauri Security

- 使用 Tauri 2.x + React 18 + TypeScript + Vite。
- CSP 至少为：`default-src 'none'; script-src 'self'; style-src 'self'; img-src 'self'; font-src 'self'`。
- capability allowlist 只开放必要的 window/dialog/filesystem。
- 不启用 http、shell、notification、updater，除非重新评审零网络承诺。
- 发布前用 `lsof`/`tcpdump` 验证无外联网络连接。

## Testing

- crypto 和 file format 必须 TDD。
- 覆盖 round trip、wrong password、corrupted ciphertext、tampered kdf_salt、tampered file_salt、invalid magic、tampered header、tampered metadata。
- 覆盖 no partial plaintext on failure、unique nonce per AEAD chunk、自定义输出路径。
- split volume 覆盖 missing volume、wrong order、single volume、exact boundary、arbitrary volume drag、mixed file_id、non-contiguous、tampered volume。
- `.key` 覆盖成功解密、错误 key 拒绝、raw 32 bytes、密码模式拒绝 `.key`。

## Commands

项目脚手架完成后优先使用实际脚本；预期包括：

```bash
npm run tauri dev
npm run tauri build -- --debug
cargo test
cargo audit
```

若验证命令无法运行，必须说明原因，不要声称已通过。
