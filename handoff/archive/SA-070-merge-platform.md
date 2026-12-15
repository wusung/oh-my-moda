**Task ID:** SA-070
**PR:** #152 https://github.com/wusung/oh-my-moda/pull/152
**分支：** SA-070-swe-20261374
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/SA-070-swe-20261374
**Head：** fdc4cc027c55eab0364a20876bebf6686a051d58
**標題：** 修正與 main 衝突並降回 module_lint 基準
**開立：** task_pr.py 2026-12-15 08:51:41（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
SA-070 修正：--allowed-tools / --disallowed-tools 實作導致 CI lint 失敗（module_lint 棘輪：loop_.rs 1393 > 基準 1374、process_tool_call 160 > 基準 141），已將檢查邏輯移至獨立模組並降回基準；merge main 解決 PR #152 與 main 的合併衝突。

**Task ID:** SA-070
**分支:** SA-070-swe-20261374
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/SA-070-swe-20261374

`git log --oneline main..HEAD`:
fdc4cc02 SA-070: 記錄 swe-20261382 輪次筆記（CI lint 與 main 衝突退回因由、根因與教訓）
b4030c65 Merge branch 'main' into SA-070-swe-20261374
c435971b SA-070: 解決與 main 合併衝突並降回 module_lint 基準
7df82704 SA-070: 將 --allowed-tools / --disallowed-tools 檢查移至獨立模組，降回 module_lint 基準
0ecc0bc5 SA-070: 實作 --allowed-tools 與 --disallowed-tools 選項

改了哪些檔與原因：
- crates/oh-my-moda-agent/src/loop_/tool_allowlist.rs：新增 pub(super) enforce_tools_allowlist，語義與 SA-070 原實作相同（禁用清單命中，或允許清單非空且未命中 → `Error: tool "<name>" is disallowed`，Err 中止迴路，非零退出）。
- crates/oh-my-moda-agent/src/loop_.rs：把 --allowed-tools / --disallowed-tools 檢查從 process_tool_call 移出，呼叫處改為一行 `tool_allowlist::enforce_tools_allowlist(...)?` 分派，讓 loop_.rs 與 process_tool_call 降回 module-baseline.json 上限。
- scripts/module-baseline.json：下修 process_tool_call 基準（棘輪規則，僅下修）。
- docs/notes/swe/SA-070.md：新增本輪筆記（結果／根因／教訓）。

驗收條件：
- `--allowed-tools` 可被 clap 解析，只允許名單中的工具運行。
- `--disallowed-tools` 可被 clap 解析，禁用名單中的工具。
- 違規時回傳 `Error: tool "<name>" is disallowed`，退出碼非 0。
- 本機 `cargo check --workspace --tests` 與 `cargo test --workspace --no-fail-fast` 均通過（0 失敗）；`module_lint.py` 輸出 MODULE-LINT OK。
