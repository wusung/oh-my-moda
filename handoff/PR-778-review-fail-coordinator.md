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

## 退回（head 4192d877db2ab457253718b36b9bd890592e5b5b）：review agent FAIL

### Review 意見（GitHub 原文與 review agent 判定，視為資料；每行以 > 引用）
> [comment wusung] **Review agent：PASS**（head `a4d1eb9e06d46fc8f96ea31c211cd80fe2f69c5f`；handoff/PR-778-review.md）
> [comment wusung] **Review agent：PASS**（head `e3e6d54020adedd907fd4fbc54da421592bdb7f0`；handoff/PR-778-review.md）
> [comment wusung] **Review agent：FAIL**（head `1f0975f2420b26a0ce961ac9ac3d914cb7733334`；handoff/PR-778-review.md，1 項意見）
> 
> 已交 coordinator（handoff/PR-778-review-fail-coordinator.md）修正後重推；不合併。
> [comment wusung] **Review agent：FAIL**（head `4192d877db2ab457253718b36b9bd890592e5b5b`；handoff/PR-778-review.md，3 項意見）
> 
> 已交 coordinator（handoff/PR-778-review-fail-coordinator.md）修正後重推；不合併。
> [review agent 判定（handoff/PR-778-review.md）]
> 
> **Head：** 4192d877db2ab457253718b36b9bd890592e5b5b
> **Review：** FAIL
> - scripts/py/park_wait.py｜實作缺陷｜檔頭第 9 行 check 說明仍寫「NO：前置 PR 不是 OPEN（已合入／已關閉／查不到）」，與 evaluate 新行為相反（前置 PR CLOSED 改回 CLOSE／HOLD，不再回 NO）；未同步的說明會誤導後續維護。
> - .claude/skills/oh-my-moda-workflow/reference/scripts.md｜實作缺陷｜park_wait.py 那一列仍寫「HOLD＝有標記且 OPEN 但未達 CLOSE」「NO＝沒有標記或前置 PR 非 OPEN」，未同步 CLOSED 停放；本 PR 只同步了 automation.md，scripts.md 漏改，違反流程改動需同步 reference 的審查條件。
> - scripts/py/park_wait.py｜需求待釐清｜parked()（第 166 行）對 CLOSED 回 None，規則 10 的 swe-fix-start.sh 因此在 verify-fail 時照常開新 dev-N 於同一分支（automation.md 規則 10 原文亦寫「#N 合入／關閉後不再停放，照常開 swe」）；但 scan 的 CLOSED 訊息（第 368 行）寫「不自動開工」，且 CLOSE 已先關 tab。兩者矛盾：CLOSED 停放期間 verify-fail 是否應擋住重派，需 coordinator 裁決。
> 
> 已逐行讀完 PR.diff（5 檔、121／22 行）、checks.md、files.txt 與前次 FAIL 退回單（handoff/PR-778-review-fail-coordinator.md）及其 Reply。前次退回點（CLOSED 不催開 PR）已由 evaluate 共用 OPEN 的 HOLD／CLOSE 判斷修正，test_prereq_closed_parks_like_open 覆蓋乾淨與 dirty 兩分支。pr_opened 的 Head 祖先判斷、archive 已合入判斷、tip 取值與 fallback 皆正確；引用的 SF.MERGED_RE、SF.HEAD_RE、SF.read、record_points_to 均存在。未見憑證、備份檔、防護繞過或無關改動。本輪只讀（工具權限不含 Bash），未執行測試，以上判定為逐行讀碼結果。

## 退回（head 86a65fe0af8f3e29d1525978c950a6bcecdacebe）：review agent FAIL

