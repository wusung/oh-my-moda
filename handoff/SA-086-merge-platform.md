**Task ID:** SA-086
**PR:** #342 https://github.com/wusung/oh-my-moda/pull/342
**分支：** SA-086-swe-20261744
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/SA-086-swe-20261744
**Head：** 4e2e47c84a4663a33b715414173ea2498e30419d
**標題：** Redo mcp 子命令驗收：clap 路由已就緒，補回迴歸測試
**開立：** task_pr.py 2026-12-18 23:11:06（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
Task ID: SA-086
Branch: SA-086-swe-20261744
Worktree: /home/ubuntu/Workspace/oh-my-moda-wt/SA-086-swe-20261744
Handoff: /home/ubuntu/Workspace/oh-my-moda/handoff/SA-086-swe-20261744.md
Commits (main..HEAD): 4e2e47c84 SA-086: Redo 驗收缺陷已於 main 修正，補回 mcp 子命令 clap 路由與 run 層迴歸測試，並以 TEST_CWD_MUTEX 序列化測試 cwd 變更

## 本次 Redo 做了什麼

驗收 AC-066-01~06 於 stale deploy 二進位 @78bf1e5c 失敗，PM 判定為實作缺陷（2026-12-18 13:07）。經覆查，本 tree（crates/ 與 main 5cd12226 相同）的 `mcp` 子命令群已完整 wiring（args.rs Commands::Mcp、commands/dispatch.rs 分發、commands/mcp/ 各子命令 run），缺陷並非需求問題；早期失敗歸因於部署二進位落後於 main（部署管線版本同步問題，非 REQ-066 需求缺陷），故本 Redo 不做程式行為修正，僅補回迴歸測試並修正測試隔離缺陷，以利 CI 以當前程式碼重驗 acceptance。

## 逐條對應退回原因的修正

- AC-066-01：執行 `mcp add test-stdio -- node -v` 後，`mcp list` 輸出包含 `test-stdio`。clap 將 `mcp list` 解析為 `Commands::Mcp(List)`；新增 args/tests.rs::mcp_list_is_top_level_subcommand_not_prompt 與 commands/mcp/tests.rs::add_then_list_shows_server（add 寫入 .mcp.json 後 list_all 可查到 test-stdio，且 list 不崩潰）。
- AC-066-02：`add --transport http` 後 `remove`，再 `get` 回傳非零並含「找不到」。新增 commands/mcp/tests.rs::remove_then_get_not_found。
- AC-066-03：`.mcp.json` 中未核准伺服器列出顯示 ⏸ Pending approval 且不建立連線（fail-closed，list 僅對已核准者健檢）。新增 commands/mcp/tests.rs::unapproved_server_shows_pending_approval。
- AC-066-04：`add-json ws '{"type":"websocket",...}'` 與 stdin `-` 註冊成功。現有 add_json_missing_type_defaults_to_stdio 已驗證缺 type 預設 stdio；新增 args/tests.rs::mcp_add_json_is_routed 驗證 clap 路由。
- AC-066-05：`login --no-browser <name>` 印出授權 URL 而不開啟瀏覽器。新增 args/tests.rs::mcp_login_no_browser_is_routed 驗證 clap 路由。
- AC-066-06：`reset-project-choices` 清除本專案所有 .mcp.json 伺服器的核准/拒絕狀態。新增 commands/mcp/tests.rs::reset_project_choices_clears_approval。

## 測試隔離修正

commands/mcp/mod.rs 與 commands/mcp/add_json/tests.rs 新增 `TEST_CWD_MUTEX`，序列化行程全域 `env::current_dir()` 的變更；`mcp` 子命令與 `add_json` 測試同處 bin 目標並行執行時，此 mutex 消除 cwd 賽跑（先前並行跑會出現 add_json 測試斷片與 mcp 測試讀到空設定）。

## 驗收條件（REQ-066 AC-066-01~06）

六條如 docs/acceptance/SA-086.md；早期六條全 ❌ 係對 @78bf1e5c 實測，本 tree 與 main 程式碼相同，以 CI release-bin 實際執行檔重驗 acceptance 為最終判定（不退回本機編譯，cargo-gate 規定）。

## 驗證結果（本 tree）

- cargo check --workspace --tests：通過
- cargo test --workspace --no-fail-fast：通過（cli bin 179 測試，0 失敗；全工作區所有目標 0 失敗）
- scripts/py/module_lint.py --base main：MODULE-LINT OK 272，基準檔不增長

Co-Authored-By: Claude Code <noreply@anthropic.com>

**已合入：** PR #342 406197dc61808e26864df4a081b4db404d999ff2（pr_merge.py）
