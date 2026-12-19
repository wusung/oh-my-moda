**Task ID:** FIX-instance-test-race
**PR:** #354 https://github.com/wusung/oh-my-moda/pull/354
**分支：** FIX-instance-test-race
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/FIX-instance-test-race
**Head：** d6023a433a48a1080a155de7f03dc410321cd717
**標題：** 修 instance 測試跨 process 假 herdr 競態（ETXTBSY/NotFound）
**開立：** task_pr.py 2026-12-19 03:24:29（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
Task ID: FIX-instance-test-race
分支: FIX-instance-test-race
Worktree: /home/ubuntu/Workspace/oh-my-moda-wt/FIX-instance-test-race
派工單: /home/ubuntu/Workspace/oh-my-moda/handoff/FIX-instance-test-race-lead.md
Head: d6023a433

改了哪些檔與原因：
- crates/oh-my-moda-cli/tests/instance.rs：install_fake_herdr 改為每次呼叫以 process id + 系統時間（納秒）命名獨立 temp 目錄，移除 std::sync::Once 共用同一 temp_dir()/ommd-d004-fake-herdr/herdr 與 herdr.tmp 的做法。cargo nextest 每個測試跑獨立 process，多 process 會互相 rename/覆寫可執行檔，觸發 ETXTBSY 與 NotFound，擋下所有 cargo test 的 PR CI；此修正徹底消除跨 process 與同 process 併行測試的檔案競態。

驗收條件：
- cargo nextest 中 instance 測試（test_restart_instance_fake_herdr、test_start_instance_fixed_label_fake_herdr、test_start_instance_invalid_label_no_herdr）連續兩次 PASS。
- 本機已連續 5 次 9/9 通過；cargo check --workspace --tests exit 0。

**已合入：** PR #354 a45adac96ddfdb00a04f4a9d9b5adb3c617052f2（pr_merge.py）
