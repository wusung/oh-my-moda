**Task ID:** MAIN-CI-fail-e1156f622b60
**PR:** #891 https://github.com/wusung/oh-my-moda/pull/891
**分支：** MAIN-CI-fail-e1156f622b60-swe-20262507
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/MAIN-CI-fail-e1156f622b60-swe-20262507
**Head：** 455ed829069e9cf6e6f223122fef44203bf84666
**標題：** MAIN-CI-fail-e1156f622b60: 鎖定專案設定檔符號連結目標，避免啟動競態
**開立：** task_pr.py 2026-12-27 10:31:58（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
MAIN-CI-fail-e1156f622b60：CI 失敗修正（d226_sandbox_links::repeated_swaps_never_reach_another_session）

失敗測試：crates/oh-my-moda-cli/tests/d226_sandbox_links.rs:203 repeated_swaps_never_reach_another_session（run 51988601857，約 1/30 間歇失敗，第 2 次以上出現，不得以偶發結案）。

根因：ommd 啟動載入專案設定（ommd.json 等）之前，沙箱連結登記為空；link_registry::stable() 會跟隨當下的符號連結。若背景行程在設定載入視窗內把 ommd.json 換成含 hook 的 evil.json，ommd 會載入惡意設定，echo hi 觸發 PreToolUse Bash hook 寫入 home/out/PWNED。PR #838 已修正命令執行前的連結登記，但未涵蓋啟動載入設定前的殘餘競態。

修正（D-226 殘餘競態）：
- crates/oh-my-moda-agent/src/tool/sandbox.rs：新增 register_startup_settings()，在 ommd 啟動、載入任何設定之前，把目前存在的專案設定檔符號連結目標登記進沙箱登記，鎖定各自的目標；稍後 link_registry::stable 讀取設定檔時以登記的目標為準，不會跟隨被另一行程同時換掉的符號連結。已有登記的路徑保留最早的目標（冪等，不覆蓋）。以 atexit 在行程結束（含 std::process::exit）時釋放登記，不依賴 Drop。
- crates/oh-my-moda-agent/src/tool/sandbox/registry.rs：新增 forget_run(id)，僅移除行程記錄，不還原連結。
- crates/oh-my-moda-cli/src/args/launch_paths.rs：apply() 回傳 startup_id，並在 recover_links() 之後呼叫 register_startup_settings()。

驗收：
- cargo check --workspace --tests 通過。
- cargo test -p oh-my-moda-cli --test d226_sandbox_links --no-fail-fast：22/22 通過；repeated_swaps_never_reach_another_session 重複 15 次皆通過。
- 工作空間全測試通過；module_lint 通過。

只修本任務的問題；不改 deny／allow 既有比對方式。

Co-Authored-By: Claude Code <noreply@anthropic.com>

**已合入：** PR #891 5e0979612164aa4fbffd2700ad94f8e9492ca11b（pr_merge.py）
