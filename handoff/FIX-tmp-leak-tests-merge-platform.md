**Task ID:** FIX-tmp-leak-tests
**PR:** #364 https://github.com/wusung/oh-my-moda/pull/364
**分支：** FIX-tmp-leak-tests-swe-20261784
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/FIX-tmp-leak-tests-swe-20261784
**Head：** e723b5c4bb300ea8d01c9f4e625cf1fba90073d9
**標題：** FIX-tmp-leak-tests: 測試暫存目錄自動清理，避免 /tmp(tmpfs) 爆記憶體
**開立：** task_pr.py 2026-12-19 08:39:37（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
Task ID: FIX-tmp-leak-tests
分支：FIX-tmp-leak-tests-swe-20261784
Worktree: /home/ubuntu/Workspace/oh-my-moda-wt/FIX-tmp-leak-tests-swe-20261784/oh-my-moda
派工單：/home/ubuntu/Workspace/oh-my-moda/handoff/FIX-tmp-leak-tests-swe-20261784.md
需求：修復 o m m d 測試暫存目錄不清理導致 /tmp（tmpfs）爆記憶體；Acceptance Criteria：跑完一次 `cargo nextest run --workspace` 後，`ls /tmp | rg -c '^ommd-'` 不增加。

背景：2026-12-19 05:05–06:51 主機記憶體耗盡（swap 99.98%，kernel OOM 20 次，litellm-moda 也被殺），推進器停擺 88 分鐘，PR #359 晚 90 分鐘才合併。/tmp 是 tmpfs，資料佔記憶體；目前用 11G／16G，有 355k 個項目，幾乎都是 ommd 測試留下沒清的暫存目錄（ommd-sa* 172k、ommd-boot* 65k、ommd-d* 52k、ommd-test-home-* 11.7k、ommd-block-test-* 8.7k、ommd-fake-herdr-* 7.3k、ommd-edit-tool-test-* 5.5k 等），最近 6 小時新增 15,180 個（約每小時 2,500 個）。

本次修正（head e723b5c4b）：將所有測試中的 temp_dir().join(固定前綴) 改為 tempfile::TempDir（自動 Drop 清理）或 tear-down fs::remove_dir_all；instance.rs 假 herdr 以 pid 命名獨立 temp dir，測試結束 tear-down 清掉；新增 docs/notes/swe/FIX-tmp-leak-tests.md 筆記。

改動檔：29 個測試檔（crates/oh-my-moda-agent/src/*/tests.rs、crates/oh-my-moda-cli/tests/*.rs、crates/oh-my-moda-config/src/block/tests.rs）均改用 tempfile::TempDir 或 tear-down 清理；crates/oh-my-moda-cli/tests/instance.rs 的 install_fake_herdr 以 pid 命名獨立目錄；新增 docs/notes/swe/FIX-tmp-leak-tests.md。

驗證：cargo check --workspace --tests 通過；Acceptance Criteria 待 CI 最終判定。

/tmp/clippy-repro：由 swe 確認是否還需要（不刪除，刪除由 coordinator 請使用者核准後執行）。
