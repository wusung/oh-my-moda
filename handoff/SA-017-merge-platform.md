**Task ID:** SA-017
**PR:** #797 https://github.com/wusung/oh-my-moda/pull/797
**分支：** SA-017-swe-20262361
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/SA-017-swe-20262361
**Head：** ba6dd8b89990033828d8ad203f31d9d370922232
**標題：** SA-017: 確實限制工具（含 SA-050 第 1 批）
**開立：** task_pr.py 2026-12-25 01:21:38（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
**Task ID：** SA-017（含 SA-050 第 1 批）
**分支：** SA-017-swe-20262361
**Worktree：** /home/ubuntu/Workspace/oh-my-moda-wt/SA-017-swe-20262361
**交接單：** /home/ubuntu/Workspace/oh-my-moda/handoff/SA-017-swe-20262408.md（verify-fail 修正輪，swe-20262408）

**本次修正（依 `handoff/SA-017-verify-fail.md` 第二段「需求待釐清」與 PM 釐清 2026-12-25）：**
- **AC-016-09**：依 SA 修訂後 REQ-016 FR-016-05（05ad14877）。資源工具（`ListMcpResourcesTool`、`ReadMcpResourceTool`）是內建工具：`--tools` 有清單時只在名單內才提供（`catalog.rs` `builtin_listed`）；`--disallowed-tools mcp__*` 不移除它們，只有裸名才移除。還原 e491639aa 對 `permission_rules/mcp.rs`、其單元測試與 sa305 ac08 的改動（該改動依舊 REQ 斷言，已無依據）。測試 `ac016_09_resource_tools_follow_builtin_rules_not_mcp_wildcard` 依 AC 原文四案，stub 宣告 resources 能力並提供一筆 resource，以 init `tools` 判定。
- **AC-016-04**：保留 e491639aa 的實作（小寫別名＋stderr 一行 deprecation），依 REQ-016「PM 裁決（2026-12-20，backlog e45f4129a）」段（OQ-1）。`ac016_04` 斷言 Bash、Read、stderr 恰一行「已棄用」，CC 名稱不印。
- **AC-016-11 替代測試**：改名為 `alt_stop_hook_survives_empty_tools_not_ac016_11`，註明非 AC-016-11 驗收（PM 裁決）。

**未做的條件（依退回檔註明，不在本單實作）：**
- **AC-050-04（外掛 skill 內嵌 `` !`touch <檔>` ``）未實作、未驗收。** 原因：ommd 目前沒有 skill 內嵌 shell 的執行路徑（`grep` 無 `` !` `` 展開；`loop_/skill_call.rs` 只把技能內文送入請求）。內嵌 shell 本體是 SA-331（REQ-302，backlog 狀態 Pending）；backlog SA-122 也註記「沒有內嵌 shell 就無法驗收」。PM 釐清要求「不加旗標仍執行」，這需要 SA-331 的執行路徑，超出本單範圍。待 SA-331 合入後補驗。
- **AC-016-11 SessionStart 實測**：等 SA-346（REQ-309）第一批部署後補驗（PM 釐清）。
- **AC-016-09 第四案的 `ReadMcpResourceDirTool`**：REQ 原文列為第三個資源工具；ommd 沒有此工具（REQ-250 範圍），本單不斷言它。

**測試（worktree oh-my-moda/ 實跑）：**
- `cargo check --workspace --tests`：exit 0。
- `cargo test --workspace --no-fail-fast`：除 `sa017_tools` 的 `ac016_09` 外全部 test result ok。`ac016_09` 首輪失敗是測試期待值大小寫（`Read` → 實際 `read`），已修後單獨重跑：`sa017_tools` 20 passed、`sa305_mcp_tools` 9 passed、`sa050_restricted` 17 passed、MCP 規則單元測試 exit 0。
- 全工作區 doc-test 階段出現 `E0514 found crate … compiled by an incompatible version of rustc`（80 筆，8 個 crate 的 Doc-tests）。以 `RUSTC_WRAPPER= cargo test -p oh-my-moda-hooks --doc` 單獨重跑：ok，判定為本機 sccache 快取 rlib 的環境問題，非本次改動；CI 為最終判定。

**Commits（git log --oneline main..HEAD）：**
