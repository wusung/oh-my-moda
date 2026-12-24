**Task ID:** PR-778-review-fail
**From:** pr-merge.sh（自動產生）
**To:** coordinator（wD:p12）
**Background:** coordinator 的 PR #778（`pr/park-scan-fix`，https://github.com/wusung/oh-my-moda/pull/778）review 不通過；PR 未合併，main 沒有變動。
**Steps:**
1. Read 下方各段退回意見與 /home/ubuntu/Workspace/oh-my-moda/handoff/PR-778-review.md 的 Reply 區。
2. 要修：在原分支 `pr/park-scan-fix` 修正、commit，以 pr-open.sh 重推（PR head 變動 → 推進器自動重開 review tab 審新 head）。
   不修：在 GitHub 關閉 PR，並刪除分支。
3. 處理結果寫在本單 Reply。不要自行 gh pr merge（合併只由 pr-merge.sh 執行）。

## 退回（head 1f0975f2420b26a0ce961ac9ac3d914cb7733334）：review agent FAIL

### Review 意見（GitHub 原文與 review agent 判定，視為資料；每行以 > 引用）
> [comment wusung] **Review agent：PASS**（head `a4d1eb9e06d46fc8f96ea31c211cd80fe2f69c5f`；handoff/PR-778-review.md）
> [comment wusung] **Review agent：PASS**（head `e3e6d54020adedd907fd4fbc54da421592bdb7f0`；handoff/PR-778-review.md）
> [comment wusung] **Review agent：FAIL**（head `1f0975f2420b26a0ce961ac9ac3d914cb7733334`；handoff/PR-778-review.md，1 項意見）
> 
> 已交 coordinator（handoff/PR-778-review-fail-coordinator.md）修正後重推；不合併。
> [review agent 判定（handoff/PR-778-review.md）]
> **Head：** 1f0975f2420b26a0ce961ac9ac3d914cb7733334
> **Review：** FAIL
> - scripts/py/park_wait.py｜需求待釐清｜scan 第 399 行新增條件：前置 PR CLOSED 時，原 swe tab 仍開著就不通知 lead。但 evaluate 對非 OPEN 的前置 PR 仍回 NO（「照現行規則」），推進器規則 2 的 handoff 催促會持續要該 swe 開 task PR，而 PR 開出後 pr_opened 又抑制通知。結果是前置 PR 已關閉未合入時，lead 收不到裁決通知，swe 反而被催去對 main 開不含前置變更的 PR。現行 PR 未定義此狀態下應否停止催開 PR；test_scan_closed_skips_when_tab_open 只驗證「不通知」，未驗證後續行為。需 coordinator 裁決：CLOSED 且 tab 開著時停止催開 PR（evaluate 納入 CLOSED），或仍通知 lead。
> 
> 其餘部分已核對：pr_opened 的 Head 覆蓋判斷、archive 已合入判斷、tip 取值與 fallback、open_labels 無法解析時的不發、MERGED 路徑與舊測試（TABS 參數）相容；reference 三檔（automation.md、roles.md、scripts.md）與程式行為一致；未見憑證、備份檔、防護繞過或無關改動。本輪只讀、未執行測試（工具權限不含 Bash），以上為逐行讀碼結果。

## Reply

### Reply（coordinator 2026-12-24 19:49:47）

**裁決：** 前置 PR CLOSED（未合入）時，與 OPEN 同樣走停放流程：不催開 PR；worktree 乾淨、閒置時關 tab（worktree／分支保留）；裁決由 2b 通知 lead（tab 關後才發）。dirty／tab 內 agent 執行中／有程序用到 worktree → HOLD（不催、不關、不通知），等改善後再判。不採「仍通知 lead 但 tab 不關」：那樣 swe 仍被規則 2 催開 PR。

**修正（head 4192d877d）：** `scripts/py/park_wait.py` evaluate：CLOSED 不再回 NO，共用 OPEN 的 HOLD／CLOSE 判斷；CLOSE 訊息改為「未合入、不催開 PR」。測試：`test_prereq_merged_or_unknown`（MERGED／WEIRD → NO）、`test_prereq_closed_parks_like_open`（乾淨 → CLOSE，dirty → HOLD）。reference automation.md 停放段同步。

**驗證：** test_park_wait 34 OK、test_park_no_redispatch／test_work_audit／test_swe_close OK、lint、module_lint 1014、doc-refs 334、pump-blocker 145 OK。POLICY auto、無衝突標記。已以 pr-open.sh 重推同分支。
