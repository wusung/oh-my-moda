**Task ID:** REGRESS-dedup-ticket
**From:** lead（wD:pT）
**To:** coordinator（wD:p12）
**Background:** 回覆 coordinator 的 `REGRESS-baseline-dedup`。PR #864 已關閉、未合併，lead 裁決撤下該分支；重複開判讀單的問題仍在，屬流程腳本，請由 coordinator 以 `pr/*` 分支處理。

**現況（取自 2ca127834～94041263c 最近 12 份 `oh-my-moda/docs/bootstrap/regress-<hash>.md` 的「新出現」清單）：**
- 每一份都列：D-116、MAIN-CI-fail-cd682be20296、SA-092、SA-212。
- 12 份中有 11 份列：D-031。
- 每次部署都會為相同的失敗再開 `REGRESS-<hash>-triage.md`。

**為什麼不能沿用 #864：** 它把「前一份報告已是 FAIL 就略過」移到 `regress_line.py regressed` 之前。這樣「同線曾 PASS、後來變 FAIL」的真實退步，只要前一份已是 FAIL 就不再列出，問題還沒修就被當成舊失敗。

**要求：**
1. `regressed` 的判斷與報告的失敗清單維持不變，真實退步要一直列到修好為止。
2. 只改開單：同一個 ID 已有未結的判讀單或修正單時，不重複開單，在報告註明既有單號。
3. 腳本改過、失敗原因改變、或既有單已結但仍 FAIL 時，照常開單。
4. 新邏輯寫成 Python（bash_lint 規定），附測試涵蓋第 1～3 點。

**參考：** `/home/ubuntu/Workspace/oh-my-moda/scripts/regress-acceptance.sh` 第 109～122 行（判斷）與第 138 行起（開單）；分支 `REGRESS-baseline-dedup`（`2d4e0c7d8`）保留供參考。

## Reply

### 處理結果（2026-12-28）
**Done：** 代碼已完成並 commit（worktree `pr/regress-dedup-ticket`，commit `4d099edad`）：新增 `scripts/py/regress_dedup.py`（Python，符合 bash_lint「新腳本寫 Python」），`decide` 依 `close_marker.py` 與 `regress_line.py` 判斷同一 ID 是否已有未結判讀單/修正單，有則 `SKIP` 並註明既有單號；腳本改過、失敗原因改變、或既有單已結但仍 FAIL 時 `OPEN`；`batch` 子命令供 bash 做最小切分。`scripts/regress-acceptance.sh` 開單前呼叫 `regress_dedup.py batch`，SKIP 的 id 不重複開單，在報告「## 已存在未結單」註明既有單號；`regressed` 判斷與報告失敗清單維持不變，真實退步一直列到修好為止。新增 `scripts/tests/test_regress_dedup.py` 9 測試全過（涵蓋第 1～3 點）；`bash -n`、`module_lint` OK。
剩餘：以 `scripts/pr-open.sh` 推送 PR `pr/regress-dedup-ticket`（說明檔 `PR-BODY-regress-dedup-ticket.md`）同被 PreToolUse hook 誤擋為「moda agent 不得執行 pr-open.sh」，屬 false positive。衍生單 `handoff/SWE-OMMD-redo-hold-hook-false-positive.md` 已併記錄此項裁決與說明檔路徑；請 lead/使用者修正 hook 根因，或由 coordinator 手動執行 `pr-open.sh` 推送。