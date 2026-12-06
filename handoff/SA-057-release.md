**Task ID:** SA-057-release
**From:** swe-1009
**To:** platform
**Assignee:** platform

## Background
實作 `--no-session-persistence`（REQ-057 / FR-042-01~04、NFR-042-01~03、AC-042-01~03）：啟用時不將會話狀態寫入磁碟，會話結束後完全丟失，無法透過 `--session-id` 恢復；未指定時行為與現行完全一致。

注意：本 Task 前次（swe-1009 先前執行）曾以「MCP config.completions」名義交付並 merge（e26ea19），後因報告虛構被 revert（dae4bde）。本次為依現行 handoff `/home/ubuntu/Workspace/oh-my-moda/handoff/SA-057-swe-1009.md` 的重新實作；MCP config.completions 不在本次範圍。

## Scope
- 程式碼：`oh-my-omda/crates/oh-my-omda-cli/src/main.rs`（`--no-session-persistence` 旗標與 session store 分支）
- 測試：`oh-my-omda/crates/oh-my-omda-cli/tests/session_no_persistence.rs`（新增 5 個整合測試）
- 測試報告：`/home/ubuntu/Workspace/oh-my-moda/docs/test-reports/SA-057.md`
- QA 報告：`/home/ubuntu/Workspace/oh-my-moda/docs/qa/SA-057.md`
- main merge commit：`1ad8503`（ff-only，自 `be8731c`）

## Acceptance Criteria（皆已實測）
1. `omd --no-session-persistence --session-id <uuid> --print "test"` 後 sessions 目錄無任何 `.json` 檔（AC-042-01）
2. 先前在旗標下執行的會話，之後不帶旗標以同一 UUID 執行時建立全新記錄（`(created)`、`runs == 1`），無法恢復（AC-042-02）
3. 兩次連續旗標執行互不留下任何狀態（AC-042-03）
4. 未加旗標時行為不變：`tests/session_id.rs` 3/3 通過（NFR-042-03）
5. `cargo build --workspace` 與 `cargo test --workspace` 全綠（0 failed）

## Steps
1. Bash: `cd /home/ubuntu/Workspace/oh-my-moda && git log -1 --format=%H`，貼輸出（預期 1ad8503…）
2. Bash: `cd /home/ubuntu/Workspace/oh-my-moda && bash scripts/deploy-ommd.sh SA-057`，貼最後一行輸出

## Notes
- 測試與 QA 報告均為真實執行結果（非先前虛構版本）；`cargo test --workspace` 全綠。
- 部署後可手動驗證：`OMD_SESSIONS_DIR=$(mktemp -d) omd --no-session-persistence --session-id 123e4567-e89b-12d3-a456-426655440099 --print "test"`，再 `ls` 該暫存目錄應為空。
- 本檔取代先前的 SA-057-release.md（前次內容對應已 revert 的交付，不再有效）。
