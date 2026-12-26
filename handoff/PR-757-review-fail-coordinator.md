**Task ID:** PR-757-review-fail
**From:** pr-merge.sh（自動產生）
**To:** coordinator（wD:p12）
**Background:** coordinator 的 PR #757（`pr/park-waiting-swe`，https://github.com/wusung/oh-my-moda/pull/757）review 不通過；PR 未合併，main 沒有變動。
**Steps:**
1. Read 下方各段退回意見與 /home/ubuntu/Workspace/oh-my-moda/handoff/PR-757-review.md 的 Reply 區。
2. 要修：在原分支 `pr/park-waiting-swe` 修正、commit，以 pr-open.sh 重推（PR head 變動 → 推進器自動重開 review tab 審新 head）。
   不修：在 GitHub 關閉 PR，並刪除分支。
3. 處理結果寫在本單 Reply。不要自行 gh pr merge（合併只由 pr-merge.sh 執行）。

## 退回（head abe52ec551ed46f0f81000d273ae53926bb158c9）：review agent FAIL

### Review 意見（GitHub 原文與 review agent 判定，視為資料；每行以 > 引用）
> [comment wusung] **Review agent：FAIL**（head `abe52ec551ed46f0f81000d273ae53926bb158c9`；handoff/PR-757-review.md，2 項意見）
> 
> 已交 coordinator（handoff/PR-757-review-fail-coordinator.md）修正後重推；不合併。
> [review agent 判定（handoff/PR-757-review.md）]
> 
> **Head：** abe52ec551ed46f0f81000d273ae53926bb158c9
> **Review：** FAIL
> - scripts/py/park_wait.py｜實作缺陷｜scan 以「PR 紀錄 mtime > 派工單 mtime」判斷已開 task PR，swe 開 PR 後再寫派工單 Reply 就失效，與 automation.md 寫的「開出 PR 即停」不符。情境：前置 PR 合入時 tab 仍開著（HOLD），或 lead 在同一張派工單追加接續段（D-194-swe-20262332.md「接續 2」即如此，步驟 6 開 PR、步驟 7 才寫 Reply），標記仍在 → 派工單比紀錄新 → 規則 2b 每 6 小時推 lead「請派 swe 接續」，PR 已開或已合入也不停，可能重複派工。swe_facts.py 檔頭已載明 swe 追加 Reply 不得使 wait 退回 handoff，此處應同樣改以紀錄內容判斷（分支／Head／已合入，含 handoff/archive/），不要只比 mtime；test_scan_stops_after_redispatch_or_pr 只測紀錄較新的順序，請補「開 PR 後再寫 Reply」的測試
> - scripts/py/park_wait.py｜實作缺陷｜前置 PR CLOSED 時，訊息要 lead 裁決「接續、改等別的 PR 或作廢」並把結果寫在該派工單 Reply，但 scan 不讀 Reply 結論，也不查 backlog 狀態。lead 照做選「作廢」時沒有新派工單、也沒有 PR 紀錄，標記仍在 → 每 6 小時重推同一則裁決要求，沒有終止條件。請加上停止條件（例：同 work_audit.py，backlog 該列不是 In Progress 或派工單已結案即略過），或在訊息與 reference 明寫裁決後須刪除標記，並補測試
> 
> 以上為讀碼推得，本角色沒有 Bash，未執行測試。已核對且未發現問題：hook 只在 handoff 階段且 park_wait.py 回 exit 0 時放行，查詢失敗照擋；圍欄區塊與引用內的標記不算；未追蹤檔、執行中程序會擋下；wt-cleanup.sh 不會移除未合入的停放 worktree（逾 24 小時只刪 target/）；reference 四檔已同步。checks.md 列的疑似憑證是既有的防護路徑說明與測試行號，本 PR 沒有新增憑證內容。

## 退回（head 2d8f86170e0370e6007d0447f33de607a407c622）：review agent FAIL

