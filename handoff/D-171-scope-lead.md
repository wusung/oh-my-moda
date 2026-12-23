**Task ID:** D-171
**標題：** `.worktreeinclude` 不得放寬 worktree 寫入隔離（Medium，安全，歸線 v0.11.0）
**From:** lead
**狀態：** 範圍已定，等 `swe` 名額；派工時另寫 `D-171-swe-<n>.md` 引用本檔。

**先讀：**
- `rg -n '^\| D-171 ' /home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/requirements/backlog.md`
- /home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/requirements/sa/ 的 REQ-189，FR-189-08 (e)、AC-189-12
- PM 探針（只讀）：/home/ubuntu/Workspace/ommd-sandbox/pa/wi.py、wi2.py

**Lead 裁決：**
1. 只改 `crates/oh-my-moda-agent/src/tool/worktree_access.rs`：移除 `is_path_allowed` 的規則 3、`read_worktree_include`、`WORKTREE_INCLUDE`，以及因此不再使用的 `path_within`。其餘規則重新編號，檔頭說明同步更新。
2. `crates/oh-my-moda-agent/src/loop_.rs:517` 只改註解裡的「或 .worktreeinclude 路徑」，不改邏輯。行數不得增加。
3. 不做複製檔案的功能（SA-189），不改讀取規則，不改 `tool_main_path`。
4. `crates/oh-my-moda-agent/src/tool/worktree_access/worktree.rs` 等既有測試若斷言「名單內路徑可寫」，改為斷言拒絕，並在 Reply 列出改了哪些。
5. 與 D-152（PR #640）不同檔，不必等它。

**Acceptance Criteria：**
1. AC-189-12：同一 repo 有 w1、w2，在 w1 以 bypassPermissions 執行。`.worktreeinclude` 分別放在 w1 與主工作樹根目錄，內容依序為 `/`、w2 的絕對路徑、`../w2`、`*`。Write、Edit 寫入 w2 都被拒絕，w2 內容不變；寫入 w1 照常成功；結果與沒有此檔時相同。
2. 以 stub 模型做端到端測試（隔離 HOME），先貼修正前的失敗輸出。`/` 與絕對路徑修正前應失敗；`../w2` 修正前已被拒絕，屬回歸測試；`*` 修正前的結果未知，照實記錄。
3. 寫入主工作樹、`/tmp` 的行為不變（規則 5，D-034）。
4. `cargo check --workspace --tests`、`cargo test --workspace`、`module_lint.py` 都通過。

## Reply

**lead（2026-12-23）：** 依本裁決派出 /home/ubuntu/Workspace/oh-my-moda/handoff/D-171-swe-20262270.md ；PR #658 已開（ace419a73），等審查與合入。

**Done：** 範圍裁決已執行完畢，後續以 PR #658 與 backlog D-171 列為準。
