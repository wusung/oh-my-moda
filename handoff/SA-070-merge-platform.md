**Task ID:** SA-070
**PR:** #152 https://github.com/wusung/oh-my-moda/pull/152
**分支：** SA-070-swe-20261374
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/SA-070-swe-20261374
**Head：** b4030c65c5d9f762230d9c204cd0ca1afd93f815
**標題：** 修正與 main 衝突並降回 module_lint 基準
**開立：** task_pr.py 2026-12-15 08:23:23（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
SA-070 修正：PR #152 兩項退回（CI lint 失敗、與 main 衝突）已修正，重推同一張 PR 重新審查。

Task ID: SA-070
分支: SA-070-swe-20261374
Worktree: /home/ubuntu/Workspace/oh-my-moda-wt/SA-070-swe-20261374
派工單: handoff/SA-070-swe-20261374.md

`git log --oneline main..HEAD`:
b4030c65 Merge branch 'main' into SA-070-swe-20261374
c435971b SA-070: 解決與 main 合併衝突並降回 module_lint 基準
7df82704 SA-070: 將 --allowed-tools / --disallowed-tools 檢查移至獨立模組，降回 module_lint 基準
0ecc0bc5 SA-070: 實作 --allowed-tools 與 --disallowed-tools 選項

改了哪些檔與原因：
- oh-my-moda/crates/oh-my-moda-agent/src/loop_.rs：解決與 main 的合併衝突，併入 merge_args::merge_global_args 與 worktree_access::deny_message，保留 tool_allowlist::enforce_tools_allowlist 分派；移除衝突標記殘留的多餘 `}`。
- oh-my-moda/crates/oh-my-moda-cli/src/args.rs：移除 7 行多餘空行，使其回到 ≤ 800 行上限（main 合入後新增 --chrome/--no-chrome 導致 807 行，構成新違規且無法寫入基準）。
- scripts/module-baseline.json：下修 loop_.rs 1374→1372、process_tool_call 141→135（均 ≤ merge-base 基準，符合棘輪只能下修）。
- docs/notes/swe/SA-070.md：新增 2026-12-15 swe-20261379 筆記（結果／根因／教訓）。
- 其餘為 `git merge main` 自動合併的內容（agent.rs、tool/、settings.rs、permission_rules.rs 等），未夾帶行為改動。

只修本任務的問題；未實作「屬其他任務／阻塞於其他 REQ」的條件。

驗收條件：
- `--allowed-tools` 可被 clap 解析，只允許名單中的工具運行。
- `--disallowed-tools` 可被 clap 解析，禁用名單中的工具。
- 違規時回傳 `Error: tool "<name>" is disallowed`，退出碼非 0。
- 本機 `cargo check --workspace --tests` 與 `cargo test --workspace --no-fail-fast` 均通過（0 失敗）；`module_lint.py --base a71c8df7` 輸出 MODULE-LINT OK。
