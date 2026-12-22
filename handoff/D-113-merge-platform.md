**Task ID:** D-113
**PR:** #644 https://github.com/wusung/oh-my-moda/pull/644
**分支：** D-113-swe-20262235
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/D-113-swe-20262235
**Head：** 579a1bb51564f11062de6d761d43080ecb834cbf
**標題：** D-113: 未信任的專案設定不得把使用者金鑰送到其指定的 endpoint
**開立：** task_pr.py 2026-12-23 06:23:41（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
## 問題
在不信任的 repo 內執行 `ommd`，該 repo 的專案設定檔（`.claude/settings.json`、`ommd.json` 等）可把 endpoint 指到任意主機，使用者的 API 金鑰（憑證庫、環境變數、長效憑證，以及 `setup-token` 剛輸入的憑證）會直接送過去。

## 修正（REQ-292 FR-292-01～09）
- 設定合併時逐鍵記錄 endpoint 與金鑰的來源。endpoint 來自專案檔、非本機、資料夾未信任，且金鑰不是來自同一個專案檔時，拒絕執行：結束碼 1、stdout 空、不送出任何請求。
- 取得模型金鑰只剩 `Settings::model_access()` 一個入口；`model_api_key()`、`load_setup_token()` 已移除，底層函式改為 config crate 內部可見。
- 信任方式：互動模式的信任提示、`OMMD_TRUST_WORKSPACE=1`（只限本次執行）、既有的信任清單。子程序不繼承該變數。
- git worktree 以主 checkout 判定信任，並核對反向指標；判定過程只讀檔，不執行 git。

## 本次更新：解與 main 的衝突（579a1bb51）
- 原因：D-105（PR #655）合入後，在 `Classifier::new` 建構模型用戶端的同一段加上 `.without_thinking()`。衝突只在 `oh-my-moda-agent/src/classifier.rs`。
- 解法：用戶端仍經 `model_access::anthropic` 建立（endpoint 信任檢查），再接 `.without_thinking()`（分類器請求不帶 `thinking`）。兩邊的行為都保留。
- 移除不再使用的兩個 `use`，以及一行因此不再正確的註解。
- 搜尋合併後的正式程式碼，沒有其他地方繞過 `model_access` 取得已儲存的金鑰。
- 筆記 `docs/notes/swe/D-113.md` 加一節。
- 前一次更新（8b20d0f2f）解的是 SA-180（PR #609）對 `Classifier::new` 簽名的改動。

## 行為變更
- 專案檔指定**非本機** endpoint、金鑰來自使用者層的既有用法（含 CI），現在必須先信任資料夾，或設定 `OMMD_TRUST_WORKSPACE=1`。
- `ultrareview`：信任上層目錄不再涵蓋其中的巢狀 repo。

## 測試（合併後的程式碼）
- `cargo check --workspace --tests`：rc=0。
- `cargo test --no-fail-fast`（全 workspace，分兩組）：cli 1082 passed、其餘 crate 1355 passed，共 0 failed、4 ignored。
- 其中 e2e `d113_endpoint_trust` 31 項、`d105_classifier_retry` 9 項全過。修正前的程式碼跑 `d113_endpoint_trust` 其中 30 項有 24 項失敗（stub 收到假金鑰）。
- `MODULE-LINT OK 608`。

## 驗收條件
AC-292-01～17、AC-292-19、AC-292-20。

## 範圍外
FR-292-10／AC-292-18 屬 D-115。D-116 的 `env/subprocess.rs` 不在本 PR，本 PR 沒有另寫一套。

## Commits
Task ID D-113；分支 `D-113-swe-20262235`；worktree `/home/ubuntu/Workspace/oh-my-moda-wt/D-113-swe-20262235`
- 579a1bb51 D-113: 併入 main，解 D-105 的分類器用戶端衝突
- 8b20d0f2f D-113: 併入 main，解 SA-180 的 Classifier::new 衝突
- 590ea3c36 D-113: 未信任的專案設定不得把使用者金鑰送到其指定的 endpoint
