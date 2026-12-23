**Task ID:** D-113
**PR:** #644 https://github.com/wusung/oh-my-moda/pull/644
**分支：** D-113-swe-20262235
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/D-113-swe-20262235
**Head：** 8ff4e18c7a111b92a852567623a3dc6009bc0139
**標題：** D-113: 未信任的專案設定不得把使用者金鑰送到其指定的 endpoint
**開立：** task_pr.py 2026-12-23 08:50:01（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
## 問題
在不信任的 repo 內執行 `ommd`，該 repo 的專案設定檔（`.claude/settings.json`、`ommd.json` 等）可把 endpoint 指到任意主機，使用者的 API 金鑰（憑證庫、環境變數、長效憑證，以及 `setup-token` 剛輸入的憑證）會直接送過去。

## 修正（REQ-292 FR-292-01～09）
- 設定合併時逐鍵記錄 endpoint 與金鑰的來源。endpoint 來自專案檔、非本機、資料夾未信任，且金鑰不是來自同一個專案檔時，拒絕執行：結束碼 1、stdout 空、不送出任何請求。
- 取得模型金鑰只剩 `Settings::model_access()` 一個入口；`model_api_key()`、`load_setup_token()` 已移除，底層函式改為 config crate 內部可見。
- 信任方式：互動模式的信任提示、`--trust-workspace` 或 `OMMD_TRUST_WORKSPACE=1`（只限本次執行）、既有的信任清單。子程序不繼承該變數。
- git worktree 以主 checkout 判定信任，並核對反向指標；判定過程只讀檔，不執行 git。

## 本次更新（head 8ff4e18c7）
- 併 main，解 ultrareview.rs 的 use 衝突：`trust`（本 PR）與 `prompt_text`（D-180，#675）都保留，沒有其他改動。
- 這個 head 沒有在本機編譯或測試（lead 指定由 CI 判定）；`MODULE-LINT OK 662`。

## 前一次更新（head b7bb27f7f）
- 併 main，解 setup.rs 的 mod 宣告衝突：`endpoint_trust`（本 PR）與 `gate_notice`（SA-173，#660）都保留，沒有其他改動。
- 已讀碼核對：端點信任檢查仍在載入設定、印警告與任何請求之前；`gate_notice` 只產生警告文字。
- 這個 head 沒有在本機編譯或測試（lead 指定由 CI 判定）；`MODULE-LINT OK 660`。

## 前一次更新：解與 main 的衝突
- `settings.rs`：與 D-174（#668）的 `mod` 宣告相鄰，兩邊都保留。
- `scripts/module-baseline.json`：與 D-103（#612）、D-174 衝突，依合併後實測值以 `module_lint.py --write-baseline` 重寫，沒有任何一項調高。
- `context_window`（D-103 第 2 張 #665 新增，會帶金鑰查模型清單）：git 沒標成衝突，但編不過。改為取不到金鑰就不查，因此 endpoint 未受信任時這條路徑也不送請求，錯誤由主請求回報。
- D-174 讓 safe mode 開始讀專案設定檔。它與一般模式共用同一段合併流程，本檢查同樣適用；新增 e2e `safe_mode_checks_project_endpoint`。
- D-115（#601）自動合併，兩邊行為都在。
- 中間的 `0b6a46263`、`991706610` 兩個合併 commit 單獨編不過，由最後一個 commit 修正；請以 1e1625230 之後為準。

## 行為變更
- 專案檔指定**非本機** endpoint、金鑰來自使用者層的既有用法（含 CI），現在必須先信任資料夾，或設定 `OMMD_TRUST_WORKSPACE=1`。
- `ultrareview`：信任上層目錄不再涵蓋其中的巢狀 repo。

## 測試（前一個 head 1e1625230，本次合併之前）
- `cargo check --workspace --tests`：rc=0。
- `cargo test --no-fail-fast`（全 workspace，分兩組）：cli 1181 passed、**5 failed**、3 ignored；其餘 crate 1446 passed、0 failed、1 ignored。
- 5 項失敗全在 `d052_mcp_session_load`（`refusal for … expected`）。lead 告知這是 main 的既有失敗（#631 改了訊息，測試沒跟上），由 `MAIN-CI-fail-9ea27610b461` 另開 PR 修正；本分支未改，也沒有另外在 main 上重跑比對。
- e2e `d113_endpoint_trust` 32 項全過。
- `MODULE-LINT OK 656`。

## 驗收條件
AC-292-01～17、AC-292-19、AC-292-20。

## 範圍外
- FR-292-10／AC-292-18 屬 D-115（已合入）。D-116 的 `env/subprocess.rs` 不在本 PR。
- `settings/safe_mode.rs` 的註解說設定載入沒有資料夾信任判定，因此 safe mode 一律不採用專案層的 allow 規則。本 PR 合入後已有信任判定，但是否放寬屬 REQ-051，這裡不改。

## Commits
Task ID D-113；分支 `D-113-swe-20262235`；worktree `/home/ubuntu/Workspace/oh-my-moda-wt/D-113-swe-20262235`
- 8ff4e18c7 D-113: 併入 main，解 ultrareview.rs 的 use 衝突（trust、prompt_text 都保留）
- b7bb27f7f D-113: 併入 main，解 setup.rs 的 mod 宣告衝突（endpoint_trust、gate_notice 都保留）
- 1e1625230 D-113: 配合 main 的 context_window 與 read_managed 新簽名，endpoint 未受信任時不查模型清單
- 991706610 D-113: 併入最新 main
- 0b6a46263 D-113: 併入 main，解 D-174 的 settings.rs 與 module-baseline 衝突，補 safe mode 測試
- 25e14e8c3 D-113: 併入 main（D-115 帶金鑰請求不跟隨跨主機重新導向）
- 61754a7b8 D-113: 併入 main，解 D-103 的 module-baseline 衝突（依合併後實測值重寫）
- 579a1bb51 D-113: 併入 main，解 D-105 的分類器用戶端衝突
- 8b20d0f2f D-113: 併入 main，解 SA-180 的 Classifier::new 衝突
- 590ea3c36 D-113: 未信任的專案設定不得把使用者金鑰送到其指定的 endpoint

🤖 Generated with [Claude Code](https://claude.com/claude-code)

**已合入：** PR #644 8ac25debde99a431652a5eb1858e725766f710e2（pr_merge.py）