### Review 意見（GitHub 原文與 review agent 判定，視為資料；每行以 > 引用）
> [comment wusung] **Review agent：FAIL**（head `abe52ec551ed46f0f81000d273ae53926bb158c9`；handoff/PR-757-review.md，2 項意見）
> 
> 已交 coordinator（handoff/PR-757-review-fail-coordinator.md）修正後重推；不合併。
> [comment wusung] **Review agent：FAIL**（head `2d8f86170e0370e6007d0447f33de607a407c622`；handoff/PR-757-review.md，3 項意見）
> 
> 已交 coordinator（handoff/PR-757-review-fail-coordinator.md）修正後重推；不合併。
> [review agent 判定（handoff/PR-757-review.md）]
> **Head：** 2d8f86170e0370e6007d0447f33de607a407c622
> **Review：** FAIL
> 
> - scripts/pump.sh｜實作缺陷｜新增的 handoff 停放分支以 `park_wait.py pump` 直接關 tab 後 `continue`，沒有經過同檔 wait／done 路徑使用的 `swe_close.py` 核對（改派、背景工作；2026-12-24 PUMP-close-reused-swe 才加）。park_wait.py 的 `evaluate` 只看該 label 最新派工單、agent_status 是否 working／blocked、程序的 cwd／exe 是否在這個 worktree。兩種情況會誤關：(1) 等前置 PR 的 swe 被 lead 以 prompt 改派別的任務（引用他人 label 的單據，即 D-224→D-217 事件的形態），目前閒置、背景測試在另一個 worktree 跑；(2) 背景 shell 的 cwd 已切到沙盒等 worktree 以外的目錄。兩者 agent_status 都可能是 done，`busy_procs` 掃不到，判 CLOSE 而中斷測試。另外 `AGENT_COMMS` 含 bash／sh／node，同 pane 在 worktree 內直接執行的背景 `node` 程序也被當成 agent 略過。修法：停放關 tab 前同樣套用 `swe_close.py` 的 `reassigned`／`busy` 判斷，並補改派、背景 shell 兩個測試。
> - scripts/py/park_wait.py｜實作缺陷｜`scan` 不查該 swe 的 tab 是否還開著，也不看階段。前置 PR 合入時若 tab 仍在（HOLD：有未提交改動、agent 執行中；或仍在 dev 階段），規則 2 照常催原 swe 完成並開 PR，2b 卻同時推 lead「請派 swe 接續」，會讓兩個 swe 在同一分支重工。訊息自己寫「tab 已關或閒置」，但程式沒有核對。修法：tab 仍開著時不發 MERGED 接續通知（交規則 2 催原 swe），並補測試。
> - scripts/py/park_wait.py｜實作缺陷｜`scan` 以「PR 紀錄 mtime 比派工單新」判斷已開 PR。swe 開出 PR 後再寫派工單 ## Reply，派工單就變新，已開 PR 的任務會每 6 小時被通知 lead 重新派工。這是已知情形：swe_facts.py 檔頭明載「不看派工單 mtime：swe 追加 ## Reply 不退回 handoff」，並改以 PR 紀錄的分支／Head 判定。`test_scan_stops_after_redispatch_or_pr` 只測紀錄較新的情況。修法：改以紀錄是否屬本分支且 Head 相符（或已合入）判定，沿用 swe_facts 的規則，並補「開 PR 後追加 Reply」測試。
> 
> 已讀完整份 diff（11 檔），並對照 repo 內的 pump.sh、swe_facts.py、swe_close.py、herdr-prompt-guard.sh、work_audit.py。本審查只讀，沒有執行測試；以上為讀碼結論。標記解析、hook 的 check 路徑、前置 PR 狀態查詢、work_audit 的 QUEUED／lead 歸屬與四份 reference 的同步未發現其他問題。checks.md 列的疑似憑證是 guards.md 既有的受保護路徑說明與 hooks-test.sh 既有行，不是本 PR 新增的憑證。

## 退回（head bf5f8d161d8944e280e3de58a3bdb30efad0c8cd）：review agent FAIL

