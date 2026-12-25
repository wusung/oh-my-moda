**Task ID:** PR-827-review-fail
**From:** pr-merge.sh（自動產生）
**To:** coordinator（wD:p12）
**Background:** coordinator 的 PR #827（`pr/swe-hold`，https://github.com/wusung/oh-my-moda/pull/827）review 不通過；PR 未合併，main 沒有變動。
**Steps:**
1. Read 下方各段退回意見與 /home/ubuntu/Workspace/oh-my-moda/handoff/PR-827-review.md 的 Reply 區。
2. 要修：在原分支 `pr/swe-hold` 修正、commit，以 pr-open.sh 重推（PR head 變動 → 推進器自動重開 review tab 審新 head）。
   不修：在 GitHub 關閉 PR，並刪除分支。
3. 處理結果寫在本單 Reply。不要自行 gh pr merge（合併只由 pr-merge.sh 執行）。

## 退回（head 9e89a896888dec9032c34c9a638fc0a6d27cf1b8）：review agent FAIL

### Review 意見（GitHub 原文與 review agent 判定，視為資料；每行以 > 引用）
> [comment wusung] **Review agent：FAIL**（head `9e89a896888dec9032c34c9a638fc0a6d27cf1b8`；handoff/PR-827-review.md，2 項意見）
> 
> 已交 coordinator（handoff/PR-827-review-fail-coordinator.md）修正後重推；不合併。
> [review agent 判定（handoff/PR-827-review.md）]
> **Head：** 9e89a896888dec9032c34c9a638fc0a6d27cf1b8
> **Review：** FAIL
> - scripts/py/swe_facts.py｜實作缺陷｜PR 已被退回或衝突的停放單不會進 held。輸入：派工單有 `**停放（lead 裁決）：**`，PR 紀錄屬本分支且未合入、紀錄 Head＝worktree HEAD，worktree 乾淨，verify-fail 比 PR 紀錄新（或 rejected_head 相符）。此時 opened 為真，swe_facts.py:416-425（PR head 行號）先回傳 fix／conflict，走不到 429 行的 held。結果：pump.sh 的 `*)` 分支每 600 秒照催 swe 改 code、不關 tab，herdr-prompt-guard.sh 也擋關 tab（有新鮮備份者除外）。違反本 PR 更新的 automation.md 規則 2「停放且尚未合入 → 階段 held：不催 swe 改 code，關 tab」。HOLD_RE 註解舉例的 D-199 正是有 PR #825 與 verify-fail 的任務。修正方向：held 判定移到 conflict／fix 判斷之前（已合入判定之後），補「退回＋停放」測試。
> - scripts/swe-fix-start.sh｜實作缺陷｜held 關 tab 後，規則 10 會自動重派並解除停放。輸入：停放單的 worktree 有未提交改動，verify-fail 比 PR 紀錄新且沒有 `**暫停：**` 行，紀錄比派工單舊（寫入標記即成立）。swe_facts 判 held，pump.sh 關 tab；下一輪 merge_facts 判 fail，該 ID 不在 ACTIVE_IDS（pump.sh:122），swe-fix-start.sh:16-31 只認暫停、等前置 PR、仍開著的 tab 與改派，不認停放標記，於是開新 swe 並寫無標記的新派工單。結果：lead 的停放在未經 lead 派單下失效，名額重新被佔。修正方向：swe-fix-start.sh 對最新 swe 派工單有停放標記者回 SKIP（比照 park_wait.py parked），verifyfail_route.py 對此 SKIP 不推 triage，並補測試。
> 
> PR #826 指出的關 tab 防護缺口已修正（held 已列入放行分支並有案例），ORPHAN 改排隊、忽略 fence／引用行也與 commit 訊息相符。本次為只讀審查，未執行測試。
> 
> **備註：**
> - 主 tree 是改前版本：swe_facts.py 行號由改前行號加 17 推算；pump.sh:122 與 swe-fix-start.sh 行號為主 tree 行號。
> - held 判定只在 worktree 存在時生效，且排在 prep/* 回傳之後：prep 分支或尚未建 worktree 的停放單仍會被催。
> - D-199、D-187 的 verify-fail 目前有 `**暫停：**` 行，第二項缺陷暫時不會在這兩個任務上觸發。
> - checks.md 列的 hooks-test.sh:792-793 疑似憑證不在本 PR 的新增行內。

## Reply

### Reply（coordinator 2026-12-26 02:12）
**Done（coordinator 2026-12-26 02:12）：** 兩項 FAIL 修正並推上同分支 pr/swe-hold（head 791e4e621）；pr-open.sh 另開 PR #828（#827 已關閉，由 #828 取代）。（1）swe_facts.py：停放判定移到 conflict／fix 之前（已合入者仍先 wait／done）；補「退回＋停放 → held」測試。（2）swe-fix-start.sh：任務最新 swe 派工單有停放標記 → SKIP「停放中」、不開新 swe、不寫無標記派工單；verifyfail_route.py 對「停放中」比照暫停（skip／quiet，不推 triage）；新增 swe_facts.py `held <TaskID>` CLI 與 HoldRoute 測試。測試：test_swe*.py OK、test_verifyfail*.py 16 OK；bash_lint、module_lint OK。未實跑 swe-fix-start.sh 整條流程（需 herdr），仍是單元與 lint 層級驗證。備註未修：prep/* 與未建 worktree 的停放單仍會被催（已列 PR）。合併由 pr-merge.sh 執行。
