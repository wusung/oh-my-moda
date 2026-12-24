**Task ID:** SA-017
**PR:** #797 https://github.com/wusung/oh-my-moda/pull/797
**分支：** SA-017-swe-20262361
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/SA-017-swe-20262361
**Head：** 7c1ad71a31830d6fd1fa9860e551bc9aa5e10264
**標題：** SA-017: 確實限制工具（含 SA-050 第 1 批）
**開立：** task_pr.py 2026-12-25 03:16:19（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
**Task ID：** SA-017（含 SA-050 第 1 批）
**分支：** SA-017-swe-20262361
**Worktree：** /home/ubuntu/Workspace/oh-my-moda-wt/SA-017-swe-20262361
**交接單：** /home/ubuntu/Workspace/oh-my-moda/handoff/SA-017-swe-20262416.md（verify-fail 修正輪，swe-20262416）

**本輪結果：** 派工依據為 `handoff/SA-017-verify-fail.md` 第四段（733c9a51d）「REQ-016 OQ-5：設定檔 `tools` 鍵保留一版並印 deprecation、文件標示棄用」。
- `crates/oh-my-moda-config/src/settings/layer_merge.rs`：新增 `tools_key_warning`，每個含 `tools` 鍵的檔案層（user／project／local／custom）與 managed 層各印一行棄用警告（指名層與路徑）；`tools` 仍生效。
- `layer_merge/tests.rs`：新增 2 則測試（含 `tools` 的層警告一次且仍生效；不含時無警告）。
- `docs/usage.md`：設定檔 `tools` 標示「已棄用」，改用 `--tools` 或 `permissions.deny`。
- 筆記：`docs/notes/swe/SA-017.md` 2026-12-25 swe-20262416 節（與修正同一 commit）。

**未做的條件（逐條說明）：**
- **AC-050-04（外掛 skill 內嵌 `!`touch <檔>`）未實作、未驗收。** 依 lead 裁決（2026-12-25，`handoff/SA-017-verify-fail.md` 第三段）延後到 SA-331（REQ-302，Pending）；SA-331 驗收加入 AC-050-04。ommd 沒有 skill 內嵌 shell 的執行路徑（`loop_/skill_call.rs` 只把技能內文送入請求，無 `!` 展開）。
- **AC-016-11 SessionStart 實測**：SessionStart 屬 SA-346（Blocked，REQ-309）第一批，等 SA-346 部署後補驗（PM 釐清）。
- **AC-016-09 第四案的 `ReadMcpResourceDirTool`**：ommd 沒有此工具（REQ-250 範圍），本單不斷言。

**測試（worktree oh-my-moda/ 實跑，HEAD 7c1ad71a3 之前的實作＋本修正）：**
- `cargo check --workspace --tests`：exit 0。
- `cargo test --workspace --no-fail-fast`：EXIT=0；326 個 test result 行，合計 4518 passed、0 failed。新增測試 `file_tools_key_warns_deprecated_per_layer`、`file_without_tools_key_has_no_deprecation_warning` 通過。

**Commits（git log --oneline main..HEAD）：**
```
7c1ad71a3 SA-017: 設定檔 tools 鍵保留一版並印棄用警告（REQ-016 OQ-5）；usage 標示棄用；補筆記
733c9a51d SA-017: swe-20262414 筆記（verify-fail 第三段已由 3f882691f 修正，派工依據比對 head 的教訓）
3f882691f SA-017: 四個子命令入口套用 --allowed-tools／--disallowed-tools 並移除裸名 deny 的內建工具（agent-prompt、forward-subagent、session、plugin）；補入口測試
ba6dd8b89 SA-017: AC-016-09 資源工具依 REQ-016 修訂歸為內建工具（mcp__* 不移除、受 --tools 過濾）；AC-016-11 替代測試改名、非 AC-016-11
e491639aa SA-017: 修正 AC-016-04（小寫別名＋stderr deprecation）與 AC-016-09（mcp__* 涵蓋資源工具）
be6258960 Merge branch 'main' into SA-017-swe-20262361
dcf713dc3 SA-017: 確實限制工具（含 SA-050 第 1 批）
fc179aecb SA-017: 新增 REQ-016／REQ-050 驗收測試（實作前失敗）
```

🤖 Generated with [Claude Code](https://claude.com/claude-code)

**已合入：** PR #797 624e422bc88ae802edb248c389df046348b5ac0d（pr_merge.py）
