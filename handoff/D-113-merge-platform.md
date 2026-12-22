**Task ID:** D-113
**PR:** #644 https://github.com/wusung/oh-my-moda/pull/644
**分支：** D-113-swe-20262235
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/D-113-swe-20262235
**Head：** 590ea3c36987cd30388f8dfc7d48bc93b411d852
**標題：** D-113: 未信任的專案設定不得把使用者金鑰送到其指定的 endpoint
**開立：** task_pr.py 2026-12-23 02:26:19（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
## 問題
在不信任的 repo 內執行 `ommd`，該 repo 的 `.moda/settings.json` 可把 endpoint 指到任意主機，使用者的 API 金鑰（憑證庫、環境變數、長效憑證，以及 `setup-token` 剛輸入的憑證）會直接送過去。

## 修正（REQ-292 FR-292-01～09）
- 設定合併時逐鍵記錄 endpoint 與金鑰的來源。endpoint 來自專案檔、非本機、資料夾未信任，且金鑰不是來自同一個專案檔時，拒絕執行：結束碼 1、stdout 空、不送出任何請求。
- 取得模型金鑰只剩 `Settings::model_access()` 一個入口；`model_api_key()`、`load_setup_token()` 已移除，底層函式改為 config crate 內部可見。
- 信任方式：互動模式的信任提示、`OMMD_TRUST_WORKSPACE=1`（只限本次執行）、既有的信任清單。子程序不繼承該變數。
- git worktree 以主 checkout 判定信任，並核對反向指標；判定過程只讀檔，不執行 git。

## 行為變更
- 專案檔指定**非本機** endpoint、金鑰來自使用者層的既有用法（含 CI），現在必須先信任資料夾，或設定 `OMMD_TRUST_WORKSPACE=1`。
- `ultrareview`：信任上層目錄不再涵蓋其中的巢狀 repo。

## 測試
- 新增 e2e `d113_endpoint_trust`：修正前 30 項中 24 項失敗（stub 收到假金鑰）；修正後連同後加的 1 項共 31 項全過。
- 完整 `cargo test --workspace`（分兩組並行）：2250 passed、2 failed。失敗的 `d128_classifier_unclear_reply_is_refused_in_interactive_mode`、`second_sigint_ends_process_and_kills_interrupt_hook` 都在已知偶發清單，單獨重跑各 2 次皆通過。
- `cargo check --workspace --tests` 無 error；`MODULE-LINT OK 571`。

## 範圍外
FR-292-10／AC-292-18 屬 D-115。D-116 的 `env/subprocess.rs` 尚未合入，本 PR 沒有另寫一套。

🤖 Generated with [Claude Code](https://claude.com/claude-code)
