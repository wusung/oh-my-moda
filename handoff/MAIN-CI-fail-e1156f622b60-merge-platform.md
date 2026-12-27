**Task ID:** MAIN-CI-fail-e1156f622b60
**PR:** #891 https://github.com/wusung/oh-my-moda/pull/891
**分支：** MAIN-CI-fail-e1156f622b60-swe-20262507
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/MAIN-CI-fail-e1156f622b60-swe-20262507
**Head：** 455ed829069e9cf6e6f223122fef44203bf84666
**標題：** MAIN-CI-fail-e1156f622b60: 鎖定專案設定檔符號連結目標，避免啟動競態
**開立：** task_pr.py 2026-12-27 10:17:23（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
Task ID: MAIN-CI-fail-e1156f622b60
Branch: MAIN-CI-fail-e1156f622b60-swe-20262507
Worktree: /home/ubuntu/Workspace/oh-my-moda-wt/MAIN-CI-fail-e1156f622b60-swe-20262507
Handoff: /home/ubuntu/Workspace/oh-my-moda/handoff/MAIN-CI-fail-e1156f622b60-swe-20262507.md

git log --oneline main..HEAD:
455ed8290 MAIN-CI-fail-e1156f622b60: 鎖定專案設定檔符號連結目標，避免啟動競態

改了哪些檔與原因：
- crates/oh-my-moda-agent/src/tool/sandbox.rs：新增 register_startup_settings() 與 release_startup_settings()，於 ommd 啟動載入專案設定（ommd.json、ommd.yaml、ommd.yml、.claude/settings.*）之前，把存在的符號連結目標鎖定進沙箱登記，避免 `link_registry::stable()` 跟隨被背景行程同時交換的連結。登記以 atexit 釋放（不依賴 Drop，std::process::exit 亦會觸發）。
- crates/oh-my-moda-agent/src/tool/sandbox/registry.rs：新增 Registry::forget_run()，僅移除指定行程的登記記錄，不還原連結；啟動時登記的設定檔連結在行程結束時已正確，無需還原。
- crates/oh-my-moda-cli/src/args/launch_paths.rs：apply() 現在回傳啟動登記 id；在 recover_links() 之後、載入設定之前呼叫 register_startup_settings()（D-226 殘餘競態）。
- docs/notes/swe/MAIN-CI-fail-e1156f622b60.md：記錄結果、根因與教訓。

驗收條件：
- cargo test -p oh-my-moda-cli --test d226_sandbox_links --no-fail-fast：22/22 通過（含 repeated_swaps_never_reach_another_session）
- repeated_swaps_never_reach_another_session 重複 15 次皆通過（未修改前約 1/30 失敗）
- cargo check --workspace --tests：無錯誤
- workspace 全測試通過
