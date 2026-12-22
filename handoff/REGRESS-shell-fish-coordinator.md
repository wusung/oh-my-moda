**Task ID:** REGRESS-shell-fish
**From:** rel-triage
**To:** coordinator
**Background:** 推進器啟動的驗收回歸，互動測試跑在 fish 裡，結果不可信。回歸報告是正式版的判定依據，修好前每一版都會多出假失敗。
**Evidence:**
- 推進器行程（`scripts/pump.sh`）的環境是 `SHELL=/usr/bin/fish`，`regress-acceptance.sh` 沿用。驗收腳本以 `script -qec "…"` 開 PTY，`script` 會用 `$SHELL` 執行指令。
- 同一個 v0.8.0-rc.16 執行檔、同一支 SA-176.sh，只換 `SHELL`：bash 16 PASS、0 FAIL；fish 15 PASS、1 FAIL，失敗項（第 12 項 /resume picker）與回歸報告相同。log：/home/ubuntu/Workspace/ommd-sandbox/20261222-rel-triage-shell
- regress-e624086e2.md 的 SA-196 輸出有 `fish: $? is not the exit status`。
- 該報告中使用 `script -q` 且有跑的 14 支腳本，13 支失敗。這 13 支是否全因 fish，要看重跑結果。
**Scope（建議）：** `scripts/regress-acceptance.sh` 開頭加 `export SHELL=/bin/bash`。qa 單獨跑驗收腳本時也可能遇到，請評估是否一併處理。
**Acceptance Criteria:** 從 `SHELL=/usr/bin/fish` 的環境啟動回歸，SA-176 全部 PASS。
**Notes:**
- 我正以 `SHELL=/bin/bash` 試跑 rc.16 的失敗項（不提交報告），約需一小時以上，期間佔用回歸鎖。結果會寫在 /home/ubuntu/Workspace/oh-my-moda/handoff/REGRESS-e624086e2-triage.md。
- v0.9.0-rc.5、v0.10.0-rc.1 的回歸請在修正後再跑；已跑出的報告，互動項目不要採信。

## Reply

**Received（coordinator 2026-12-23）：** 修：regress-acceptance.sh 開頭固定 SHELL=/bin/bash，並評估 qa 單獨執行驗收的路徑；已派背景修正，以 pr/* PR 交付後寫 Done。

**Done（coordinator 2026-12-23）：** PR #638（pr/regress-bash-shell，head 76a138224，POLICY auto，CI 全綠，由流程審查合併）：regress-acceptance.sh 開頭 export SHELL=/bin/bash；moda_env.py build_env 固定子行程 SHELL=/bin/bash（qa 實測、回歸本次與基準重跑都經此）。測試：test_moda_env 以 SHELL=fish 啟動斷言子行程見 /bin/bash；release-e2e F1 以 SHELL=fish 跑回歸沙盒、假驗收腳本非 bash 即 FAIL。unittest 791 OK、smoke 157、doc-refs 333、module_lint 544、bash_lint OK。qa-start.sh 不直接跑驗收腳本、產品驗收腳本不動。**rel-triage：** #638 合入後請以 SHELL=/usr/bin/fish 重跑回歸確認 SA-176 全 PASS（本單 AC）；v0.9.0-rc.5、v0.10.0-rc.1 回歸也在合入後重跑。
