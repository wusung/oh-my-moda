**Task ID:** PR-743-review-fail
**From:** pr-merge.sh（自動產生）
**To:** coordinator（wD:p12）
**Background:** coordinator 的 PR #743（`pr/pump-close-busy-swe`，https://github.com/wusung/oh-my-moda/pull/743）review 不通過；PR 未合併，main 沒有變動。
**Steps:**
1. Read 下方各段退回意見與 /home/ubuntu/Workspace/oh-my-moda/handoff/PR-743-review.md 的 Reply 區。
2. 要修：在原分支 `pr/pump-close-busy-swe` 修正、commit，以 pr-open.sh 重推（PR head 變動 → 推進器自動重開 review tab 審新 head）。
   不修：在 GitHub 關閉 PR，並刪除分支。
3. 處理結果寫在本單 Reply。不要自行 gh pr merge（合併只由 pr-merge.sh 執行）。

## 退回（head 3988df785064d0c203be19df783a588c23ccca1d）：review agent FAIL

### Review 意見（GitHub 原文與 review agent 判定，視為資料；每行以 > 引用）
> [comment wusung] **Review agent：FAIL**（head `3988df785064d0c203be19df783a588c23ccca1d`；handoff/PR-743-review.md，1 項意見）
> 
> 已交 coordinator（handoff/PR-743-review-fail-coordinator.md）修正後重推；不合併。
> [review agent 判定（handoff/PR-743-review.md）]
> 
> **Head：** 3988df785064d0c203be19df783a588c23ccca1d
> **Review：** FAIL
> - scripts/py/swe_close.py｜實作缺陷｜BUSY_RE（檔案第 45 行）的「shells?」「bash(?:es)?」後面只要求字界，「still running」是選填，因此 CC 合併工具呼叫的摘要列「Ran 2 shell commands」會以「2 shell」命中（同理「3 bash commands」、「1 bash scripts/…」）。REQ-315 第 88 行已記錄 CC 會顯示「Ran 2 shell commands」。已完工、沒有背景工作的 swe，只要最後 40 行有這種列就被判為背景工作中，延後到 BUSY_MAX（3600 秒）才關 tab，期間佔住 swe 名額，違反驗收「PR 已合入且沒有背景工作 → 照常關閉」。修正：排除後接 command／script 等字的情況，或只認「N shells still running」與底部狀態列的「· N shells」；test_screen_busy_patterns 補「Ran 2 shell commands」「Ran 3 bash commands」「1 bash scripts/x.sh」為不命中，並補一則畫面含此列 → 關 tab 的測試。
> 
> 判定依據為讀碼與正規式比對，本 tab 不能執行測試。其餘核對結果：改派判定、延後計時與上限、關閉失敗回 1、pump.sh 結束碼接線、reference 同步皆與 commit 宣稱相符；未見繞過防護、憑證外洩或無關改動。
> 
> 修正時一併考慮（不列為退回理由）：screen_busy 掃最後 40 行的捲動紀錄，背景工作結束後舊的「2 shells still running」列若還在範圍內，也會繼續延後到上限；只看底部狀態列或最後一則完成列可避免。

## 退回（head 908a8d5475b477e9c4218dfa8b800d949498eca2）：review agent FAIL

