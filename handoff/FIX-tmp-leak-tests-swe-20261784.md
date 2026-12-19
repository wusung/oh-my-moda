# Task ID: FIX-tmp-leak-tests（新分支 FIX-tmp-leak-tests-swe-20261784，從最新 main 重開分支）
**From:** lead（wD:pT）
**To:** swe（新分支 FIX-tmp-leak-tests-swe-20261784）
**Background:** 2026-12-19 05:05–06:51 主機記憶體耗盡：swap 用到 99.98%，kernel OOM 20 次，litellm-moda 也被殺，推進器停擺 88 分鐘，PR #359 晚 90 分鐘才合併。/tmp 是 tmpfs，資料佔記憶體；目前用 11G／16G，有 355k 個項目，幾乎都是 ommd 測試留下沒清的暫存目錄（ommd-sa* 172k、ommd-boot* 65k、ommd-d* 52k、ommd-test-home-* 11.7k、ommd-block-test-* 8.7k、ommd-fake-herdr-* 7.3k、ommd-edit-tool-test-* 5.5k 等），最近 6 小時新增 15,180 個（約每小時 2,500 個）。另外 /tmp/clippy-repro 4.6G（2026-12-16 建立，來源不明）。詳見 handoff/FIX-tmp-leak-tests-lead.md。已累積的舊目錄清理屬於刪除操作，由 coordinator 請使用者核准後執行，swe 不刪。
**分支／worktree：** FIX-tmp-leak-tests-swe-20261784 ／ /home/ubuntu/Workspace/oh-my-moda-wt/FIX-tmp-leak-tests-swe-20261784（HEAD d33d6aa7a 最新 main）
**需求：** 修復 o m m d 測試暫存目錄不清理導致 /tmp（tmpfs）爆記憶體；Acceptance Criteria：跑完一次 `cargo nextest run --workspace` 後，`ls /tmp | rg -c '^ommd-'` 不增加。
**範圍規則：** 只修本任務的問題；/tmp/clippy-repro 與已累積舊目錄不刪（由 coordinator 請使用者核准後執行）；不改非測試程式碼。
**Steps:**
1. Read /home/ubuntu/Workspace/oh-my-moda/AGENTS.md，回覆 hash 與行數（Received 回覆附 `git -C /home/ubuntu/Workspace/oh-my-moda log -1 --format=%h` 與 `wc -l AGENTS.md`）。
2. Read /home/ubuntu/Workspace/oh-my-moda-wt/FIX-tmp-leak-tests-swe-20261784/oh-my-moda/docs/notes/swe/FIX-tmp-leak-tests.md（有就讀；本檔不存在則視為首次派工，無筆記）。
3. 掃描 repo 內所有測試程式碼（crates/*/tests/ 與各 crate 內的 #[cfg(test)] 單元測試），找出使用 `std::env::temp_dir().join(<固定前綴>)` 建立暫存目錄卻沒有 Drop/清理的地方；改用 `tempfile::TempDir`（自動 Drop 清理）或在測試 tear-down 裡以 `std::fs::remove_dir_all` 刪除目錄。一個功能一個檔＋對應清單一行一筆，依字母序插入，禁止檔尾附加；main.rs／lib.rs ≤200 行、其他 .rs ≤800 行、單一函式 ≤100 行、inline tests ≤30 行，以 scripts/py/module_lint.py 驗證。
4. 對 FIX-instance-test-race（main `a45adac96ddf`）以 pid 命名的獨立 temp dir（`env::temp_dir().join(format!("{FAKE_HERDR_DIR}-{}", std::process::id()))`），每個測試結束 tear-down 要 `fs::remove_dir_all` 清掉該目錄，不留在 /tmp。
5. 確認 `/tmp/clippy-repro` 是否還需要（由 swe 在 PR 說明註明確認結果；不刪除，刪除由 coordinator 請使用者核准後執行）。
6. 在 /home/ubuntu/Workspace/oh-my-moda-wt/FIX-tmp-leak-tests-swe-20261784/oh-my-moda 跑 `cargo check --workspace --tests` 與 `cargo test --workspace --no-fail-fast`，貼最後的 test result 行；有失敗先修到通過。
7. `git -C /home/ubuntu/Workspace/oh-my-moda-wt/FIX-tmp-leak-tests-swe-20261784 commit -m "FIX-tmp-leak-tests: <修正說明>"`（訊息必含 Task ID）。
8. 重推：`python3 -I /home/ubuntu/Workspace/oh-my-moda/scripts/py/task_pr.py open FIX-tmp-leak-tests --title "FIX-tmp-leak-tests: 測試暫存目錄自動清理，避免 /tmp(tmpfs) 爆記憶體" --body-file -`（stdin 餵 PR 說明；Task ID、分支 FIX-tmp-leak-tests-swe-20261784、worktree、本次修正與原因、`git -C ... log --oneline main..HEAD`、驗收條件）。看最後一行 TASKPR OPEN。
9. TASKPR OPEN 後本輪結束：不合併、不移除 worktree、不直接執行 gh、不 prompt platform；推進器之後會關本 tab。
**Notes:** 不要載入其他 skill（例外：專案 skill oh-my-moda-workflow）；不送 coordinator。所有檔案改動用 Claude Code Edit／Write（新檔 Write、改既有檔先 Read 再 Edit，old_string 從 Read 輸出逐字複製）。
