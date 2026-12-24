**Task ID:** SA-017
**PR:** #797 https://github.com/wusung/oh-my-moda/pull/797
**分支：** SA-017-swe-20262361
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/SA-017-swe-20262361
**Head：** 3f882691f8addaf62ccb2b2fb2aba4f8354cc245
**標題：** SA-017: 確實限制工具（含 SA-050 第 1 批）
**開立：** task_pr.py 2026-12-25 02:19:24（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
**Task ID：** SA-017（含 SA-050 第 1 批）
**分支：** SA-017-swe-20262361
**Worktree：** /home/ubuntu/Workspace/oh-my-moda-wt/SA-017-swe-20262361
**交接單：** /home/ubuntu/Workspace/oh-my-moda/handoff/SA-017-swe-20262411.md（verify-fail 修正輪，swe-20262411）

**本次修正（依 `handoff/SA-017-verify-fail.md` 第三段「重驗：ba6dd8b89」，實作缺陷）：**
- 刪掉既有行為：agent-prompt、forward-subagent、session、plugin 四個入口建立的 agent 仍送出被裸名 deny 的內建工具。根因：四入口只呼叫 `apply_tool_selection`，未呼叫 `with_tool_rules`（`--allowed-tools`／`--disallowed-tools` 沒進 settings），建立 `Agent` 後也未呼叫 `remove_denied_tools`。
- 修正：四入口在 `load_settings` 後加 `with_tool_rules`（同 `-p`、互動），`Agent::new` 後加 `remove_denied_tools`（同 `-p`）。
- 新測試 `tests/sa017_deny_entrypoints.rs`：agent-prompt、forward-subagent 各含對照組（無 deny 時 bash 在請求中）與 deny 組。兩種請求格式（`function.name`、`name`）都讀取，空清單直接失敗。

**前一輪（ba6dd8b89）已修正、本輪未改動：** AC-016-09 資源工具依修訂後 FR-016-05（`mcp__*` 不移除、受 `--tools` 過濾）；AC-016-04 依 REQ-016「PM 裁決（2026-12-20，backlog e45f4129a）」（小寫別名＋stderr deprecation）；AC-016-11 替代測試改名為 `alt_stop_hook_survives_empty_tools_not_ac016_11`，註明非 AC-016-11 驗收。

**未做的條件（不在本單實作，逐條說明）：**
- **AC-050-04（外掛 skill 內嵌 `` !`touch <檔>` ``）未實作、未驗收。** ommd 沒有 skill 內嵌 shell 的執行路徑（`loop_/skill_call.rs` 只把技能內文送入請求，無 `!` 展開）。內嵌 shell 本體是 SA-331（REQ-302，backlog 狀態 Pending）；沒有執行路徑就無法驗 "不加旗標仍執行"。PM 2026-12-25 釐清列為 dev 要做，與現況衝突，待 lead 裁決（已在 Reply 說明）。
- **AC-016-11 SessionStart 實測**：SessionStart 屬 SA-346（Blocked，REQ-309）第一批，等 SA-346 部署後補驗（PM 釐清）。
- **AC-016-09 第四案的 `ReadMcpResourceDirTool`**：ommd 沒有此工具（REQ-250 範圍），本單不斷言。

**測試（worktree oh-my-moda/ 實跑）：**
- `cargo check --workspace --tests`：exit 0。
- `cargo test --workspace --no-fail-fast`：exit 0；327 個 test result 行，合計 4516 passed、0 failed。`sa017_deny_entrypoints` 4 passed。
- 輸出中含 `stdin_gate::tests::terminal::child` 的 panic 文字，所屬測試仍為通過。

**Commits（git log --oneline main..HEAD）：**
