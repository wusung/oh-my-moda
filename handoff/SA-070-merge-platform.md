**Task ID:** SA-070
**PR:** #152 https://github.com/wusung/oh-my-moda/pull/152
**分支：** SA-070-swe-20261374
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/SA-070-swe-20261374
**Head：** 0ecc0bc590dced954842ac8d37924f2e73922c12
**標題：** SA-070 實作 allowed-tools 與 disallowed-tools 選項
**開立：** task_pr.py 2026-12-15 07:26:29（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
SA-070 實作 --allowed-tools 與 --disallowed-tools 選項

**Task ID:** SA-070-swe-20261374
**分支:** SA-070-swe-20261374
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/SA-070-swe-20261374/oh-my-moda
**派工單:** /home/ubuntu/Workspace/oh-my-moda/handoff/SA-070-swe-20261374.md

`git log --oneline main..HEAD`:
0ecc0bc5 SA-070: 實作 --allowed-tools 與 --disallowed-tools 選項

改了哪些檔與原因：
- crates/oh-my-moda-cli/src/args.rs：新增 `--allowed-tools` / `--disallowed-tools` clap 參數（複用 parse_tools，以空白/逗號分隔多個工具名）。
- crates/oh-my-moda-cli/src/setup.rs：`load_settings` 新增 `allowed_tools` / `disallowed_tools` 參數，CLI 值覆寫設定檔（CLI > 設定檔 > 預設）。
- crates/oh-my-moda-agent/src/loop_.rs：`process_tool_call` 在權限閘門之後、PreToolUse Hook 之前加入允許/禁用清單檢查；違規回傳 `Error: tool "<name>" is disallowed`，並以 `Err` 中止迴路（非零退出）。
- 其餘 18 個 `load_settings` 呼叫處：傳入 `args.allowed_tools` / `args.disallowed_tools`。

驗收條件：
- `--allowed-tools` 可被 clap 解析，只允許名單中的工具運行。
- `--disallowed-tools` 可被 clap 解析，禁用名單中的工具。
- 違規時回傳 `Error: tool "<name>" is disallowed`，退出碼非 0。

本機驗證：`cargo check --workspace --tests` 與 `cargo test --workspace --no-fail-fast` 均通過（0 失敗）。
