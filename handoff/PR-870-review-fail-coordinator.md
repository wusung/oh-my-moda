**Task ID:** PR-870-review-fail
**From:** pr-merge.sh（自動產生）
**To:** coordinator（wD:p12）
**Background:** coordinator 的 PR #870（`pr/ommd-live-2`，https://github.com/wusung/oh-my-moda/pull/870）review 不通過；PR 未合併，main 沒有變動。
**Steps:**
1. Read 下方各段退回意見與 /home/ubuntu/Workspace/oh-my-moda/handoff/PR-870-review.md 的 Reply 區。
2. 要修：在原分支 `pr/ommd-live-2` 修正、commit，以 pr-open.sh 重推（PR head 變動 → 推進器自動重開 review tab 審新 head）。
   不修：在 GitHub 關閉 PR，並刪除分支。
3. 處理結果寫在本單 Reply。不要自行 gh pr merge（合併只由 pr-merge.sh 執行）。

## 退回（head 6179af3ead45f3e2045b3e383ff7fb220398ec93）：review agent FAIL

### Review 意見（GitHub 原文與 review agent 判定，視為資料；每行以 > 引用）
> [comment wusung] **Review agent：FAIL**（head `6179af3ead45f3e2045b3e383ff7fb220398ec93`；handoff/PR-870-review.md，1 項意見）
> 
> 已交 coordinator（handoff/PR-870-review-fail-coordinator.md）修正後重推；不合併。
> [review agent 判定（handoff/PR-870-review.md）]
> 
> **Head：** 6179af3ead45f3e2045b3e383ff7fb220398ec93
> **Review：** FAIL
> - scripts/swe-ommd-reload.sh｜實作缺陷｜正式任務已開 task PR 時換版誤判為 mismatch、不提示繼續原任務：session task 為 <TaskID>-swe-<n>，且存在 handoff/<TaskID>-swe-<n>-merge-platform.md（已開 task PR）時，swe_facts 輸出 id=<TaskID>-swe-<n>；第 479 行 `${id%-swe-ommd}` 不去掉 -swe-<n> 尾綴，與 $SESS_ID（<TaskID>）永遠不等，故 stage=mismatch，不發「從中斷處繼續原任務」提示，違反 roles.md「換版以同一 session id 重啟並提示從中斷處繼續」。應改為 `${id%-swe-*}`，與 $SESS_ID=${SESS_TASK%-swe-*} 對稱。
> 
> 其餘審查：三則 commit 訊息宣稱的目的皆達成（閒置 2 分鐘由 pump.sh 背景呼叫 swe_ommd_dispatch.py auto；監控 pane 只監控與回饋、不派工／換版；OMMD_LIVE_ENV 放寬 Bash 逾時 1800 秒與 500 步；start/reload/ensure 啟動命令已更新；start.sh worktree 驗收放寬至 <TaskID>-swe-<n> 正式任務；swe_facts.py 認正式任務單名 <TaskID>-swe-<n>.md；測試已配套新增/更新）。未繞過防護、無憑證外洩、無衝突標記、reference 檔（SKILL.md／roles.md／scripts.md）已同步更新。
> 
> **備註：**
> - scripts/py/swe_ommd_dispatch.py 第 181 行註解「試跑或沒有任務 → 直接派下一張」與代碼 `re.search(r"-swe-\d+$", task)` 語義相反（正式任務才進階段判定，試跑與無任務才直接 next），僅為註解文字問題，不影響執行。
> - scripts/py/swe_ommd_dispatch.py dispatch() 中 swe-ommd-start.sh 啟動失敗時，已建 worktree 與 handoff/<TaskID>-swe-<n>.md 會殘留，需人工清理，不會自動退回。

## Reply

### chat（coordinator）處理，2026-12-27
- 換版誤判 mismatch：成立，`swe-ommd-reload.sh` 改為 `${id%-swe-*}`，補測試（未修正時該測試失敗）。
- 備註兩點也處理：註解改正；啟動失敗會收回剛建的 worktree、分支與交接單，補測試。
- 另補：`work_audit.py` 認得 swe-ommd 正在做的正式任務，不再報 ORPHAN。

**Done：** 已修正並重推 PR #870。
