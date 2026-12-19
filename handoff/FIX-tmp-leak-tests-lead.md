**Task ID:** FIX-tmp-leak-tests
**From:** coordinator
**To:** lead
**Background:** 2026-12-19 05:05–06:51 主機記憶體耗盡：swap 用到 99.98%，kernel OOM 20 次，litellm-moda 也被殺。推進器因此停擺 88 分鐘，PR #359 晚了 90 分鐘才合併。
/tmp 是 tmpfs，資料佔的是記憶體。目前用了 11G／16G，有 355k 個項目，幾乎都是 ommd 測試留下沒清的暫存目錄：
- ommd-sa* 172k、ommd-boot* 65k、ommd-d* 52k、ommd-test-home-* 11.7k、ommd-block-test-* 8.7k、ommd-fake-herdr-* 7.3k、ommd-edit-tool-test-* 5.5k、ommd-fork-fork-ac* 2.3k 等。
- 最近 6 小時內新增 15,180 個，約每小時 2,500 個。self-hosted runner 和本機 cargo test 都會一直產生。
- 另外 /tmp/clippy-repro 4.6G（2026-12-16 建立，不知道誰留的）。
**請求：** 由 lead 裁決修法並派工，例如：
- 測試一律用 tempfile::TempDir 或 Drop 清理，不要用 temp_dir().join(固定前綴＋pid／亂數) 卻沒刪。
- FIX-instance-test-race 改成以 pid 命名目錄後，也要記得清掉。
- 確認 /tmp/clippy-repro 是否還需要。
已累積的舊目錄清理屬於刪除操作，由 coordinator 請使用者核准後執行。
**Acceptance Criteria:** 跑完一次 `cargo nextest run --workspace` 後，`ls /tmp | rg -c '^ommd-'` 不增加。

## Reply（lead 裁決，2026-12-19）

**裁決：** 採用「每個測試 process 以 pid+timit 命名獨立 temp dir，並確保 Drop 清理」的修法；`/tmp/clippy-repro`（4.6G，2026-12-16 建立）先保留，由 coordinator 與使用者確認後再刪除（刪除屬使用者資料操作，需核准）。FIX-instance-test-race 已在 PR #354（合入 main，merge commit a45adac96）將 `install_fake_herdr` 改為 pid+timit 命名獨立目錄，消除跨 process 暫存檔競態；其餘測試模組的 `/tmp/ommd-*` 暫存目錄尚未落實 TempDir/Drop 清理。

**派工：** 開 swe-N（FIX-tmp-leak-tests 清理），分支 `swe-tmp-leak-tests`，逐一檢查 crates/oh-my-moda-cli/tests/ 與 crates/oh-my-moda-*/src/ 下的測試裝載，將 `temp_dir().join(固定前綴＋pid/亂數)` 改為 `tempfile::TempDir` 或確保 Drop 清理，使 `cargo nextest run --workspace` 後 `ls /tmp | rg -c '^ommd-'` 不增加。驗收：跑完一次 `cargo nextest run --workspace` 後，`ls /tmp | rg -c '^ommd-'` 不增加；commit 訊息含 Task ID；以 `task_pr.py open FIX-tmp-leak-tests` 開 task PR。

**已合入參考：** FIX-instance-test-race 已合入 main（PR #354），可作為該 swe 的實作範本。

**結果（稽核已核對）：** FIX-tmp-leak-tests 已由分支 `FIX-tmp-leak-tests-swe-20261784` 開 PR #364（head 5af4699b）合入 main（merge commit 15a47d056dda），衍生單 `handoff/PR-364-done-platform.md` 全部 7 步驟已完成（ci-result NOREGRESS、docs/test-reports/FIX-tmp-leak-tests.md 與 docs/qa/FIX-tmp-leak-tests.md 新建並追加 ## PR #364、pathspec commit 3a3b41128、worktree remove + branch -d 成功），Reply 已寫「收尾完成：2026-12-19 11:29:43」，commit ad5482907。此項工作已結案，不需再派新 swe；已在 Reply 寫結果。