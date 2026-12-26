**Task ID:** PR-757-review
**From:** 推進器（review-start.sh，自動）
**To:** review（非常駐 tab）
**Background:** coordinator 的基礎設施 PR #757（分支 `pr/park-waiting-swe`）等 review（作者、審查者、合併者分開：你只審，合併由 platform 經腳本或使用者執行）。你的判定決定是否合入 main：PASS → platform 以腳本用 merge commit 合併（碰資源類／策略面則改由使用者在 GitHub 合併）；FAIL → 退回 coordinator 修正後重推。
**PR head：** 7c13ade98e8f3d571ef5fa2cb3878088bc5705c2
**Scope:** 只審查、只讀。你只有 Read／Grep／Glob 與 Edit（權限只允許 Edit 本單；其他工具與寫入一律被拒、不會詢問）；唯一可寫的是本單最後的 Reply 區。審查資料都在 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-757/。review tab 不需回報 AGENTS.md hash（非常駐工具角色）。

## 本批任務
| Task ID | 合併單（含驗收條件） | 任務完整 diff（依序讀完） | 新增／刪除行 |
|---|---|---|---|
| —（pr/* 沒有任務） | — | /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-757/PR.diff | 783／6 |

**Steps:**（每步用真的 tool 呼叫；不載入其他 skill）
1. Read /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-757/checks.md 與 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-757/files.txt：記下自動檢查列出的項目與改了哪些檔。
2. Read /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-757/files.txt 的 commit 清單，記下本 PR 宣稱要做的事；需要時 Read repo 內相關的 reference 檔（/home/ubuntu/Workspace/oh-my-moda/.claude/skills/oh-my-moda-workflow/reference/）。
3. Read 上表列出的 diff 檔，全部讀完（檔案長就用 offset 分段讀到結尾）。
4. 核對：改動是否達成 commit 宣稱的目的；有無明顯正確性 bug（邏輯錯、錯誤被吞掉、引號／跳脫錯誤）、刪掉既有行為、無關改動、繞過防護（hooks、git-guard、merge-guard、權限設定）、憑證或憑證路徑外洩、流程改動未同步更新 reference 檔、備份暫存檔。有疑義但不確定是缺陷 → 分類寫「需求待釐清」。
5. 用 Edit 在本單最後一行（Reply 標題行，括號註明判定寫在此行之後）之後寫判定（old_string＝Read 本單取得的最後一行，逐字複製；全檔只有它是完整的標題行）。格式：「**Head：** <PR head 40 位>」下一行「**Review：** PASS」或「**Review：** FAIL」（全單各一行、不放在 ``` 區塊或 > 引用內）；FAIL 時每個問題一行「- <檔案>｜實作缺陷｜<理由>」或「- <檔案>｜需求待釐清｜<理由>」（沒問題的不列，摘要寫成一般段落、不用清單符號）。Head 照抄 `7c13ade98e8f3d571ef5fa2cb3878088bc5705c2`（40 位，不可縮短）。要改判定就 Edit 原有的兩行，不要再加一組。
6. Read /home/ubuntu/Workspace/oh-my-moda/handoff/PR-757-review.md（offset 用最後 20 行）確認判定格式正確。完成後本輪結束：不 prompt 任何人；推進器讀到判定會自動處理並關本 tab。

## Reply（review 判定寫在此行之後）

**Head：** 7c13ade98e8f3d571ef5fa2cb3878088bc5705c2
**Review：** PASS

已讀完整份 diff（11 檔），並對照 repo 內的 pump.sh、swe_facts.py、swe_close.py、work_audit.py、close_marker.py、pr_lib.py、lib-roles.sh、herdr-prompt-guard.sh、PROC-park-waiting-swe 原單與前四次退回意見。本角色沒有 Bash，以上為讀碼結論，未執行測試；coordinator 回報的測試結果未經本審查重跑。

前四輪退回的缺陷都已修正。第 4 輪：停止條件改為只限 Pending／Pending-Impact／Deployed／Done，Redo 任務在前置 PR 合入或關閉時都會通知 lead，並有測試；訊息、automation.md、roles.md、scripts.md 同步。前三輪：已開 PR 以紀錄內容判斷、關 tab 前套用 swe_close.py 的改派與背景工作核對、原 tab 仍開著時不發接續通知、裁決行以快照排除停放時已有的內容，這些修正都仍在。hook 只在 handoff 階段且 park_wait.py 回 exit 0 時放行，查詢失敗照擋。checks.md 列的疑似憑證是受保護路徑說明與既有測試行，本 PR 沒有新增憑證內容。

不擋合併的邊界情況，之後可一併處理。其一：gh 查詢失敗時 `pr_state` 回空字串，`evaluate` 判 NO；若停放的 tab 還開著且閒置，推進器該輪會照常催 swe 開 PR，建議查不到狀態時改為本輪不催。其二：前置 PR 關閉而原 tab 仍開著時，2b 請 lead 裁決，規則 2 同時仍催原 swe 開 PR。其三：guards.md 寫「該 tab 自己 pane 的殼層／agent 不算」，實際只豁免 pane 的根殼層與 agent，agent 開的背景 shell 會算，文字可更精確。其四：第 4 輪已提的兩項（300 秒快取時窗內寫的裁決行、只有未追蹤檔時 HOLD 無人通知）仍在。
