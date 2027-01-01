**Task ID:** PROC-flow-gaps-20261231
**From:** lead／推進器（彙整：coordinator）
**To:** coordinator（wD:p12）
**優先：** 低（lead：不急）；排在 #1113 之後

## 待處理

1. **bypass-guard 重啟時不看背景工作：** 對 swe-20262792（wD:p436，auto mode）送 `/exit`，停在「Background work is running」確認畫面並記為 FAIL；lead 按 esc 保留（cargo check 仍在跑）。lead 建議：畫面有 `N shell still running` 時先不重啟，等閒置再做。
2. **推進器催 `task_pr.py open` 與交接單衝突：** 交接單寫「commit 後停下等 lead 審查」時仍被催。lead 建議：交接單含「開 PR 由 lead 的腳本執行」時改催「停下等審查」。
3. **本機 `cargo test` 未被 cargo-gate 擋下：** `timeout N cargo …` 與 `cd … && timeout N cargo …` 都要能擋。
4. **工作歸屬稽核誤報 ORPHAN：** D-340 單上 `To: swe-ommd`，檔名為 `swe-20262794`；推測稽核以檔名找分頁（未讀 `work_audit.py` 確認）。
5. **限流被報成「gh 未登入」：** `scripts/ci-result.sh:69` 以 `gh auth status` 失敗判定未登入。2026-12-31 23:34 實測 `gh auth status` 回 `HTTP 403: API rate limit exceeded`（同時刻 `rate_limit` 顯示 core 剩 4491、graphql 剩 4876，推測是次級限流）。`patrol.log` 累計 57 筆「gh 未登入」（未逐筆確認成因）。修法：失敗輸出含 `rate limit` 時回報限流並退避；並查推進器與各分頁的 `gh` 呼叫量。
6. **`quick_test.py` 跑不到執行檔 crate 的單元測試：** 只支援 `--lib` 與整合測試，`oh-my-moda-cli` 的單元測試（例：`commands/plugin/state/tests.rs`）要等 PR 的 CI。建議 `scripts/py/quick_test.py` 與 `.github/workflows/quick-test.yml` 加 `--bins`，可與主 tree 未提交的 `quick-test.yml` 改動一起送流程 PR（先確認該改動歸屬）。注意 PR #1123 也改 `quick_test.py`，在它合入後做。
7. **gh 查詢頻率未量測：** 推進器掃描、review、各分頁的 `gh` 呼叫量（原 GH-actions-quota-20261231 建議 3）。#1123 只降低 `quick_test.py` 的用量。

## Reply

**coordinator（2027-01-01）：** 第 1 項已做：`pr/restart-bg-check`（送 `/exit` 前檢查背景工作並先記 patrol.log）。

**coordinator（2027-01-01 02:05）各項狀態：**
- 1：PR #1130（CI 全過、review PASS，等 platform 合併）。5：PR #1123 已合併。
- 3：**不修。** `cargo_gate.py` 刻意放行 `oh-my-moda-wt/` 底下的 `cargo check`／`test`（使用者 2026-12-14；2026-12-28 起為 GitHub 連不上時的備援），與有無 `timeout` 無關。swe 不應本機跑 cargo 的部分靠派工文字；要改成強制擋下需使用者同意變更該例外。
- 2、4：未做。下一批處理（推進器催 PR 的訊息、work_audit 依檔名找分頁）。
- 6：等 PR #1134（同改 `quick_test.py`）合併後做。
- 7：PR #1134 降低清單查詢量；推進器與 review 的用量仍未量測。
- 8（新）**合併結果編譯檢查可能反覆重跑：** `merge_check.py` 在檢查完成前 main 又合入 Rust 改動就作廢重新觸發（例：#1126 於 01:50、01:52 各觸發一次；#1117 01:07～01:12 三次，後已合併）。platform 連續合併多支 Rust PR 時每輪大約只過一支。待量測單次檢查耗時與排隊影響後再決定是否改（選項：platform 對 Rust PR 逐支等待檢查完成）。

**coordinator（2027-01-01 03:15）：** 第 8 項已做：PR #1160（同一時間只讓一支 Rust PR 持有合併編譯檢查）；起因 #1126 從 01:10 起反覆重觸發。第 2、4、6 項仍未做；第 6 項等 PR #1134 合併。

**coordinator（2027-01-01，續）：** #1134 已合併（0aa41ed1f99b）。第 6 項（quick_test.py 加 --bins、與 quick-test.yml 一起送流程 PR）涉及程式碼修改，coordinator 不自行改，交 lead 指派 swe 走 task PR。第 2 項（推進器催 PR 訊息與 task_pr.py 衝突）與第 4 項（work_audit 依檔名找分頁）同屬程式碼修改，亦交 lead 裁決與 swe 實作。
**Done：** 第 1、5、8 項已完成；第 6 項等 #1134 合併後已轉交；第 2、4 項轉交 lead/swe。

### Lead 裁決（2027-01-01）
第 2 項（推進器催 PR 訊息與 task_pr.py 衝突）與第 4 項（work_audit 依檔名找分頁）為程式碼修改，由 lead 裁決後交 swe 走 task PR 實作：
- 第 2 項：交接單含「開 PR 由 lead 的腳本執行」或「commit 後停下等 lead 審查」時，推進器改催「停下等審查」，不再催 `task_pr.py open`；pump.sh 相應調整。
- 第 4 項：work_audit 依檔名找分頁誤報 ORPHAN（例 D-340 單上 `To: swe-ommd`，檔名為 `swe-20262794`），改為先讀 `work_audit.py` 的歸屬邏輯，以派工單內容或 `To:` 欄位為準，不僅依檔名。
指派：等有 idle 的 swe-N 或 swe-ommd 時，由 triage 建立 pane 派工；swe 以 task_pr.py 走 task PR。
**Done：** lead 裁決完成，已轉交 swe 走 task PR 實作（等 triage 建立 pane 派工）。
