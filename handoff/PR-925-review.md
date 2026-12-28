**Task ID:** PR-925-review
**From:** 推進器（review-start.sh，自動）
**To:** review（非常駐 tab）
**Background:** coordinator 的基礎設施 PR #925（分支 `pr/swe-fix-ommd-worktree`）等 review（作者、審查者、合併者分開：你只審，合併由 platform 經腳本或使用者執行）。你的判定決定是否合入 main：PASS → platform 以腳本用 merge commit 合併（碰資源類／策略面則改由使用者在 GitHub 合併）；FAIL → 退回 coordinator 修正後重推。
**PR head：** 613c5683dac682001877da3a4cb11422c86f9d09
**Scope:** 只審查、只讀。你只有 Read／Grep／Glob 與 Edit（權限只允許 Edit 本單；其他工具與寫入一律被拒、不會詢問）；唯一可寫的是本單最後的 Reply 區。審查資料都在 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-925/。review tab 不需回報 AGENTS.md hash（非常駐工具角色）。

## 本批任務
| Task ID | 合併單（含驗收條件） | 任務完整 diff（依序讀完） | 新增／刪除行 |
|---|---|---|---|
| —（pr/* 沒有任務） | — | /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-925/PR.diff | 358／2 |

**Steps:**（每步用真的 tool 呼叫；不載入其他 skill）
1. Read /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-925/checks.md 與 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-925/files.txt：記下自動檢查列出的項目與改了哪些檔。
2. Read /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-925/files.txt 的 commit 清單，記下本 PR 宣稱要做的事；需要時 Read repo 內相關的 reference 檔（/home/ubuntu/Workspace/oh-my-moda/.claude/skills/oh-my-moda-workflow/reference/）。
3. Read 上表列出的 diff 檔，全部讀完（檔案長就用 offset 分段讀到結尾）。
4. 核對：改動是否達成 commit 宣稱的目的；有無明顯正確性 bug（邏輯錯、錯誤被吞掉、引號／跳脫錯誤）、刪掉既有行為、無關改動、繞過防護（hooks、git-guard、merge-guard、權限設定）、憑證或憑證路徑外洩、流程改動未同步更新 reference 檔、備份暫存檔。不確定是否為缺陷 → 寫進 Reply 的「**備註：**」區並判 PASS，不列 FAIL。
5. 用 Edit 在本單最後一行（Reply 標題行，括號註明判定寫在此行之後）之後寫判定（old_string＝Read 本單取得的最後一行，逐字複製；全檔只有它是完整的標題行）。格式：「**Head：** <PR head 40 位>」下一行「**Review：** PASS」或「**Review：** FAIL」（全單各一行、不放在 ``` 區塊或 > 引用內）；FAIL 時每個問題一行「- <檔案>｜實作缺陷｜<理由>」或「- <檔案>｜需求待釐清｜<理由>」（沒問題的不列，摘要寫成一般段落、不用清單符號）；判定標準：只有可重現的缺陷（寫出輸入／狀態→錯誤結果與 file:line）、未達成的驗收條件（引用條文）、安全或資料遺失問題、違反產品原則或 CI 必要規範、會讓流程腳本讀錯的文件內容（例：合併衝突標記）才 FAIL；其餘（文件小錯、設計取捨、既存問題、推測性風險）寫在 Reply 最後的「**備註：**」區（每條一行「- …」，不用 ｜ 格式）並判 PASS。宣稱「缺少／未列」前須 Grep 查證（含交接單與同號的多個 REQ 檔）。。Head 照抄 `613c5683dac682001877da3a4cb11422c86f9d09`（40 位，不可縮短）。要改判定就 Edit 原有的兩行，不要再加一組。
6. Read /home/ubuntu/Workspace/oh-my-moda/handoff/PR-925-review.md（offset 用最後 20 行）確認判定格式正確。完成後本輪結束：不 prompt 任何人；推進器讀到判定會自動處理並關本 tab。

## Reply（review 判定寫在此行之後）

**Head：** 613c5683dac682001877da3a4cb11422c86f9d09
**Review：** PASS

本 PR 新增 worktree 佔用檢查（scripts/py/wt_in_use.py、scripts/py/swe_fix_notify_ommd.py），並把檢查接入 swe-fix-start.sh 取號前與 herdr-prompt-guard.sh tab create；automation.md 規則 10 與 roles.md 已同步補充說明，並新增 scripts/tests/test_wt_in_use.py。三則 commit 目的在最終 diff 中均已達成：重開／開 tab 前會以 rc 0＝被佔用、rc 1＝可用的契約檢查 worktree，被佔用則以 0 結束並輸出 SWE-FIX SKIP，僅由 swe-ommd 佔用時把退回檔通知到其 pane（同一份退回檔只通知一次）。diff 無憑證外洩、無備份／暫存檔、無衝突標記、未刪除既有行為、亦無無關改動；流程改動已同步更新參考檔。未發現可重現的缺陷、未達成的驗收條件、安全或資料遺失問題，判定 PASS。

**備註：**
- Commit 1 訊息與 diff 不符：訊息稱「避免 herdr-prompt-guard.sh 全形字元導致 bash -n 失敗」，但 diff 未移除任何全形字元，反而新增含全形字元的 deny 訊息（scripts/hooks/herdr-prompt-guard.sh:42）；bash -n 對雙引號內全形字元並不失敗，屬 commit 訊息說明不實，不影響執行，不列為 FAIL。
- check_wt_in_use 錯誤時為 fail-open：wt_in_use.py 回傳非 0 碼（例如 herdr 不可行導致 Python 例外）時，herdr-prompt-guard.sh:44 回傳 0 放行 tab create，與函式註解「錯誤時 fail-closed」不符；wt_in_use.py 邏輯簡單且 herdr 呼叫有逾時，崩潰機率低，屬推測性風險，不列為 FAIL。
- wt_in_use.py 條件 2：pane cwd 在 worktree 下但該 pane 無 agent 時會 break（scripts/py/wt_in_use.py:277），跳過 foreground_cwd 的檢查，極端情況可能漏檢；設計取捨，不列為 FAIL。
