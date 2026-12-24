**Task ID:** PR-757-review
**From:** 推進器（review-start.sh，自動）
**To:** review（非常駐 tab）
**Background:** coordinator 的基礎設施 PR #757（分支 `pr/park-waiting-swe`）等 review（作者、審查者、合併者分開：你只審，合併由 platform 經腳本或使用者執行）。你的判定決定是否合入 main：PASS → platform 以腳本用 merge commit 合併（碰資源類／策略面則改由使用者在 GitHub 合併）；FAIL → 退回 coordinator 修正後重推。
**PR head：** bf5f8d161d8944e280e3de58a3bdb30efad0c8cd
**Scope:** 只審查、只讀。你只有 Read／Grep／Glob 與 Edit（權限只允許 Edit 本單；其他工具與寫入一律被拒、不會詢問）；唯一可寫的是本單最後的 Reply 區。審查資料都在 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-757/。review tab 不需回報 AGENTS.md hash（非常駐工具角色）。

## 本批任務
| Task ID | 合併單（含驗收條件） | 任務完整 diff（依序讀完） | 新增／刪除行 |
|---|---|---|---|
| —（pr/* 沒有任務） | — | /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-757/PR.diff | 568／6 |

**Steps:**（每步用真的 tool 呼叫；不載入其他 skill）
1. Read /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-757/checks.md 與 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-757/files.txt：記下自動檢查列出的項目與改了哪些檔。
2. Read /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-757/files.txt 的 commit 清單，記下本 PR 宣稱要做的事；需要時 Read repo 內相關的 reference 檔（/home/ubuntu/Workspace/oh-my-moda/.claude/skills/oh-my-moda-workflow/reference/）。
3. Read 上表列出的 diff 檔，全部讀完（檔案長就用 offset 分段讀到結尾）。
4. 核對：改動是否達成 commit 宣稱的目的；有無明顯正確性 bug（邏輯錯、錯誤被吞掉、引號／跳脫錯誤）、刪掉既有行為、無關改動、繞過防護（hooks、git-guard、merge-guard、權限設定）、憑證或憑證路徑外洩、流程改動未同步更新 reference 檔、備份暫存檔。有疑義但不確定是缺陷 → 分類寫「需求待釐清」。
5. 用 Edit 在本單最後一行（Reply 標題行，括號註明判定寫在此行之後）之後寫判定（old_string＝Read 本單取得的最後一行，逐字複製；全檔只有它是完整的標題行）。格式：「**Head：** <PR head 40 位>」下一行「**Review：** PASS」或「**Review：** FAIL」（全單各一行、不放在 ``` 區塊或 > 引用內）；FAIL 時每個問題一行「- <檔案>｜實作缺陷｜<理由>」或「- <檔案>｜需求待釐清｜<理由>」（沒問題的不列，摘要寫成一般段落、不用清單符號）。Head 照抄 `bf5f8d161d8944e280e3de58a3bdb30efad0c8cd`（40 位，不可縮短）。要改判定就 Edit 原有的兩行，不要再加一組。
6. Read /home/ubuntu/Workspace/oh-my-moda/handoff/PR-757-review.md（offset 用最後 20 行）確認判定格式正確。完成後本輪結束：不 prompt 任何人；推進器讀到判定會自動處理並關本 tab。

## Reply（review 判定寫在此行之後）

**Head：** bf5f8d161d8944e280e3de58a3bdb30efad0c8cd
**Review：** FAIL

- scripts/pump.sh｜實作缺陷｜前次退回（head 2d8f86170）第 1 項未修，coordinator 的 Done 也沒有提到。handoff 停放分支由 `park_wait.py pump` 直接 `herdr tab close`，沒有套用 wait／done 路徑的 `swe_close.py` 改派與背景工作核對。`evaluate` 只看 agent_status 與 cwd／exe 在本 worktree 的程序，且 `AGENT_COMMS` 會排除自己 pane 的 bash／sh／node。因此 agent 閒置時，下列情況仍判 CLOSE 而中斷工作：背景 shell 或測試的 cwd 在沙盒或別的 worktree；在本 worktree 內直接以 node 執行的背景程序；已被 lead 以 prompt 改派別的任務。這與 2026-12-24 PUMP-close-reused-swe 是同一類事件。修法：關 tab 前套用 `swe_close.py` 的 `reassigned`／`busy`，成立就 HOLD，並補改派、背景 shell 測試
- scripts/py/park_wait.py｜實作缺陷｜前次退回（head 2d8f86170）第 2 項未修，coordinator 的 Done 也沒有提到。`scan` 仍不查原 swe 的 tab 是否開著。前置 PR 合入時若 tab 還在（例：原為 HOLD，有未提交改動或 agent 執行中），`evaluate` 改回 NO，規則 2 照常催原 swe 開 PR，2b 同時推 lead「請派 swe 接續」，會有兩個 swe 在同一分支重工。訊息寫「tab 已關或閒置」，但程式沒有核對。修法：原 label 的 tab 仍開著時不發 MERGED 接續通知，並補測試
- scripts/py/park_wait.py｜實作缺陷｜本輪新增的 `decided_after_marker` 會把標記之後任何一行「其他交接單絕對路徑」當成 lead 已裁決，不分是否為新派工單，也不分是否在前置 PR 關閉後才寫。roles.md 要 lead 寫標記並寫「接續」步驟，步驟或參考資料只要引用一張既有單據（例：PR-710-review.md 的絕對路徑），或標記放在單首而 swe 之後寫了 `**完成：**`，前置 PR 關閉時就完全不通知 lead，不符 PROC-park-waiting-swe 建議 4。修法：路徑只認同任務或明確改派的新 swe 派工單，並排除停放當時已有的內容；補「接續步驟引用既有單據 → 仍通知」測試

已讀完整份 diff（11 檔），並對照 repo 內的 pump.sh、swe_facts.py、swe_close.py、work_audit.py、backlog.py、close_marker.py、herdr-prompt-guard.sh 與前兩次退回意見。本角色沒有 Bash，以上為讀碼結論，未執行測試。

已修好的項目：scan 改以 PR 紀錄內容（含 handoff/archive/）判斷已開 PR，不再比 mtime；backlog 該列非 In Progress 時停止通知。hook 只在 handoff 階段且 park_wait.py 回 exit 0 時放行，查詢失敗照擋；標記在圍欄區塊或引用內不算。checks.md 列的疑似憑證是既有的受保護路徑說明與測試行，本 PR 沒有新增憑證內容。

不擋合併的邊界情況：lead 派出新單後若再編輯舊派工單，舊單的 mtime 會較新，MERGED 通知會持續到開出 PR 為止；修正時可一併處理。
