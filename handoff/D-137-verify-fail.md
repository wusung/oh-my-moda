**Task ID:** D-137
**暫停：** lead 撤回（2026-12-31）：f6b02cfa8 重跑未重現產品缺陷，見 docs/qa/REGRESS-summary-20261231.md；不開修正 swe。
**來源：** REGRESS-2d50520f7-triage.md（驗收回歸，部署 2d50520f7）
**失敗項目：** 驗收回歸 PASS→FAIL（baseline regress-676d51c38.md 為 PASS，當 regress-2d50520f7.md 為 FAIL）

**原因（腳本實測）：**
- FAIL 4-ommdyaml：ommd.yaml 拒絕、使用者層與 ~/.ommd.json 核准：已執行=False（無錯誤訊息）
- FAIL 4-ommdjson：ommd.json 拒絕、使用者層與 ~/.ommd.json 核准：已執行=False（無錯誤訊息）
- PASS 4-settings（.claude/settings.json 相同情境，有正確錯誤訊息）正常，僅 ommd.yaml/ommd.json 設定層異常。

**根因：** PR #1057 (SA-318, commit 333c52a6d / 870b748aa) 在 676d51c38→2d50520f7 間變更了 slash_commands/mcp.rs、slash_commands/registry.rs、context_command.rs、default.rs、print_local.rs，影響了 ommd.yaml/ommd.json 設定層的 MCP 伺服器拒絕與錯誤訊息產出，導致 D-137 驗收失敗。

**建議修正點：** 在原分支（D-137-swe-20262232）修正，本機先跑 `cargo check --workspace --tests` 與 `cargo test --workspace --no-fail-fast` 都通過後 commit。只修本任務的問題。

**分類：** 實作缺陷

**依據：** `/home/ubuntu/Workspace/oh-my-moda/handoff/REGRESS-2d50520f7-triage.md`
