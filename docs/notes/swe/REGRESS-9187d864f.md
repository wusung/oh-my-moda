# REGRESS-9187d864f swe 交接筆記

## 2026-12-21 rel-swe-20262065

**結果：** 部署 9187d864f 後 D-033、SA-100、SA-117、SA-131 新失敗（verify-fail 原文：SA-203 b2581e467 將 `loop_.rs` `apply_gate()`／`should_show_permission_notification()` mode 來源從 `settings.permissions.mode` 改為 `self.plan_mode.get()`，導致 `-p` 非互動工具呼叫預設拒絕與拒絕訊息不含 denied/deny/拒；SA-100 `/usage`、SA-131 `/mcp` 為 slash_commands.rs 未註冊斜線指令）。經實證，`-p` 路徑中 `AgenticLoop.plan_mode` 初始化即為 `settings.permissions.mode`（`Agent::new` → `PlanModeState::new(settings.permissions.mode)` → `loop_.plan_mode = self.plan_mode`），兩者恆等，故改回 `settings.permissions.mode` 於 `-p` 為 no-op，且會導致 sa203_redo_plan_toggle 的 `approved_manual_mode_gates_writes_again`（settings=Plan、session=AcceptEdits 應放行）失敗；本輪未變更 loop_.rs。確定缺口為 slash_commands.rs 缺少 `/usage`、`/cost`、`/stats`、`/mcp`，已補齊（SA-100/SA-131）。

**根因：** SA-100/SA-131 確定為 `slash_commands.rs` 未註冊 `/usage`、`/cost`、`/stats`、`/mcp` 斜線指令（REQ-081/REQ-122）。D-033/SA-117 歸因於 SA-203 權限閘門 mode 來源（per triage），但 `-p` 路徑實證為 no-op，本輪僅修補確定的斜線指令缺口。

**教訓：** 變更 `loop_.rs` 權限閘門前，須先確認 `-p` 路徑中 plan_mode 與 settings.mode 是否恆等，避免無效改動導致 sa203 既有測試回歸；斜線指令缺口應以 `cargo test` 與驗收腳本黑箱確認。
