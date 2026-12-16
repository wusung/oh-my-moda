**Task ID:** SA-074
**PR:** #205 https://github.com/wusung/oh-my-moda/pull/205
**分支：** SA-074-swe-20261480
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/SA-074-swe-20261480
**Head：** c5fd89d77421505a9b614746e5664d67f3b6cea6
**標題：** SA-074 Run loop
**開立：** task_pr.py 2026-12-16 16:16:15（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
**Task ID:** SA-074
**分支:** SA-074-swe-20261480
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/SA-074-swe-20261480/oh-my-moda
**派工單:** /home/ubuntu/Workspace/oh-my-moda/handoff/SA-074-swe-20261480.md
**HEAD (main..):**
c5fd89d7 SA-074: 實作 --run 旗標進入持續互動模式（REQ-016）

**改了哪些檔與原因：**
- crates/oh-my-moda-cli/src/args.rs：新增 `--run` 旗標（long-only；`-r` 已被 `--resume` 佔用），REQ-016 FR-016-01。
- crates/oh-my-moda-cli/src/commands/default.rs：`--run` 優先於 `--print`，進入持續互動模式（`args.print && !args.run`），FR-016-02。
- crates/oh-my-moda-cli/src/interactive.rs：`--run --print` 僅顯示初始提示不提交代理；輸入 `exit`/`quit`/`/exit`/`/quit` 優雅關閉並回傳 exit code 0，FR-016-03；AC-016-01 / AC-016-02。
- docs/notes/swe/SA-074.md：swe 筆記（結果、根因、教訓）。

**驗收條件：**
- `cargo check --workspace --tests` 通過。
- `cargo test --workspace --no-fail-fast` 全區 0 失敗。
- AC-016-01：`ommd --run --print "test"` 進入互動模式，顯示提示，輸入 `exit` 後回傳並以 exit code 0 結束。
- AC-016-02：未提供 `--run` 時不進入互動模式，直接執行單一指令並退出。

純代碼任務，非純文件，無大量刪除。
