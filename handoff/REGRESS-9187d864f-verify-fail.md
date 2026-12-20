**Task ID:** REGRESS-9187d864f（驗收回歸：部署 9187d864f 後 D-033 SA-100 SA-117 SA-131 新失敗）
**From:** rel-triage（wD:pF8）
**To:** rel-swe（rel-swe-<n>，REL_CAP=2）
**分類：** 實作缺陷
**Background:** 部署 9187d864f（PR #512 D-071，含 merge SA-073/PR #516、SA-203/PR #510、D-071/PR #512）後重跑 qa 驗收，D-033 SA-100 SA-117 SA-131 新失敗。baseline eddb77829 中 D-033/SA-100/SA-117 均為 PASS、SA-131 未列。根因：SA-203（PR #510，commit b2581e467）將 `crates/oh-my-moda-agent/src/loop_.rs` 的 `apply_gate()` 與 `should_show_permission_notification()` mode 來源從 `settings.permissions.mode` 改為 `self.plan_mode.get()`，導致 `-p` 非互動模式工具呼叫被預設拒絕（D-033 stream-json rc=124）與拒絕訊息格式變更不含 `denied`/`deny`/`拒`（SA-117 測試 `grep` 不匹配誤判 FAIL）。SA-100 `/usage` 與 SA-131 `/mcp` 為 `slash_commands.rs` 未註冊的斜線指令（REQ-081 / REQ-122），屬缺失功能。
**根因歸屬：** SA-117、D-033 → SA-203（PR #510）；SA-100、SA-131 → REQ-081／REQ-122（缺失斜線指令）
**修正範圍：** 從 main 修正 `crates/oh-my-moda-agent/src/loop_.rs`（將權限閘門 mode 來源改回 `settings.permissions.mode`，`plan_mode` 僅供 `/plan` 短路與 `/permission-mode` session 覆蓋）與 `crates/oh-my-moda-agent/src/slash_commands.rs`（新增 `/usage`、`/cost`、`/stats`、`/mcp` 處理）。
**驗收條件：** worktree 內 `cargo test --workspace --no-fail-fast` 通過；D-033、SA-100、SA-117、SA-131 驗收腳本皆 PASS。
**交接單：** `/home/ubuntu/Workspace/oh-my-moda/handoff/REGRESS-9187d864f-triage.md`