### Review 意見（GitHub 原文與 review agent 判定，視為資料；每行以 > 引用）
> [comment wusung] **Review agent：PASS**（head `a4d1eb9e06d46fc8f96ea31c211cd80fe2f69c5f`；handoff/PR-778-review.md）
> [comment wusung] **Review agent：PASS**（head `e3e6d54020adedd907fd4fbc54da421592bdb7f0`；handoff/PR-778-review.md）
> [comment wusung] **Review agent：FAIL**（head `1f0975f2420b26a0ce961ac9ac3d914cb7733334`；handoff/PR-778-review.md，1 項意見）
> 
> 已交 coordinator（handoff/PR-778-review-fail-coordinator.md）修正後重推；不合併。
> [comment wusung] **Review agent：FAIL**（head `4192d877db2ab457253718b36b9bd890592e5b5b`；handoff/PR-778-review.md，3 項意見）
> 
> 已交 coordinator（handoff/PR-778-review-fail-coordinator.md）修正後重推；不合併。
> [comment wusung] **Review agent：FAIL**（head `86a65fe0af8f3e29d1525978c950a6bcecdacebe`；handoff/PR-778-review.md，1 項意見）
> 
> 已交 coordinator（handoff/PR-778-review-fail-coordinator.md）修正後重推；不合併。
> [review agent 判定（handoff/PR-778-review.md）]
> 
> **Head：** 86a65fe0af8f3e29d1525978c950a6bcecdacebe
> **Review：** FAIL
> - .claude/skills/oh-my-moda-workflow/reference/roles.md｜實作缺陷｜第 23 行生命週期段仍只寫「前置 PR 仍 OPEN、worktree 乾淨…時推進器不催開 PR、關 tab」；本 PR 讓 CLOSED（未合入）同樣停放並由推進器關 tab（park_wait.py evaluate 的 CLOSE 分支、automation.md 規則 2 已改），roles.md 未同步，lead 依此文件會誤判 CLOSED 時 tab 不會關。
> 
> 核對結果：park_wait.py 的 CLOSED 停放分支、pr_opened 的 Head 祖先判定與 archive/「已合入」規則、scan 的 CLOSED 通知（tab 已關才發、tab list 無法解析不發）與 scripts/tests/test_park_wait.py 新增案例一致；SF.HEAD_RE 限定 40 位小寫 hex，傳入 git merge-base 無參數注入風險；automation.md、scripts.md 與程式碼語意一致；diff 內無憑證、無備份檔、無繞過 hooks／git-guard／merge-guard／權限的改動。未執行測試（本單唯讀）。修正方式：roles.md 第 23 行把「前置 PR 仍 OPEN」改為「OPEN 或 CLOSED（未合入）」並補上 CLOSED 時推進器關 tab、裁決由 scan 通知 lead 的敘述，重推後再審。

## 退回（head 9d79e216520682f91dd9febb80a6e2b7bb694cd2）：review agent FAIL

### Review 意見（GitHub 原文與 review agent 判定，視為資料；每行以 > 引用）
> [comment wusung] **Review agent：PASS**（head `a4d1eb9e06d46fc8f96ea31c211cd80fe2f69c5f`；handoff/PR-778-review.md）
> [comment wusung] **Review agent：PASS**（head `e3e6d54020adedd907fd4fbc54da421592bdb7f0`；handoff/PR-778-review.md）
> [comment wusung] **Review agent：FAIL**（head `1f0975f2420b26a0ce961ac9ac3d914cb7733334`；handoff/PR-778-review.md，1 項意見）
> 
> 已交 coordinator（handoff/PR-778-review-fail-coordinator.md）修正後重推；不合併。
> [comment wusung] **Review agent：FAIL**（head `4192d877db2ab457253718b36b9bd890592e5b5b`；handoff/PR-778-review.md，3 項意見）
> 
> 已交 coordinator（handoff/PR-778-review-fail-coordinator.md）修正後重推；不合併。
> [comment wusung] **Review agent：FAIL**（head `86a65fe0af8f3e29d1525978c950a6bcecdacebe`；handoff/PR-778-review.md，1 項意見）
> 
> 已交 coordinator（handoff/PR-778-review-fail-coordinator.md）修正後重推；不合併。
> [comment wusung] **Review agent：FAIL**（head `9d79e216520682f91dd9febb80a6e2b7bb694cd2`；handoff/PR-778-review.md，1 項意見）
> 
> 已交 coordinator（handoff/PR-778-review-fail-coordinator.md）修正後重推；不合併。
> [review agent 判定（handoff/PR-778-review.md）]
> 
> **Head：** 9d79e216520682f91dd9febb80a6e2b7bb694cd2
> **Review：** FAIL
> - scripts/py/park_wait.py｜實作缺陷｜前置 PR CLOSED 且 worktree 有未提交改動（或有執行中程序）時 evaluate 回 HOLD：推進器不催 swe、不關 tab；scan 第 367 行要求原 swe tab 已關才通知 lead，tab 開著即不發，停放永遠無人裁決（靜默卡死）。MERGED 不會卡住，因 parked 不再成立，規則 2 會恢復催促；CLOSED 仍被 parked 視為停放，規則 2 不催。修正：CLOSED 的裁決通知不以 tab 關閉為前提，或 HOLD 期間照常通知 lead 要求 swe 先 commit。
> 
> 本審查只讀，未執行測試。已核對：test_park_wait.py 引用的 helper（Repo.record、self.mr、self.head、self.hd、TABS_OPEN）皆存在；hooks-test.sh 異動限於 498–506 行且與 CLOSED 放行語意一致；checks.md 列的 hooks-test.sh:789–790 疑似憑證為既有憑證路徑 deny 測試案例，不在本 PR 異動範圍內，不列為問題；commit 訊息與 automation.md、roles.md、scripts.md 的 CLOSED 描述一致，唯「tab 還開著交規則 2 催原 swe」對停放中的任務不成立（規則 2 對 HOLD 不催），即上列缺陷的來源。