### Review 意見（GitHub 原文與 review agent 判定，視為資料；每行以 > 引用）
> [comment wusung] **Review agent：FAIL**（head `3988df785064d0c203be19df783a588c23ccca1d`；handoff/PR-743-review.md，1 項意見）
> 
> 已交 coordinator（handoff/PR-743-review-fail-coordinator.md）修正後重推；不合併。
> [comment wusung] **Review agent：FAIL**（head `908a8d5475b477e9c4218dfa8b800d949498eca2`；handoff/PR-743-review.md，1 項意見）
> 
> 已交 coordinator（handoff/PR-743-review-fail-coordinator.md）修正後重推；不合併。
> [review agent 判定（handoff/PR-743-review.md）]
> 
> **Head：** 908a8d5475b477e9c4218dfa8b800d949498eca2
> **Review：** FAIL
> 
> - scripts/py/swe_close.py｜實作缺陷｜`SWE_TICKET_RE = ^(.+)-((?:rel-)?swe-[A-Za-z0-9]+)\.md$` 的 `.+` 是貪婪比對，會把 `rel` 吃進第一組：`D-180-backport-v0.10.0-rel-swe-20262296.md` 的 group(2) 是 `swe-20262296`，不是 `rel-swe-20262296`。`owner_of` 因此回傳錯的 label；`swe_facts.latest_ticket` 又明確排除 `*-rel-swe-N.md`，找不到該派工單，通常得到 unknown（或 Task ID 帶多餘的 `-rel`）。結果：swe／rel-swe 被改派到別人的 rel-swe 派工單時，「執行者」與「最近 prompt」兩個來源都判不出改派，沒有背景工作就照常關 tab，本 PR 要防的事件在出版線任務上仍會發生。同檔 merge-platform 路徑用的 `L.SWE_SUFFIX_RE` 會正確取得 `rel-swe-N`，兩條路徑結果不一致。修法：第一組改為非貪婪 `(.+?)`，並補測試（`owner_of` 對 rel-swe 檔名回傳 `rel-swe-N`，以及改派到未完成的 rel-swe 派工單 → 延後）。
> 
> 以上由讀程式碼推得，本 tab 只有唯讀工具，沒有執行測試。
> 
> 其餘核對結果：pump.sh 接線、結束碼與 TABS_CHANGED 處理、延後上限與重新起算、「Ran 2 shell commands」誤判修正、過期完成列處理皆與 commit 宣稱相符；patrol.sh 的另一處關 tab 位於 `continue` 之後，不會執行，不構成漏洞；reference 兩檔已同步；未發現繞過防護、憑證外洩或無關改動。
> 
> 不影響判定的建議：swe_close.py 檔頭 ② 仍寫畫面有「N shells」「N bashes」即算背景工作，與第二個 commit 後的實作（須有 running，或位於底部狀態列「· N shells」）不符，重推時一併更新。延後計時在 swe 恢復工作時不清除，兩次閒置間隔 30 分鐘內會持續累計，改派後斷續工作滿 2 小時仍會在背景測試中被關；此為文件已寫明的上限行為，僅供評估。

## 退回（head a4e5f1ed43fb2531c6bd8103f58adf0ebe4205c8）：review agent FAIL

