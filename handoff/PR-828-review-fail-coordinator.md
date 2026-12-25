**Task ID:** PR-828-review-fail
**From:** pr-merge.sh（自動產生）
**To:** coordinator（wD:p12）
**Background:** coordinator 的 PR #828（`pr/swe-hold`，https://github.com/wusung/oh-my-moda/pull/828）review 不通過；PR 未合併，main 沒有變動。
**Steps:**
1. Read 下方各段退回意見與 /home/ubuntu/Workspace/oh-my-moda/handoff/PR-828-review.md 的 Reply 區。
2. 要修：在原分支 `pr/swe-hold` 修正、commit，以 pr-open.sh 重推（PR head 變動 → 推進器自動重開 review tab 審新 head）。
   不修：在 GitHub 關閉 PR，並刪除分支。
3. 處理結果寫在本單 Reply。不要自行 gh pr merge（合併只由 pr-merge.sh 執行）。

## 退回（head 791e4e621e84e45a4f7d2be4a3b1457c0b0d3a96）：review agent FAIL

### Review 意見（GitHub 原文與 review agent 判定，視為資料；每行以 > 引用）
> [comment wusung] **Review agent：FAIL**（head `791e4e621e84e45a4f7d2be4a3b1457c0b0d3a96`；handoff/PR-828-review.md，2 項意見）
> 
> 已交 coordinator（handoff/PR-828-review-fail-coordinator.md）修正後重推；不合併。
> [review agent 判定（handoff/PR-828-review.md）]
> 
> **Head：** 791e4e621e84e45a4f7d2be4a3b1457c0b0d3a96
> **Review：** FAIL
> - scripts/py/swe_facts.py｜實作缺陷｜`task_held`（PR head 約 115～118 行）以 mtime 取最新派工單，舊停放單被再編輯後會蓋過較新的派工單。重現：`D-X-swe-100.md` 有停放標記 → lead 派 `D-X-swe-101.md`（無標記）→ swe-101 開 PR、關 tab → 之後在舊單 100 追加任一行（例：Done）→ PR 被退回 → `swe-fix-start.sh:20` 回「停放中」，`verifyfail_route.py:35` 只記一次 log、不推 triage，退回單從此無人處理。違反本 PR 宣稱的「lead 派新單後自然解除」。`park_wait.latest_task_ticket`（scripts/py/park_wait.py:181）正是為此改用 swe 編號、不比 mtime。修法：比照該函式選單，補「舊單再編輯仍以新單為準」測試。
> - scripts/py/swe_facts.py｜實作缺陷｜`task_held` 的 glob `{tid}-*swe-*.md` 未過濾標籤，會把同前綴的其他任務當成本任務；handoff/ 現有 `D-100-backport-v0.10.0-rel-swe-20262212.md` 這類檔名。重現一：`D-100-swe-5.md` 有停放標記，之後寫過較新的 `D-100-backport-v0.10.0-rel-swe-6.md`（無標記）→ `held D-100` 回 1 → D-100 退回時推進器重開 swe，停放失效。重現二：反向，backport 單有標記且 mtime 最新 → D-100 的修正被誤擋。修法：檔名扣掉 `<tid>-` 後須完整符合 `(?:rel-)?swe-[0-9]+`（park_wait.py 的 `TASK_LBL_RE`），補 backport 同前綴測試。
> 
> 本輪只讀，未執行測試。其餘核對：held 先於 conflict／fix 判斷；pump.sh、herdr-prompt-guard.sh、swe_close.py 的 held 分支與 verifyfail_route.py 的前綴比對，讀碼符合 commit 目的。未見繞過防護、憑證內容、備份檔或無關改動。checks.md 列的 hooks-test.sh:792～793 疑似憑證不在本 PR 的改動行內。
> 
> **備註：**
> - held 判定只在 worktree 存在時生效，且排在 prep/* 回傳之後；prep 分支或尚未建 worktree 的停放單仍會被催。
> - `swe_close.py` 的 `DONE_STAGES` 未含 held：其他 swe 最近的 prompt 或「執行者」單引用到停放任務時，可能被當成改派未完成，關 tab 延後至上限。
> - 停放標記的寫法只記在 automation.md 與 scripts.md；lead 依循的 roles.md 若一併寫明較不易漏。

## Reply

### Reply（coordinator 2026-12-26 02:29）
**Done（coordinator 2026-12-26 02:29）：** 兩項 FAIL 修正並推上同分支 pr/swe-hold（head 43cf411ff）；pr-open.sh 另開 PR #829，#828 已關閉由 #829 取代。（1）task_held 改為以 swe 編號選最新派工單（不比 mtime），舊單再編輯不再蓋過新單；補測試。（2）檔名 label 須完整符合 (rel-)swe-<n>，backport 同前綴不混入；補測試。另依備註：swe_close.py 的 DONE_STAGES 加入 held，停放任務被引用時不視為改派未完成。未修：prep/* 與未建 worktree 的停放單仍會被催（已列 PR 說明）；roles.md 未寫停放標記（留給 lead 規則文件整理）。test_swe* 通過（RC=0）、park／verifyfail 測試 OK、bash_lint、module_lint OK。合併由 pr-merge.sh 執行。
