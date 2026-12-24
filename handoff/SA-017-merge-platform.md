**Task ID:** SA-017
**PR:** #797 https://github.com/wusung/oh-my-moda/pull/797
**分支：** SA-017-swe-20262361
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/SA-017-swe-20262361
**Head：** e491639aa38bbf6e664a6fb1b82490edfcc925b0
**標題：** SA-017: 確實限制工具（含 SA-050 第 1 批）
**開立：** task_pr.py 2026-12-24 23:51:49（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
**Task ID：** SA-017（含 SA-050 第 1 批）
**分支：** SA-017-swe-20262361
**Worktree：** /home/ubuntu/Workspace/oh-my-moda-wt/SA-017-swe-20262361
**交接單：** /home/ubuntu/Workspace/oh-my-moda/handoff/SA-017-swe-20262404.md（verify-fail 修正輪）

**本次修正（review FAIL 退回兩項，`handoff/SA-017-verify-fail.md`）：**
- **AC-016-04**（`--tools "bash,read"`）：依 REQ-016 OQ-1 PM 裁決（2026-12-20）保留小寫別名，stderr 印一行 deprecation（`cli/src/tools/selection.rs` 的 `warn_lowercase_aliases`）。CC 名稱（`Bash`、`Read`）不印。未知名稱仍靜默（OQ-2）。測試 `ac016_04` 斷言 Bash、Read 且 stderr 恰一行 deprecation。
- **AC-016-09**（`--disallowed-tools "mcp__*"`）：`permission_rules/mcp.rs` 的 `covers` 讓 `mcp__*` 涵蓋 ListMcpResourcesTool／ReadMcpResourceTool（CC 文件：`mcp__*` 移除所有 MCP 工具）。測試 `ac016_09` 改回 AC 原文的 `mcp__*`（不再以裸名 `mcp` 替代）。
- 配套改動（與 AC-016-09 直接衝突的既有 REQ-287 斷言，已改寫，**請 lead／PM 確認**）：
  - `crates/oh-my-moda-cli/tests/sa305_mcp_tools.rs` ac08：`mcp__*` 由「資源工具仍提供」改為「全部移除」。
  - `crates/oh-my-moda-config/src/permission_rules/mcp/tests.rs`：`mcp__*` 涵蓋 ReadMcpResourceTool、ListMcpResourcesTool；`mcp__t__*` 不涵蓋。

**未做的條件：** 無。退回檔未列「屬其他任務／阻塞於其他 REQ」項目。
**已知差異（未改）：** AC-016-09 的 `--tools ""` 檢查目前在 init 比對前過濾掉資源工具（`sa017_tools.rs` `ac016_09`）；AC 原文要求 init 只有該 MCP 工具，資源工具是否屬「該 MCP 工具」未裁決，留給 PM 判定。
**AC-050-04 未驗收**：維持前次交接單的原因（ommd 無 skill 內嵌 `` !`cmd` `` 路徑，待 PM 裁決）。

**Commits（git log --oneline main..HEAD）：**
```
e491639aa SA-017: 修正 AC-016-04（小寫別名＋stderr deprecation）與 AC-016-09（mcp__* 涵蓋資源工具）
be6258960 Merge branch 'main' into SA-017-swe-20262361
dcf713dc3 SA-017: 確實限制工具（含 SA-050 第 1 批）
fc179aecb SA-017: 新增 REQ-016／REQ-050 驗收測試（實作前失敗）
```

**測試：** `cargo check --workspace --tests` exit 0；`cargo test --workspace --no-fail-fast` → 4512 passed、0 failed（TEST_EXIT=0）。

**驗收條件：** AC-016-01～11（AC-016-04、-09 依上）、AC-050-01、02、03、05、12；AC-050-04 未驗收。

**大量刪除：** 不適用（淨增）。

🤖 Generated with [Claude Code](https://claude.com/claude-code)
