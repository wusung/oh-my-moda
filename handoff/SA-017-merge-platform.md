**Task ID:** SA-017
**PR:** #797 https://github.com/wusung/oh-my-moda/pull/797
**分支：** SA-017-swe-20262361
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/SA-017-swe-20262361
**Head：** be6258960f406153083ef9d1a422297c78a7eefb
**標題：** SA-017: 確實限制工具（含 SA-050 第 1 批）
**開立：** task_pr.py 2026-12-24 22:18:07（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
**Task ID：** SA-017（含 SA-050 第 1 批）
**分支：** SA-017-swe-20262361
**Worktree：** /home/ubuntu/Workspace/oh-my-moda-wt/SA-017-swe-20262361
**交接單：** /home/ubuntu/Workspace/oh-my-moda/handoff/SA-017-swe-20262361.md（Reply 區「swe-20262361 完工回報」）

**Commits（git log --oneline main..HEAD）：**
```
be6258960 Merge branch 'main' into SA-017-swe-20262361
dcf713dc3 SA-017: 確實限制工具（含 SA-050 第 1 批）
fc179aecb SA-017: 新增 REQ-016／REQ-050 驗收測試（實作前失敗）
```

**改了什麼與原因：**
- `cli/src/tools/selection.rs`（新）：啟動時一次決定工具清單（`--tools` 覆寫設定檔 `tools`；`default` 單獨出現＝未指定；`--restricted` 的移除清單）。
- `agent/src/agent.rs`：`Agent::new` 為唯一登記點，套用 `settings.tool_removals`；子代理繼承同一份 settings。
- `cli/src/tools.rs`、`args.rs`：移除舊的 `get_effective_tools_tools`／`register_effective_tools`；`--tools` 改為變長引數並以 `tool_tokens` 切分；init 由 agent 實際清單產生（`Agent`→`Task`，去重）。
- `cli/src/commands/{default,session,plugin,forward_subagent,agent_prompt}.rs`、`interactive.rs`：改走 `apply_tool_selection`，移除重複登記。
- `cli/src/setup.rs`：`--restricted` 在設定檔載入前讀 `OMMD_RESTRICTED`、`CLAUDE_CODE_RESTRICTED`；移除與 `--dry-run` 的互斥。
- `config/src/settings.rs`：新增 `tool_removals`（`serde(skip)`，設定檔不能寫入）。
- `config/src/permission_rules/mcp.rs`：**未採用**（已還原；既有設計下 `mcp__*` 不涵蓋資源工具）。
- `docs/usage.md`、`docs/notes/swe/SA-017.md`：說明與根因筆記。

**驗收條件與測試（`crates/oh-my-moda-cli/tests/`）：**
- AC-016-01～11：`sa017_tools.rs`（`ac016_01`～`ac016_11`）。AC-016-04、-09、-11 與條文不同，見交接單。
- AC-050-01、02、03、05、12：`sa050_restricted.rs`。
- L3～L6、L8：`sa017_tools.rs`。
- **AC-050-04 未驗收**：ommd 沒有執行 skill 內嵌 `` !`cmd` `` 的路徑，條文前提不成立，待 PM 裁決（交接單）。

**既有測試期待值的改動（逐一依據條文）：**
- `cli/src/tools/tests.rs`：解析測試改為 `tool_tokens`（AC-016-01、05，FR-016-04）。
- `d095_every_tool.rs`、`d095_tool_rules.rs`：`sendmessage` 改為明確指名（AC-016-02：default 與未指定相同）。
- `d182_remove_fs_tool.rs`：`--tools fs` 改為 `--tools=fs`（FR-016-01 變長引數）。
- `agent/src/agent/tests.rs`：只改呼叫簽名。
- 沒有刪除任何測試。

**測試：** `cargo check --workspace --tests` exit 0；`cargo test --workspace --no-fail-fast` 4512 通過、0 失敗；`module_lint.py` OK（合併 main 後的樹）。

**大量刪除：** 不適用（crates 淨增 261 行）。
