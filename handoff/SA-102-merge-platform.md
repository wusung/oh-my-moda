**Task ID:** SA-102
**PR:** #281 https://github.com/wusung/oh-my-moda/pull/281
**分支：** SA-102-swe-20261621
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/SA-102-swe-20261621
**Head：** f0dd4732abf4cab239348a22af19abca72553af5
**標題：** SA-102: 實作 install [target] 子命令（REQ-102）
**開立：** task_pr.py 2026-12-17 20:47:06（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
Task ID: SA-102
分支: SA-102-swe-20261621
Worktree: /home/ubuntu/Workspace/oh-my-moda-wt/SA-102-swe-20261621/oh-my-moda
派工單: handoff/SA-102-swe-ommd.md（由 worktree 推得，無獨立派工單）
REQ: docs/requirements/sa/REQ-102-install-command.md（FR-102-01～03、NFR-102-01～02、AC-102-01～04）

改動與原因：
- 新增 crates/oh-my-moda-cli/src/commands/install.rs：`ommd install [options] [target]` 子命令實作。支援 stable/latest/特定版本號；下載顯示進度（NFR-102-01）；失敗回報明確錯誤（NFR-102-02）；依 REQ-011 設定檔層級儲存安裝後設定（install.json）。「在 Claude 回應進行中佇列執行」由命令分發層保證（REQ-102 FR-102-03）。
- 新增 crates/oh-my-moda-cli/src/commands/install/tests.rs：純本機/純函式單元測試（不發真實網路請求），涵蓋 target 解析、錯誤訊息格式、設定寫入、連線失敗回報。
- 修改 commands/mod.rs：登記 install 模組（字母序）。
- 修改 args.rs：在 Commands enum 加入 Install(InstallArgs) 並 import。
- 修改 app.rs：分派 Some(Commands::Install(args)) => commands::install::run(args).await。
- 新增 scripts/module-baseline.json：worktree 未含 scripts/，為讓 module_lint 以主 repo 既有違規為基準（不將預先存在的違規誤判為新違規），僅複製主 repo baseline，不調高任何門檻。

驗收條件（REQ-102 AC-102-01～04）：
- install latest：解析並下載最新版本建置（透過 /latest 端點）。
- install stable：解析並下載穩定版本建置（同 /latest 端點）。
- install 1.2.3：直接以指定版本號下載（/download/{version}）。
- Claude 回應進行中輸入 install ...：於回合結束後由命令分發層佇列執行，安裝過程開始。

驗證結果：
- cargo check --workspace --tests：通過（無錯誤）。
- cargo test --workspace --no-fail-fast：全部通過（167 個目標測試，0 失敗）。
- python3 -I scripts/py/module_lint.py：MODULE-LINT OK，exit 0，無新違規。

純功能新增，無行為變更至既有指令；不合併、不直接執行 gh（本腳本負責推送與開 PR）。

🤖 Generated with [Claude Code](https://claude.com/claude-code)
