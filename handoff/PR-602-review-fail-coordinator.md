**Task ID:** PR-602-review-fail
**From:** pr-merge.sh（自動產生）
**To:** coordinator（wD:p12）
**Background:** coordinator 的 PR #602（`pr/swe-facts-teardown`，https://github.com/wusung/oh-my-moda/pull/602）review 不通過；PR 未合併，main 沒有變動。
**Steps:**
1. Read 下方各段退回意見與 /home/ubuntu/Workspace/oh-my-moda/handoff/PR-602-review.md 的 Reply 區。
2. 要修：在原分支 `pr/swe-facts-teardown` 修正、commit，以 pr-open.sh 重推（PR head 變動 → 推進器自動重開 review tab 審新 head）。
   不修：在 GitHub 關閉 PR，並刪除分支。
3. 處理結果寫在本單 Reply。不要自行 gh pr merge（合併只由 pr-merge.sh 執行）。

## 退回（head 886a7473bf96c9c74c8c24344695a04450b0e79f）：review agent FAIL

### Review 意見（GitHub 原文與 review agent 判定，視為資料；每行以 > 引用）
> [comment wusung] **Review agent：FAIL**（head `886a7473bf96c9c74c8c24344695a04450b0e79f`；handoff/PR-602-review.md，2 項意見）
> 
> 已交 coordinator（handoff/PR-602-review-fail-coordinator.md）修正後重推；不合併。
> [review agent 判定（handoff/PR-602-review.md）]
> **Head：** 886a7473bf96c9c74c8c24344695a04450b0e79f
> **Review：** FAIL
> - scripts/py/swe_facts.py｜實作缺陷｜「待拆除」沒有寬限期，會關掉 lead 剛開、派工單還沒寫好的 tab。lifecycle.md §1.2 的開工順序是 worktree add → tab create → pane run moda → 交接單，automation.md 規則 2 也記載「lead 先建 tab 再寫派工單」（1～2 分鐘，因此 unknown 有 SWE_UNKNOWN_GRACE 900 秒）。這段期間 h is None、n==0、工作樹乾淨；任務若曾有合入的 PR（lead 手動重派、同 Task ID 第二張 PR），task_merged 即成立並回 done，pump.sh 規則 2 對 idle 的 done 立即 herdr tab close。改動前同一狀態是 dev，只推一則訊息。註解「有派工單（剛開工…）不走這條」不涵蓋這段空窗。建議：待拆除須持續一段寬限時間（例如以 worktree 建立時間或 pump 計時檔起算，比照 SWE_UNKNOWN_GRACE）才判 done，不可用 HEAD 的 commit 時間起算（那是 main 的 commit 時間）；補「剛建 worktree、無派工單、有舊的已合入 PR → 不關 tab」測試，並同步 reference。
> - scripts/tests/test_swe_facts_teardown.py｜實作缺陷｜test_fresh_unmerged_record_is_dev 與 test_no_ticket_untracked_file_still_dev 結果取決於時鐘，會偶發失敗。兩者寫 PR 紀錄後沒有固定 mtime；無派工單時 ht＝HEAD commit 的整數秒，handed() 以 int(mtime) > ht 判斷，base commit 與寫紀錄之間若跨過整秒，即走「n == 0 and handed()」回 wait，不是預期的 dev。ci.yml 的 Python unittest 步驟會跑本檔，偶發失敗會影響其他 PR。建議：兩個測試都以 os.utime 把紀錄 mtime 固定在 commit 時間之前（同檔 redo 測試已這樣做）。
> 
> 摘要：已讀完整 diff（4 檔，144／3 行），並對照主 tree 的 swe_facts.py、pump.sh 規則 2、swe-redo-start.sh、swe-fix-start.sh。D-067 情境本身（別的 swe 分支已合入、無派工單、0 commit、乾淨）判定正確；兩支自動派工腳本都先寫派工單再開 tab，不受第一項影響，受影響的是 lead 手動派工。reference 兩檔已同步，未見憑證、繞過防護、無關改動或備份檔。以上為靜態審查，未執行測試。
> 非阻擋建議：新條件的 git status 與既有的 rev-list 都沒有檢查結束碼，git 失敗或逾時會被當成「乾淨」「0 commit」；此處結果是關 tab，宜在 git 失敗時不判 done。

## Reply

**Received（coordinator 2026-12-22）：** 修：待拆除加寬限期（比照 SWE_UNKNOWN_GRACE，自 worktree 建立／計時檔起算）、兩個測試固定 mtime、git 失敗不判 done；在原分支 pr/swe-facts-teardown 修正後重推。已派背景修正，PR 開出／重推後寫 Done。

**Done：**（coordinator 2026-12-22）在原分支 `pr/swe-facts-teardown` 修正並重推，新 head 1c2316ade（POLICY auto）：(1) 待拆除須 worktree 建立（`<wt>/.git` mtime）滿 `SWE_TEARDOWN_GRACE`（預設 900 秒）才判 done，寬限內維持 dev，lead 先開 tab 再寫派工單的空窗不會關 tab；(2) 兩個時鐘相依測試以 `os.utime` 固定紀錄 mtime；(3) rev-list／status 失敗或逾時不判 done。新增寬限內 dev、寬限後 done、git 失敗不判 done 三組測試（舊版跑 3 FAIL）。unittest 797 OK、hooks 686（單獨重跑）、smoke 157、pump-blocker 128、doc-refs 333 PASS。等規則 10b-pr 重新 review。