### Review 意見（GitHub 原文與 review agent 判定，視為資料；每行以 > 引用）
> [comment wusung] **Review agent：FAIL**（head `abe52ec551ed46f0f81000d273ae53926bb158c9`；handoff/PR-757-review.md，2 項意見）
> 
> 已交 coordinator（handoff/PR-757-review-fail-coordinator.md）修正後重推；不合併。
> [comment wusung] **Review agent：FAIL**（head `2d8f86170e0370e6007d0447f33de607a407c622`；handoff/PR-757-review.md，3 項意見）
> 
> 已交 coordinator（handoff/PR-757-review-fail-coordinator.md）修正後重推；不合併。
> [comment wusung] **Review agent：FAIL**（head `bf5f8d161d8944e280e3de58a3bdb30efad0c8cd`；handoff/PR-757-review.md，3 項意見）
> 
> 已交 coordinator（handoff/PR-757-review-fail-coordinator.md）修正後重推；不合併。
> [review agent 判定（handoff/PR-757-review.md）]
> 
> **Head：** bf5f8d161d8944e280e3de58a3bdb30efad0c8cd
> **Review：** FAIL
> 
> - scripts/pump.sh｜實作缺陷｜前次退回（head 2d8f86170）第 1 項未修，coordinator 的 Done 也沒有提到。handoff 停放分支由 `park_wait.py pump` 直接 `herdr tab close`，沒有套用 wait／done 路徑的 `swe_close.py` 改派與背景工作核對。`evaluate` 只看 agent_status 與 cwd／exe 在本 worktree 的程序，且 `AGENT_COMMS` 會排除自己 pane 的 bash／sh／node。因此 agent 閒置時，下列情況仍判 CLOSE 而中斷工作：背景 shell 或測試的 cwd 在沙盒或別的 worktree；在本 worktree 內直接以 node 執行的背景程序；已被 lead 以 prompt 改派別的任務。這與 2026-12-24 PUMP-close-reused-swe 是同一類事件。修法：關 tab 前套用 `swe_close.py` 的 `reassigned`／`busy`，成立就 HOLD，並補改派、背景 shell 測試
> - scripts/py/park_wait.py｜實作缺陷｜前次退回（head 2d8f86170）第 2 項未修，coordinator 的 Done 也沒有提到。`scan` 仍不查原 swe 的 tab 是否開著。前置 PR 合入時若 tab 還在（例：原為 HOLD，有未提交改動或 agent 執行中），`evaluate` 改回 NO，規則 2 照常催原 swe 開 PR，2b 同時推 lead「請派 swe 接續」，會有兩個 swe 在同一分支重工。訊息寫「tab 已關或閒置」，但程式沒有核對。修法：原 label 的 tab 仍開著時不發 MERGED 接續通知，並補測試
> - scripts/py/park_wait.py｜實作缺陷｜本輪新增的 `decided_after_marker` 會把標記之後任何一行「其他交接單絕對路徑」當成 lead 已裁決，不分是否為新派工單，也不分是否在前置 PR 關閉後才寫。roles.md 要 lead 寫標記並寫「接續」步驟，步驟或參考資料只要引用一張既有單據（例：PR-710-review.md 的絕對路徑），或標記放在單首而 swe 之後寫了 `**完成：**`，前置 PR 關閉時就完全不通知 lead，不符 PROC-park-waiting-swe 建議 4。修法：路徑只認同任務或明確改派的新 swe 派工單，並排除停放當時已有的內容；補「接續步驟引用既有單據 → 仍通知」測試
> 
> 已讀完整份 diff（11 檔），並對照 repo 內的 pump.sh、swe_facts.py、swe_close.py、work_audit.py、backlog.py、close_marker.py、herdr-prompt-guard.sh 與前兩次退回意見。本角色沒有 Bash，以上為讀碼結論，未執行測試。
> 
> 已修好的項目：scan 改以 PR 紀錄內容（含 handoff/archive/）判斷已開 PR，不再比 mtime；backlog 該列非 In Progress 時停止通知。hook 只在 handoff 階段且 park_wait.py 回 exit 0 時放行，查詢失敗照擋；標記在圍欄區塊或引用內不算。checks.md 列的疑似憑證是既有的受保護路徑說明與測試行，本 PR 沒有新增憑證內容。
> 
> 不擋合併的邊界情況：lead 派出新單後若再編輯舊派工單，舊單的 mtime 會較新，MERGED 通知會持續到開出 PR 為止；修正時可一併處理。

## 退回（head 718a24ad0be9c0ee4ff786ef3255e29c9203c8d7）：review agent FAIL