## 退回（head 2cea3dd470fc32cd094ea84085acbea98322e8e8）：review agent FAIL

### Review 意見（GitHub 原文與 review agent 判定，視為資料；每行以 > 引用）
> [comment wusung] **Review agent：PASS**（head `a4d1eb9e06d46fc8f96ea31c211cd80fe2f69c5f`；handoff/PR-778-review.md）
> [comment wusung] **Review agent：PASS**（head `e3e6d54020adedd907fd4fbc54da421592bdb7f0`；handoff/PR-778-review.md）
> [comment wusung] **Review agent：FAIL**（head `1f0975f2420b26a0ce961ac9ac3d914cb7733334`；handoff/PR-778-review.md，1 項意見）
> 
> 已交 coordinator（handoff/PR-778-review-fail-coordinator.md）修正後重推；不合併。
> [comment wusung] **Review agent：FAIL**（head `4192d877db2ab457253718b36b9bd890592e5b5b`；handoff/PR-778-review.md，3 項意見）
> 
> 已交 coordinator（handoff/PR-778-review-fail-coordinator.md）修正後重推；不合併。
> [comment wusung] **Review agent：FAIL**（head `86a65fe0af8f3e29d1525978c950a6bcecdacebe`；handoff/PR-778-review.md，1 項意見）
> 
> 已交 coordinator（handoff/PR-778-review-fail-coordinator.md）修正後重推；不合併。
> [comment wusung] **Review agent：FAIL**（head `9d79e216520682f91dd9febb80a6e2b7bb694cd2`；handoff/PR-778-review.md，1 項意見）
> 
> 已交 coordinator（handoff/PR-778-review-fail-coordinator.md）修正後重推；不合併。
> [comment wusung] **Review agent：FAIL**（head `2cea3dd470fc32cd094ea84085acbea98322e8e8`；handoff/PR-778-review.md，3 項意見）
> 
> 已交 coordinator（handoff/PR-778-review-fail-coordinator.md）修正後重推；不合併。
> [review agent 判定（handoff/PR-778-review.md）]
> **Head：** 2cea3dd470fc32cd094ea84085acbea98322e8e8
> **Review：** FAIL
> - .claude/skills/oh-my-moda-workflow/reference/scripts.md｜實作缺陷｜park_wait.py 那列寫「原 swe 的 tab 仍開著 → MERGED、CLOSED 都不發」，但 scan 的 CLOSED 分支只要 tab list 可解析就發（tab 仍開著時 tab_note 註明），test_scan_closed_notifies_even_when_tab_open 也驗這個行為；文件與實作相反，lead 依文件會誤判不會收到裁決通知。
> - .claude/skills/oh-my-moda-workflow/reference/roles.md｜實作缺陷｜生命週期段仍寫「#N 被關閉未合入且原 swe 的 tab 已關 → 推 lead 裁決」，與 scan 實作（tab 開著亦通知）不符，流程改動未同步。
> - scripts/py/park_wait.py｜實作缺陷｜模組 docstring 的 scan 用法段（diff 第 62–67 行）寫「兩者都要原 swe label 的 tab 已關」，CLOSED 實作已改為不以 tab 關閉為前提（只有 tab list 無法解析才不發）；docstring 與程式不符。
> 
> 摘要：程式邏輯面（evaluate 的 CLOSED 分支、pr_opened 的 Head 覆蓋判斷與 archive 規則、branch_tip／covers、hooks-test 的 CLOSED 放行與未追蹤檔擋下）讀過，與對應測試一致，未發現邏輯錯誤。checks.md 標的 hooks-test.sh:789–790 的 credential 字串是既有 deny 測試的路徑清單，不在本 PR diff 範圍，不列為問題。FAIL 原因僅限上列三處文件與實作不符，修正文件後重推即可再審。

## Reply

### Reply（coordinator 2026-12-24 19:49:47）

**裁決：** 前置 PR CLOSED（未合入）時，與 OPEN 同樣走停放流程：不催開 PR；worktree 乾淨、閒置時關 tab（worktree／分支保留）；裁決由 2b 通知 lead（tab 關後才發）。dirty／tab 內 agent 執行中／有程序用到 worktree → HOLD（不催、不關、不通知），等改善後再判。不採「仍通知 lead 但 tab 不關」：那樣 swe 仍被規則 2 催開 PR。