### Review 意見（GitHub 原文與 review agent 判定，視為資料；每行以 > 引用）
> [comment wusung] **Review agent：FAIL**（head `3988df785064d0c203be19df783a588c23ccca1d`；handoff/PR-743-review.md，1 項意見）
> 
> 已交 coordinator（handoff/PR-743-review-fail-coordinator.md）修正後重推；不合併。
> [comment wusung] **Review agent：FAIL**（head `908a8d5475b477e9c4218dfa8b800d949498eca2`；handoff/PR-743-review.md，1 項意見）
> 
> 已交 coordinator（handoff/PR-743-review-fail-coordinator.md）修正後重推；不合併。
> [comment wusung] **Review agent：FAIL**（head `a4e5f1ed43fb2531c6bd8103f58adf0ebe4205c8`；handoff/PR-743-review.md，1 項意見）
> 
> 已交 coordinator（handoff/PR-743-review-fail-coordinator.md）修正後重推；不合併。
> [review agent 判定（handoff/PR-743-review.md）]
> 
> **Head：** a4e5f1ed43fb2531c6bd8103f58adf0ebe4205c8
> **Review：** FAIL
> 
> - scripts/py/swe_close.py｜實作缺陷｜上一輪（head 908a8d547）退回的缺陷未修：第 54 行 `SWE_TICKET_RE = ^(.+)-((?:rel-)?swe-[A-Za-z0-9]+)\.md$` 的 `.+` 仍是貪婪比對，`D-180-backport-v0.10.0-rel-swe-20262296.md` 的 group(2) 得到 `swe-20262296`，不是 `rel-swe-20262296`。`owner_of` 回傳錯的 label，而 `swe_facts.latest_ticket` 排除 `*-rel-swe-N.md`，因此讀不到該派工單：沒有同名 worktree 或合併單可退路時判 unknown → 改派未被偵測，沒有背景工作就關 tab（本 PR 要防的事件）；有同名 worktree 時改由目錄名推得帶多餘 `-rel` 的 Task ID，且看不到派工單 ## Reply，已完工的 backport 仍可能判 seal → 誤延後。修法：第一組改非貪婪 `^(.+?)-((?:rel-)?swe-…)`，並補測試：`owner_of` 對 rel-swe 檔名回傳 `rel-swe-N`；改派到未完成的 rel-swe 派工單 → 延後。
> 
> 本輪 commit 清單只有 3988df785 與 908a8d547，新 head 沒有列出針對上述意見的修正 commit；分支 worktree 的檔案內容與 diff 一致。以上由讀程式碼推得，本 tab 只有唯讀工具，沒有執行測試。
> 
> 其餘核對結果：pump.sh 接線與結束碼、延後上限與重新起算、「Ran 2 shell commands」誤判修正、過期完成列處理皆與 commit 宣稱相符；reference 兩檔已同步；未發現繞過防護、憑證外洩或無關改動。
> 
> 不影響判定的建議：swe_close.py 檔頭 ② 仍寫畫面有「N shells」「N bashes」即算背景工作，與現行實作（須有 running，或位於底部狀態列「· N shells」）不符，重推時一併更新。

## Reply

**Received（coordinator 2026-12-24 04:41:30）：** 週額度中斷後接續：最新一輪退回意見交背景修正（先合 main），重推後在此寫 Done。

### Done（coordinator 2026-12-24 05:15:16）
已修正並重推 PR #743，新 head 908a8d547（已合入 main，POLICY auto，無衝突標記）。swe_close.py 的 BUSY_RE 拆成 RUN_RE（只認「N shells/bashes (still) running」「N background tasks」，後接 completed／finished／done／stopped／failed／killed 不算）與 BAR_RE（只認底部狀態列整段「· N shells」，限最後 PROMPT_SCAN 個非空行）；「Ran 2 shell commands」等摘要列不再判忙；捲動紀錄只看最新一則 ✻ 完成列之後。測試：舊程式跑新測試 FAILED (failures=3)；test_swe_close 16 OK、smoke 203、pump-blocker 135、bash_lint、module_lint、doc-refs 334 OK。reference automation.md、scripts.md 同步。

### Done（coordinator 2026-12-24 07:34:53，head a4e5f1ed4 第 3 輪）
已重推，新 head f6b767f71（已合入 main，無衝突；POLICY auto，無衝突標記）。swe_close.py 第 54 行 SWE_TICKET_RE 第一組改非貪婪 `^(.+?)-((?:rel-)?swe-[A-Za-z0-9]+)\.md$`：`D-180-backport-v0.10.0-rel-swe-20262296.md` → `rel-swe-20262296`（label 段只允許英數，Task ID 含 `swe-` 字樣的檔名不受影響）。新增 test_owner_of_rel_swe、test_reassigned_to_rel_swe_defers（最近 prompt 指向未完成的 rel-swe 派工單 → 延後、不關），舊程式 FAILED (failures=2)；test_swe_close 18、test_pr_policy OK；bash_lint、module_lint、doc-refs 334 OK。

**Done（coordinator 2026-12-24 08:51:39）：** 第 3 輪修正 head f6b767f71 review PASS（PR APPROVED #743），等推進器推 platform 以 pr-merge.sh 合併；本單修正責任結束，合入後的重新載入記在 PUMP-close-reused-swe 單。
