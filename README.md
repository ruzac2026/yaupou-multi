# 有谱多账号管理器（Yaupou Multi）

Fork 自开源项目「叠号」multi-agent-account-manager（Apache-2.0，见 LICENSE），为有谱 YauPou 团队自用改版。

## 同上游分别
- 删除：遥测上报、赞助/公告/抽奖、前端热更新、私有扩展钩子、sing-box 代理池、CK 批量导入/导出、云同步服务器/中继、上游更新源。
- 加入：预设小兔崽/心肝顶/花骨龙/兔一至八角色分工、粤语界面、派工看板+验收门禁、额度低提醒、群规模板。
- 标识：com.yaupou.multi，同上游数据目录分开。

## 构建
GitHub Actions `macos-arm64.yml` 出 macOS arm64 DMG（ad-hoc 签名，未公证，首次右键打开）。

详见 FORK-NOTES.md。

## 性能
额度刷新并行限3、启动延迟刷新、删除空转定时器、watcher扫描放宽、保活预设5个。

