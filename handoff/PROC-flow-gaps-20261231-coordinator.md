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
