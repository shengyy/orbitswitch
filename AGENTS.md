# OrbitSwitch

在仓库根目录运行门禁。界面外观改动另跑 `bun scripts/screenshot/render.ts`（Chrome、ImageMagick）。

```sh
bun install --frozen-lockfile
bun run check && bun run test && bun run build
(cd src-tauri && cargo fmt --check && cargo clippy --all-targets -- -D warnings && cargo test)
git diff --check
```

- 只管理用户自己的订阅账号与编程额度。切换标签只换视图。代理、共享账号池和自动轮换均超出产品边界。
- 令牌、Cookie 与原始授权链接留在 Rust。前端依据快照展示，通过命令或 Tauri 插件请求操作。截图使用虚构账号，凭据、真实邮箱和个人路径不得入库。
- 客户端可能正在执行 Agent 任务。结束进程或改写登录凭据前，界面须列明影响并取得确认。写入后读回验证，失败则恢复。恢复失败时保持客户端关闭。在用户机器上执行此类验证须先获授权。
- 修改持久化标识或格式时保留目标已有数据，写入并读回验证后才清理来源，中断可重试。客户端行为须经实机验证才可宣称支持，区分只读探测与真实切换。
- 主题分支先开 draft PR，本机检查通过后转 ready，分支包含最新 main 且 gate 通过后 squash 合入。修改保护规则须获授权。
- 用户要求发版时，按 `.github/workflows/release.yml` 文件头的步骤从 main 触发，验收草稿、发布并核对 latest。
