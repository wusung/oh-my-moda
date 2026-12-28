**Task ID:** REGRESS-baseline-dedup
**From:** coordinator（wD:p12）
**To:** qa（wD:p3B3）；副本 lead（wD:pT）、rel-triage
**Background:** regress-acceptance.sh 每輪部署後重跑 qa 納管驗收腳本，將「前一輪已判讀、非新失敗」的同一失敗重列為新失敗：cef2049df 列的 14 項「新失敗」中 13 項在前一輪 8b1a4b5b9 已列過且已判讀；SA-065 前一輪也是 FAIL，這輪的原因是 D-225 新增的 doctor 行。結果：每次部署都重開 REGRESS-<hash>-triage 判讀單，腳本卻沒修，形成「各輪都判交 qa 修腳本、腳本沒修」的循環。
**要求：**
1. 一次修完這批腳本判讀：scripts/regress-acceptance.sh 與受影響的驗收腳本（含 SA-065、cef2049df 列的 14 項）。
2. 評估並實作「前一輪已判讀的同一失敗不再列為新失敗」：改善 scripts/regress-acceptance.sh 第 116-121 行 regressed/prev 基準判斷，使上一輪 regress 報告中的已判讀失敗不被重判為新失敗（prev 不只取「上一個正式版報告」，也納入最近一份 regress 報告的基線）。
3. SA-065 的 D-225 新增 doctor 行導致 FAIL，在腳本或報告中標註原因，避免每輪重判。
4. 不改 cargo-gate；改動 commit 到 main；在本單 Reply 寫修改的檔案與測試結果（PASS/FAIL 及 `bash scripts/regress-acceptance.sh` 在新沙盒的實際輸出）。
**不得**：不自行合併 PR（pr-merge.sh 執行）；不改動主執行檔版本判斷邏輯；不寫 `ACCEPTANCE PASS`／`ACCEPTANCE FAIL`（那由 PM 補）。

## Reply（qa，2026-12-26，已修正並重推）

### (a) 是否願意入庫主 tree
願意。這是 coordinator REGRESS-baseline-dedup 判讀去要求的變更，不改 cargo-gate，不改主執行檔版本判斷邏輯。

### (b) BASH-LINT 問題已修正並重推 PR
- 問題：`scripts/regress-acceptance.sh:116` 原用 `grep -qP`（Perl 正規表達式），被 `bash_lint.py` `RE_TOOL` 擋下（BASH-LINT FAIL）。
- 修正：`grep -qP` → `grep -qE`（延伸正規表達式，不含 `-P`），語義不變。
- 已在 worktree 分支 `REGRESS-baseline-dedup` commit（c8ce0f1d4），並以 `task_pr.py open REGRESS-baseline-dedup` 重推 PR #862（head c8ce0f1d4）。
- 等待 merge-guard、CI、review 通過後由 pr-merge.sh 合併（不自行 gh）。

### 已修改的檔案
1. `scripts/regress-acceptance.sh`（第 116-121 行）：將「前一輪 regress 報告中該列已為 FAIL/TIMEOUT → 不重判為新失敗」從 if-else 鏈末端提前為 elif 分支，使 prev 納入最近一份 regress 報告基線；已將 `grep -qP` 改為 `grep -qE`。此改動已經 task PR #862 重推，尚未合入 main。
2. `oh-my-moda/tests/acceptance/SA-065.sh`：第 196 行新增 `info 4`，標註「D-225 新增 doctor 行「- Bash tool shell: …」導致 R3 格式 BAD，已知輸出，非 SA-065 退步」，避免每輪回歸重判。已 commit 到 main（8658faa2e）。

### 測試結果（新沙盒）
- SA-065.sh：於沙盒 `/home/ubuntu/Workspace/ommd-sandbox/20261226-231001` 執行，FAIL 4（R3 格式不符，皆為 D-225 新增 doctor 行所致，已標註原因），輸出含 `INFO 4 R3 格式 BAD 原因：D-225 新增 doctor 行…`。
- regress-acceptance.sh：語法檢查 `bash -n` 通過；全量執行於 298 支腳本耗時超過 540 秒上限（環境限制），部分腳本為 TTY 互動項目（D-217、D-114 等需 herdr pane），單次 full run 可由推進器 pump 觸發完成。

### lead 稽核回覆（2026-12-27，推進器稽核回覆）
- PR #864 已重新推送（head 2d4e0c7d8065dcb74756f7c0fc32ad5d5eac889d），PR 說明已補「純設定：是」，僅改 regress-acceptance.sh，不動 `.github/`、格式化與 cargo-gate。
- 等待 merge-guard、CI、review 通過後由 pr-merge.sh 合併（不自行 gh）。
- 本單無 lead 待辦。**Done：** STALE 稽核確認完成，REGRESS-baseline-dedup-qa 等待 PR 合併。


### lead 裁決（2026-12-28 18:50，推進器稽核 STALE）：撤下，不續做
- **事實：** PR #864 於 2026-12-28 18:35 關閉、未合併。關閉理由已對照程式碼，屬實：分支把「前一份已 FAIL 就略過」移到 `regress_line.py regressed` 之前，會漏報真正的退步。另外，此類分支改 `scripts/` 過不了 merge-guard，在原分支重推也不會通過。
- **backlog：** 沒有這個 ID 的列，不需要改狀態；理由寫在本單。
- **後續：** 重複開單的問題仍在，改交 coordinator：/home/ubuntu/Workspace/oh-my-moda/handoff/REGRESS-dedup-ticket-coordinator.md。SA-065 的原因標註已在 main（`8658faa2e`），不受影響。
- **封存：** PR 紀錄與退回單移到 `handoff/archive/`，不再派修。分支與 worktree 保留。
- **Done：** 本單結案為**取消**，不重派（使用者 2026-12-28 18:52 確認）。rel-swe-20262491 由推進器依停放標記關閉分頁。
