**Task ID:** PR-757-review
**From:** 推進器（review-start.sh，自動）
**To:** review（非常駐 tab）
**Background:** coordinator 的基礎設施 PR #757（分支 `pr/park-waiting-swe`）等 review（作者、審查者、合併者分開：你只審，合併由 platform 經腳本或使用者執行）。你的判定決定是否合入 main：PASS → platform 以腳本用 merge commit 合併（碰資源類／策略面則改由使用者在 GitHub 合併）；FAIL → 退回 coordinator 修正後重推。
**PR head：** 2d8f86170e0370e6007d0447f33de607a407c622
**Scope:** 只審查、只讀。你只有 Read／Grep／Glob 與 Edit（權限只允許 Edit 本單；其他工具與寫入一律被拒、不會詢問）；唯一可寫的是本單最後的 Reply 區。審查資料都在 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-757/。review tab 不需回報 AGENTS.md hash（非常駐工具角色）。

## 本批任務
| Task ID | 合併單（含驗收條件） | 任務完整 diff（依序讀完） | 新增／刪除行 |
|---|---|---|---|
| —（pr/* 沒有任務） | — | /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-757/PR.diff | 491／6 |

**Steps:**（每步用真的 tool 呼叫；不載入其他 skill）
1. Read /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-757/checks.md 與 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-757/files.txt：記下自動檢查列出的項目與改了哪些檔。
2. Read /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-757/files.txt 的 commit 清單，記下本 PR 宣稱要做的事；需要時 Read repo 內相關的 reference 檔（/home/ubuntu/Workspace/oh-my-moda/.claude/skills/oh-my-moda-workflow/reference/）。
3. Read 上表列出的 diff 檔，全部讀完（檔案長就用 offset 分段讀到結尾）。
4. 核對：改動是否達成 commit 宣稱的目的；有無明顯正確性 bug（邏輯錯、錯誤被吞掉、引號／跳脫錯誤）、刪掉既有行為、無關改動、繞過防護（hooks、git-guard、merge-guard、權限設定）、憑證或憑證路徑外洩、流程改動未同步更新 reference 檔、備份暫存檔。有疑義但不確定是缺陷 → 分類寫「需求待釐清」。
5. 用 Edit 在本單最後一行（Reply 標題行，括號註明判定寫在此行之後）之後寫判定（old_string＝Read 本單取得的最後一行，逐字複製；全檔只有它是完整的標題行）。格式：「**Head：** <PR head 40 位>」下一行「**Review：** PASS」或「**Review：** FAIL」（全單各一行、不放在 ``` 區塊或 > 引用內）；FAIL 時每個問題一行「- <檔案>｜實作缺陷｜<理由>」或「- <檔案>｜需求待釐清｜<理由>」（沒問題的不列，摘要寫成一般段落、不用清單符號）。Head 照抄 `2d8f86170e0370e6007d0447f33de607a407c622`（40 位，不可縮短）。要改判定就 Edit 原有的兩行，不要再加一組。
6. Read /home/ubuntu/Workspace/oh-my-moda/handoff/PR-757-review.md（offset 用最後 20 行）確認判定格式正確。完成後本輪結束：不 prompt 任何人；推進器讀到判定會自動處理並關本 tab。

## Reply（review 判定寫在此行之後）
**Head：** 2d8f86170e0370e6007d0447f33de607a407c622
**Review：** FAIL

- scripts/pump.sh｜實作缺陷｜新增的 handoff 停放分支以 `park_wait.py pump` 直接關 tab 後 `continue`，沒有經過同檔 wait／done 路徑使用的 `swe_close.py` 核對（改派、背景工作；2026-12-24 PUMP-close-reused-swe 才加）。park_wait.py 的 `evaluate` 只看該 label 最新派工單、agent_status 是否 working／blocked、程序的 cwd／exe 是否在這個 worktree。兩種情況會誤關：(1) 等前置 PR 的 swe 被 lead 以 prompt 改派別的任務（引用他人 label 的單據，即 D-224→D-217 事件的形態），目前閒置、背景測試在另一個 worktree 跑；(2) 背景 shell 的 cwd 已切到沙盒等 worktree 以外的目錄。兩者 agent_status 都可能是 done，`busy_procs` 掃不到，判 CLOSE 而中斷測試。另外 `AGENT_COMMS` 含 bash／sh／node，同 pane 在 worktree 內直接執行的背景 `node` 程序也被當成 agent 略過。修法：停放關 tab 前同樣套用 `swe_close.py` 的 `reassigned`／`busy` 判斷，並補改派、背景 shell 兩個測試。
- scripts/py/park_wait.py｜實作缺陷｜`scan` 不查該 swe 的 tab 是否還開著，也不看階段。前置 PR 合入時若 tab 仍在（HOLD：有未提交改動、agent 執行中；或仍在 dev 階段），規則 2 照常催原 swe 完成並開 PR，2b 卻同時推 lead「請派 swe 接續」，會讓兩個 swe 在同一分支重工。訊息自己寫「tab 已關或閒置」，但程式沒有核對。修法：tab 仍開著時不發 MERGED 接續通知（交規則 2 催原 swe），並補測試。
- scripts/py/park_wait.py｜實作缺陷｜`scan` 以「PR 紀錄 mtime 比派工單新」判斷已開 PR。swe 開出 PR 後再寫派工單 ## Reply，派工單就變新，已開 PR 的任務會每 6 小時被通知 lead 重新派工。這是已知情形：swe_facts.py 檔頭明載「不看派工單 mtime：swe 追加 ## Reply 不退回 handoff」，並改以 PR 紀錄的分支／Head 判定。`test_scan_stops_after_redispatch_or_pr` 只測紀錄較新的情況。修法：改以紀錄是否屬本分支且 Head 相符（或已合入）判定，沿用 swe_facts 的規則，並補「開 PR 後追加 Reply」測試。

已讀完整份 diff（11 檔），並對照 repo 內的 pump.sh、swe_facts.py、swe_close.py、herdr-prompt-guard.sh、work_audit.py。本審查只讀，沒有執行測試；以上為讀碼結論。標記解析、hook 的 check 路徑、前置 PR 狀態查詢、work_audit 的 QUEUED／lead 歸屬與四份 reference 的同步未發現其他問題。checks.md 列的疑似憑證是 guards.md 既有的受保護路徑說明與 hooks-test.sh 既有行，不是本 PR 新增的憑證。