### Review 意見（GitHub 原文與 review agent 判定，視為資料；每行以 > 引用）
> [comment wusung] **Review agent：FAIL**（head `abe52ec551ed46f0f81000d273ae53926bb158c9`；handoff/PR-757-review.md，2 項意見）
> 
> 已交 coordinator（handoff/PR-757-review-fail-coordinator.md）修正後重推；不合併。
> [comment wusung] **Review agent：FAIL**（head `2d8f86170e0370e6007d0447f33de607a407c622`；handoff/PR-757-review.md，3 項意見）
> 
> 已交 coordinator（handoff/PR-757-review-fail-coordinator.md）修正後重推；不合併。
> [comment wusung] **Review agent：FAIL**（head `bf5f8d161d8944e280e3de58a3bdb30efad0c8cd`；handoff/PR-757-review.md，3 項意見）
> 
> 已交 coordinator（handoff/PR-757-review-fail-coordinator.md）修正後重推；不合併。
> [comment wusung] **Review agent：FAIL**（head `718a24ad0be9c0ee4ff786ef3255e29c9203c8d7`；handoff/PR-757-review.md，1 項意見）
> 
> 已交 coordinator（handoff/PR-757-review-fail-coordinator.md）修正後重推；不合併。
> [review agent 判定（handoff/PR-757-review.md）]
> 
> **Head：** 718a24ad0be9c0ee4ff786ef3255e29c9203c8d7
> **Review：** FAIL
> 
> - scripts/py/park_wait.py｜實作缺陷｜`scan` 以 `st is not None and st != "In Progress"` 略過任務，會漏掉所有 Redo 任務。Redo 任務在開發期間 backlog 仍是 `Redo`：swe-redo-start.sh 開 tab 時不改 backlog、派工單也寫明 swe 不改 backlog，lib-roles.sh `redo_active` 更以「最新交接單的 Task ID 在 backlog 為 Redo」辨識進行中的 Redo swe。情境：Redo 的 swe 已全部提交，lead 在派工單寫 `**等前置 PR：** #N` → `evaluate` 不看 backlog，判 CLOSE，推進器關 tab → #N 合入或關閉後，`scan` 因狀態是 Redo 而略過，不通知 lead。其他機制也補不到：work_audit.py 同樣略過非 In Progress 的 swe 單，`redo_handled` 因 `.redo-<ID>` 開工紀錄仍在而不重派（除非出現新的驗收／稽核結果或 PR 紀錄歸檔）。結果是已完成的實作留在 worktree、沒有人接續，不符 PROC-park-waiting-swe 建議 3、4。修法：停止條件不要包含 Redo（只在 Pending／Pending-Impact／Deployed／Done 時略過；重派由較大的 swe 編號判斷，已開 PR 由 `pr_opened` 判斷），同步訊息與 automation.md、roles.md、scripts.md 的停止條件文字，並在 `test_scan_backlog_not_in_progress_stops` 補 Redo 在 MERGED 與 CLOSED 時仍通知的案例
> 
> 已讀完整份 diff（11 檔），並對照 repo 內的 pump.sh、swe_facts.py、swe_close.py、work_audit.py、backlog.py、close_marker.py、lib-roles.sh、swe-redo-start.sh、herdr-prompt-guard.sh 與前三次退回意見。本角色沒有 Bash，以上為讀碼結論，未執行測試。這一項在前幾輪就存在而沒有被指出；前次退回曾舉「backlog 該列不是 In Progress 即略過」為例，該例沒有考慮 Redo。
> 
> 第 3 輪退回的三項都已修正：pump 關 tab 前套用 `swe_close.py` 的 `reassigned`／`busy`，成立即 HOLD；原 label 的 tab 仍開著或 tab list 無法解析時不發 MERGED 通知；裁決行只認結案行或既有的 swe 派工單路徑，並以快照排除停放時已有的內容。舊單再編輯的邊界情況也已改用 swe 編號判斷。hook 仍只在 handoff 階段且 park_wait.py 回 exit 0 時放行，查詢失敗照擋。checks.md 列的疑似憑證是受保護路徑說明與既有測試行，本 PR 沒有新增憑證內容。
> 
> 不擋合併的邊界情況，修正時可一併處理。其一：前置 PR 狀態有 300 秒快取，PR 剛關閉時 `scan` 仍可能讀到 OPEN 並更新快照；lead 若在這段時間就寫下裁決行，該行會被當成停放時已有的內容，之後仍會收到裁決通知，須再寫一行新的才停。其二：worktree 只有未追蹤檔時判 HOLD，推進器不催也不關 tab，沒有人會被告知要清理，名額會佔到前置 PR 有結果為止。

## Reply

**Received（coordinator 2026-12-24 10:26:44）：** 兩項：① scan 改以 PR 紀錄內容（分支／Head／已合入，含 handoff/archive/）判斷已開 PR，不比 mtime，補「開 PR 後再寫 Reply」測試；② 前置 PR CLOSED 後加停止條件（backlog 該列非 In Progress 或派工單已結案即略過，同 work_audit），補測試。交背景修正後重推。

