# Fork 说明（有谱多账号管理器）

## 来源同授权

- 本仓库系上游开源项目「叠号」（package 名 `multi-agent-account-manager`）嘅 fork，
  改名为「有谱多账号管理器」自用。
- 上游授权为 **Apache License 2.0**，原文保留喺根目录 `LICENSE`，唔好删。
  按 Apache-2.0 要求：再分发时要保留版权同授权声明，并注明改动（即本文件）。
- 版本号沿用上游 `0.9.18`（`src-tauri/tauri.conf.json`、`src-tauri/Cargo.toml`、
  `package.json` 三处一致），未自行 bump。

## 删咗咩（CI 同配置线）

- `.github/workflows/release.yml`（上游多平台发布流水线，含签名/发布 secret 引用）
- `.github/workflows/sync-server-docker.yml`（sync-server Docker 构建）
- `.github/workflows/sync-sponsors-readme.yml`（赞助名单同步）
- `vite.config.ts` 入面嘅 `hotDistLoaderPlugin`：构建产物唔再尝试由 `hotdist:`
  远程协议加载热更新前端 bundle，直接用内置资源。
- `src-tauri/tauri.conf.json` CSP 入面所有 `hotdist:` / `hotdist.localhost` 来源；
  其余 CSP 指令原样保留（包括 `musespace:` frame 来源）。
- `src-tauri/tauri.desktop.conf.json` 入面嘅 `bundle.externalBin: ["binaries/sing-box"]`，
  文件改为空对象 `{}`；CI 唔再下载/打包 sing-box sidecar。
- `src-tauri/Cargo.toml` 嘅 `homepage`（指向上游站点）。
- bundle targets 由 `["dmg", "nsis", "deb", "appimage"]` 收窄为净 `["app", "dmg"]`。

> 其他线（前端文案、Rust 逻辑入面嘅遥测/赞助/代理池/热更新等）嘅删改唔喺本文件范围，
> 以各自改动记录为准。

## 改咗 / 加咗咩

- `productName`：`叠号` → `有谱多账号管理器`
- `identifier`：`com.ldjx.accountmanager` → `com.yaupou.multi`
  （注意：identifier 变咗，macOS 会当新 app，数据目录同上游版分开，唔会继承旧数据。）
- 新 `.github/workflows/macos-arm64.yml`：
  - `push` 到 `main` 同手动 `workflow_dispatch` 触发；`permissions: contents: read`；
    唔用任何 secret，唔 fetch sing-box。
  - `macos-15`（arm64）runner，Node 22 + `npm ci`，Rust stable +
    `aarch64-apple-darwin` target，`Swatinem/rust-cache` 缓存 `src-tauri/target`。
  - 先用 `scripts/gen-icon.py` 生成 1024×1024 图标源图，再 `tauri icon` 生成全套
    icons（PNG 各尺寸 + `.icns` + `.ico`），所以图标二进制唔使入 git 快照。
  - `npm run tauri -- build --target aarch64-apple-darwin --bundles app` 只砌 `.app`，
    之后 ad-hoc `codesign --sign -` 签名，用 `hdiutil` 砌 UDZO `.dmg`
    （卷名「有谱多账号管理器」，内含 `.app` + `/Applications` 快捷方式），
    `shasum -a 256` 出校验文件，`.dmg` + `.sha256` 一齐 `upload-artifact`
    （保留 30 日）。DMG 文件名用 ASCII：`yaupou-multi-<version>-aarch64.dmg`。
- 新 `scripts/gen-icon.py`：纯 Python 标准库（`zlib`/`struct` 手写 PNG 编码，唔使
  Pillow），生成 1024×1024 RGBA 图标——橙色渐变圆角方底 + 白色粗笔画「有」字形。

## 未核实 / 已知限制

- **未核实**：本机未运行、未构建任何代码；新 workflow 未喺 GitHub Actions 实跑过。
  首次 push 后要睇 Actions 日志确认：`tauri icon` 输出路径、`.app` 产物路径、
  ad-hoc 签名同 `hdiutil` 砌 dmg 全部成功，先算真系通。
- **未公证**：ad-hoc 签名无 Apple Developer ID、未经 notarization，其他 Mac 首次打开
  大概率被 Gatekeeper 拦，要右键「打开」或去系统设置放行。自用可接受，公开分发唔得。
- **未核实**：`src-tauri/icons/` 二进制唔入快照，靠 CI 每次重新生成；
  本地 `npm run tauri dev/build` 前要先手动跑一次
  `python3 scripts/gen-icon.py app-icon.png && npm run tauri -- icon app-icon.png`。
- **未核实**：`public/logos` 嘅 PNG 唔入快照，按现有资料判断唔影响构建（运行时可能
  有 logo 显示唔出），未实际验证。
- **未核实**：sing-box sidecar 已由打包配置移除；如果 Rust/前端代码仍有路径会调用
  sidecar，运行时行为（报错定静默降级）未验证，属其他线跟进范围。
- `tauri.conf.json` 入面 Windows NSIS / Android / iOS 嘅 bundle 小节未动（targets 已
  收窄，唔会构建到），留待日后真系要多平台时再处理。