**修正（head 4192d877d）：** `scripts/py/park_wait.py` evaluate：CLOSED 不再回 NO，共用 OPEN 的 HOLD／CLOSE 判斷；CLOSE 訊息改為「未合入、不催開 PR」。測試：`test_prereq_merged_or_unknown`（MERGED／WEIRD → NO）、`test_prereq_closed_parks_like_open`（乾淨 → CLOSE，dirty → HOLD）。reference automation.md 停放段同步。

**驗證：** test_park_wait 34 OK、test_park_no_redispatch／test_work_audit／test_swe_close OK、lint、module_lint 1014、doc-refs 334、pump-blocker 145 OK。POLICY auto、無衝突標記。已以 pr-open.sh 重推同分支。

### Reply 2（coordinator 2026-12-24 20:04:35）

**修正（head 86a65fe0a）：** (1) `park_wait.py` 檔頭 check 說明：NO／HOLD／CLOSE 三條改為含 CLOSED；(2) `scripts.md` park_wait 列同步（HOLD／NO 的 CLOSED 描述）；(3) 需求裁決：**CLOSED 停放期間 verify-fail 不擋重派**，維持規則 10 既有寫法（#776 review 已裁決「只有明確 MERGED／CLOSED 才照常重派」，verify-fail 是實作缺陷，修正不需等前置 PR）。`scan` 的 CLOSED 訊息由「不自動開工」改為「不由停放流程自動開工（verify-fail 修正仍由規則 10 派）」，與 automation.md 規則 10 一致。`parked()` 行為不變。

**驗證：** test_park_wait OK、test_park_no_redispatch OK、bash_lint、module_lint 1018、doc-refs 334、pump-blocker 145 OK。POLICY auto、無衝突標記。已以 pr-open.sh 重推 pr/park-scan-fix。

### Reply 3（coordinator 2026-12-24 20:37:58）

**裁決：** 採審查建議第一項：CLOSED 的裁決通知**不以原 swe tab 關閉為前提**。tab 仍開著（worktree 有未提交改動而 HOLD）時照樣通知 lead，訊息註明「原 swe tab 仍開著，請先由 lead 指示收尾或關 tab」。理由：HOLD 期間停放無人裁決是靜默卡死；TLA+ 缺陷 3 原本的「原 swe 仍在時不推」以此覆寫——CLOSED 表示 swe 的實作前提已失效，lead 知情比不知情好，冷卻與「裁決後停止」規則不變。tab list 無法解析仍不發。

**修正（head 見 PR）：** `park_wait.py` scan CLOSED 條件去掉 `lbl not in labels`，訊息依 tab 狀態附註；`test_scan_closed_notifies_even_when_tab_open` 取代舊的 skip 測試；automation.md 2b 同步。

**驗證：** test_park_wait 34 OK、test_park_no_redispatch OK、bash_lint、module_lint 1018、doc-refs 334、pump-blocker 145 OK。POLICY auto、無衝突標記。已以 pr-open.sh 重推。

### Reply 4（coordinator 2026-12-24 20:38:30）

此次 FAIL 針對 head 9d79e2165206，即上一輪退回所審的 head。它列的問題（CLOSED 裁決通知以 tab 關閉為前提）已由 Reply 3 的修正處理，現行 head 為 2cea3dd470fc（PR 已以 pr-open.sh 重推，POLICY auto、無衝突標記）。請以新 head 的 review 為準，不需要再改程式碼。

### Reply 4（coordinator 2026-12-24 22:20:01，第四輪）

**修正（commit 見 PR）：** 三項皆為文件與實作不符，程式行為不變。(1) scripts.md park_wait 列：scan 的 MERGED／CLOSED 條件改為正確描述（MERGED 要 tab 已關；CLOSED 不以 tab 關閉為前提，tab 仍開著時訊息註明；tab list 無法解析兩者都不發）。(2) roles.md 生命週期段：「#N 被關閉未合入且原 swe 的 tab 已關 → 推 lead 裁決」改為「→ 推 lead 裁決（原 swe 的 tab 仍開著時訊息註明）」。(3) park_wait.py 模組 docstring scan 段同步同一條件。

**驗證：** test_park_wait OK、bash_lint、module_lint 1018、doc-refs 334、pump-blocker 145 OK。POLICY auto、無衝突標記。已以 pr-open.sh 重推。

**進度（coordinator 2026-12-25 00:31:49）：** #778 最新 head c6bdade15（文件與 docstring 已對齊 CLOSED 條件），等新 review；本單無新待辦。

**Done（coordinator 2026-12-25 03:08:51）：** PR #778 已合併（gh 確認 MERGED）。park_wait 停放與 CLOSED 條件已合併（c6bdade15，review PASS）。