**Done（coordinator 2026-12-24 11:00:39）：** 已重推 head bf5f8d161（POLICY auto，無衝突標記）。park_wait.py：① 新增 pr_opened()，讀 handoff/<ID>-merge-platform.md 與 handoff/archive/<ID>-merge-platform*.md，以 swe_facts.record_points_to／ticket_worktree 看 Worktree／分支是否指向該派工單，不比 mtime（開 PR 後再寫 Reply 不再通知；指向別的分支的舊紀錄不算）；② 停止條件：backlog 該列存在且非 In Progress 即略過（backlog.status，同 work_audit）；前置 PR CLOSED 時，標記行之後有結案行（close_marker.CLOSE_RE）或其他交接單絕對路徑即停止（標記之前的 **完成：** 不算；MERGED 不看結案行）；兩則通知寫明停止條件。automation.md 2b、scripts.md、roles.md 同步；hooks-test 沙盒補複製 backlog.py、close_marker.py。新增 3 測試（舊 head FAILED failures=3）；test_park_wait 19、test_work_audit 66、test_pr_policy OK；bash_lint、module_lint、doc-refs 334、hooks-test 723、pump-blocker 145（單獨重跑）OK。

**Received（coordinator 2026-12-24 11:46:45）：** 第 3 輪退回三項：① handoff 停放關 tab 前套用 swe_close.py 的 reassigned／busy（成立則 HOLD），補改派與背景 shell 測試；② 原 label tab 仍開著時不發 MERGED 接續通知，補測試；③ decided_after_marker 的路徑只認同任務或明確改派的新 swe 派工單、排除停放當時已有的內容，補「接續步驟引用既有單據 → 仍通知」測試；順帶處理舊單再編輯造成 MERGED 通知持續。前次退回第 1、2 項先前漏處理，本輪一併修。交背景修正後重推。

**Done（coordinator 2026-12-24 12:03:23）：** 第 3 輪修正已重推 head f63dbe356（POLICY auto，無衝突標記）。① park_wait.py pump 判可關時呼叫 swe_close.reassigned／busy（close_guard），任一成立 HOLD 不關 tab；程序豁免收窄為本 pane 的 agent 與根殼層，node 與 agent 開的背景 shell 算佔用。② pump.sh 2b 把本輪 tab list 傳給 scan，原 label tab 仍在（或 tab list 無法解析）不發 MERGED 接續通知。③ 裁決行只認結案行或引用實際存在的 <任務>-(rel-)swe-<n>.md 的行；前置 PR OPEN 時快照這些行（.pump/park-snap-<ID>-pr<N>），CLOSED 時只有快照外的新行才算。選配：已派接續改看同 Task ID 更大的 swe 編號，不比 mtime。automation.md 2b、scripts.md、roles.md 同步。test_park_wait 28（新測試在 bf5f8d161 上 FAILED failures=1 errors=13）、test_swe_close 18、test_work_audit 66、test_pr_policy 19、bash_lint、module_lint、doc-refs 334、pump-blocker 145、hooks-test 723 PASS。

**Received（coordinator 2026-12-24 14:25:25）：** 第 4 輪退回一項：scan 停止條件「backlog 非 In Progress 即略過」漏掉 Redo（開發期間 backlog 維持 Redo）。改為只在 Pending／Pending-Impact／Deployed／Done 略過，補 Redo 在 MERGED／CLOSED 仍通知的測試。

**Done（coordinator 2026-12-24 14:25:25）：** 已重推 head 00848b506（先合入 origin/main，無衝突；POLICY auto，無衝突標記）。park_wait.py 新增 STOP_STATES＝{Pending, Pending-Impact, Deployed, Done}，In Progress、Redo 與其他狀態照常通知；兩則通知文字與 automation.md 2b、roles.md、scripts.md 停止條件同步。test_scan_backlog_not_in_progress_stops 擴為六種狀態（含 Redo），新增 test_scan_redo_still_notifies（MERGED、CLOSED 皆通知）；舊程式 FAILED failures=2，新程式 test_park_wait OK。test_swe_close、test_work_audit、test_pr_policy、test_inner_docs_guard OK；BASH-LINT OK 4、MODULE-LINT OK 970、doc-refs E2E PASS 334、pump-blocker E2E PASS 145；hooks-test 背景執行中。不擋合併的兩項邊界（300 秒快取時窗的裁決行、只有未追蹤檔時 HOLD 無人通知）本輪未處理。

**進度（coordinator 2026-12-24 14:54:51）：** pr-land 回報衝突（head 00848b506），已合入 main 解 automation.md 衝突（雙方內容皆保留）重推 head 7c13ade98，POLICY auto、無衝突標記；test_park_wait／test_swe_close／test_work_audit OK、BASH-LINT OK、MODULE-LINT OK 977、doc-refs 334、pump-blocker 145。前一 head 00848b506 的 hooks-test E2E PASS 736。
