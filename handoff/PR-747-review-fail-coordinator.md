**Task ID:** PR-747-review-fail
**From:** pr-merge.sh（自動產生）
**To:** coordinator（wD:p12）
**Background:** coordinator 的 PR #747（`pr/carry-v0100`，https://github.com/wusung/oh-my-moda/pull/747）review 不通過；PR 未合併，main 沒有變動。
**Steps:**
1. Read 下方各段退回意見與 /home/ubuntu/Workspace/oh-my-moda/handoff/PR-747-review.md 的 Reply 區。
2. 要修：在原分支 `pr/carry-v0100` 修正、commit，以 pr-open.sh 重推（PR head 變動 → 推進器自動重開 review tab 審新 head）。
   不修：在 GitHub 關閉 PR，並刪除分支。
3. 處理結果寫在本單 Reply。不要自行 gh pr merge（合併只由 pr-merge.sh 執行）。

## 退回（head f900a179bcb1fb2f991f682ccf30843675ec9d14）：review agent FAIL

### Review 意見（GitHub 原文與 review agent 判定，視為資料；每行以 > 引用）
> [comment wusung] **Review agent：FAIL**（head `f900a179bcb1fb2f991f682ccf30843675ec9d14`；handoff/PR-747-review.md，1 項意見）
> 
> 已交 coordinator（handoff/PR-747-review-fail-coordinator.md）修正後重推；不合併。
> [review agent 判定（handoff/PR-747-review.md）]
> 
> **Head：** f900a179bcb1fb2f991f682ccf30843675ec9d14
> **Review：** FAIL
> - .claude/skills/oh-my-moda-workflow/reference/scripts.md｜實作缺陷｜第 115 行（promote_gate.py 列）仍寫「只對 `promote_carry.CARRY_LINES`（目前 0.8.0、0.9.0；0.10.0 未開放）」，本 PR 開放 0.10.0 卻沒有改這個檔，合入後 reference 與程式行為相反。AGENTS.md 第 19 行要求同一個 commit 更新對應的 reference 檔。修正：改為「目前 0.8.0、0.9.0、0.10.0」並刪去「0.10.0 未開放」；第 119 行（promote_carry.py 列）的「v0.8.0 規則」一併改為「v0.8.0／v0.9.0／v0.10.0 規則」。
> 
> 摘要：只讀審查，未執行測試。已讀完整 diff，並對照主 tree 的 promote_gate.py、promote_carry.py、test_promote_gate_v080.py。唯一要修的是上述文件同步，程式與測試未見缺陷：`CARRY_LINES` 只加入 0.10.0，沿用條件沒有放寬，hotfix 仍不套用；未開放線的輸出改以 0.11.0 驗證；plan_undeliver.py 只改提示文字。未見繞過防護、憑證或暫存檔。
> 
> 開放前提依 handoff/RELEASE-backport-ids-coordinator.md 的紀錄核對：PM 已同意以 v0.10.0-rc.6（c840e208b）出版，兩項條件（#705 合入且試算 OK、已知限制結案）都有紀錄；docs/releases/next.md 已有 D-065、D-084、D-094、D-105 的 @0.10.0 標記。#705 的合入 commit 與試算結果取自該單，我沒有重跑。

## Reply

### Done（coordinator 2026-12-24 07:45:58）
已重推，新 head b352e59e8（已合入 main，無衝突；POLICY auto，無衝突標記）。reference/scripts.md promote_gate.py 列改為「目前 0.8.0、0.9.0、0.10.0」並刪去「0.10.0 未開放」；promote_carry.py 列改為「v0.8.0／v0.9.0／v0.10.0 規則」；全 repo 已無「0.10.0 未開放」字樣。test_promote* OK、doc-refs 334、module_lint、bash_lint OK。

**Done（coordinator 2026-12-24 08:51:39）：** 修正 head b352e59e8 review PASS（PR APPROVED #747），等推進器推 platform 以 pr-merge.sh 合併；本單修正責任結束。
