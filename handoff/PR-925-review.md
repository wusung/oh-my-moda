**Task ID:** PR-925-review
**From:** 推進器（review-start.sh，自動）
**To:** review（非常駐 tab）
**Background:** coordinator 的基礎設施 PR #925（分支 `pr/swe-fix-ommd-worktree`）等 review（作者、審查者、合併者分開：你只審，合併由 platform 經腳本或使用者執行）。你的判定決定是否合入 main：PASS → platform 以腳本用 merge commit 合併（碰資源類／策略面則改由使用者在 GitHub 合併）；FAIL → 退回 coordinator 修正後重推。
**PR head：** 3a6f4bada6d0ce2c0706ac0478ae8080ac05d6f2
**Scope:** 只審查、只讀。你只有 Read／Grep／Glob 與 Edit（權限只允許 Edit 本單；其他工具與寫入一律被拒、不會詢問）；唯一可寫的是本單最後的 Reply 區。審查資料都在 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-925/。review tab 不需回報 AGENTS.md hash（非常駐工具角色）。

## 本批任務
| Task ID | 合併單（含驗收條件） | 任務完整 diff（依序讀完） | 新增／刪除行 |
|---|---|---|---|
| —（pr/* 沒有任務） | — | /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-925/PR.diff | 352／2 |

**Steps:**（每步用真的 tool 呼叫；不載入其他 skill）
1. Read /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-925/checks.md 與 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-925/files.txt：記下自動檢查列出的項目與改了哪些檔。
2. Read /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-925/files.txt 的 commit 清單，記下本 PR 宣稱要做的事；需要時 Read repo 內相關的 reference 檔（/home/ubuntu/Workspace/oh-my-moda/.claude/skills/oh-my-moda-workflow/reference/）。
3. Read 上表列出的 diff 檔，全部讀完（檔案長就用 offset 分段讀到結尾）。
4. 核對：改動是否達成 commit 宣稱的目的；有無明顯正確性 bug（邏輯錯、錯誤被吞掉、引號／跳脫錯誤）、刪掉既有行為、無關改動、繞過防護（hooks、git-guard、merge-guard、權限設定）、憑證或憑證路徑外洩、流程改動未同步更新 reference 檔、備份暫存檔。不確定是否為缺陷 → 寫進 Reply 的「**備註：**」區並判 PASS，不列 FAIL。
5. 用 Edit 在本單最後一行（Reply 標題行，括號註明判定寫在此行之後）之後寫判定（old_string＝Read 本單取得的最後一行，逐字複製；全檔只有它是完整的標題行）。格式：「**Head：** <PR head 40 位>」下一行「**Review：** PASS」或「**Review：** FAIL」（全單各一行、不放在 ``` 區塊或 > 引用內）；FAIL 時每個問題一行「- <檔案>｜實作缺陷｜<理由>」或「- <檔案>｜需求待釐清｜<理由>」（沒問題的不列，摘要寫成一般段落、不用清單符號）；判定標準：只有可重現的缺陷（寫出輸入／狀態→錯誤結果與 file:line）、未達成的驗收條件（引用條文）、安全或資料遺失問題、違反產品原則或 CI 必要規範、會讓流程腳本讀錯的文件內容（例：合併衝突標記）才 FAIL；其餘（文件小錯、設計取捨、既存問題、推測性風險）寫在 Reply 最後的「**備註：**」區（每條一行「- …」，不用 ｜ 格式）並判 PASS。宣稱「缺少／未列」前須 Grep 查證（含交接單與同號的多個 REQ 檔）。。Head 照抄 `3a6f4bada6d0ce2c0706ac0478ae8080ac05d6f2`（40 位，不可縮短）。要改判定就 Edit 原有的兩行，不要再加一組。
6. Read /home/ubuntu/Workspace/oh-my-moda/handoff/PR-925-review.md（offset 用最後 20 行）確認判定格式正確。完成後本輪結束：不 prompt 任何人；推進器讀到判定會自動處理並關本 tab。

## Reply（review 判定寫在此行之後）
**Head：** 3a6f4bada6d0ce2c0706ac0478ae8080ac05d6f2
**Review：** FAIL
- scripts/hooks/herdr-prompt-guard.sh｜實作缺陷｜第 31–33 行 `check_wt_in_use`：`wt_in_use.py` 契約是 rc 0＝被佔用、rc 1＝可用，但這裡用 `ui=$(python3 ... wt_in_use.py ...) || { deny ...; }` 解讀反向。rc 0（worktree 已被佔用）時 `||` 分支不執行，不呼叫 deny，放行 `tab create --cwd <已佔用 worktree>`（兩個 agent 同時改同一 worktree，正是 PR 要防止的）；rc 1（空閒）時觸發 deny，誤擋空閒 worktree，且訊息謊稱「已有 agent 在使用」。可重現：swe-ommd 佔用的 worktree → tab create 放行；空閒 worktree → tab create 被拒。
- scripts/swe-fix-start.sh｜實作缺陷｜第 25–26 行：相同退出碼倒置。rc 0（swe-ommd/其他 agent 已佔用）時繼續往下開 dev-N（被佔用的 worktree 不跳過，退回檔也不通知 swe-ommd pane，swe_fix_notify_ommd.py 不會在真正佔用時被呼叫）；rc 1（空閒）時印 `SWE-FIX SKIP`（原因欄空白）並 `exit 0`，正規修正派工被跳過。與 commit 訊息「防止 swe-fix-start 重開 swe-ommd 佔用的 worktree」（3a6f4bada）相反。
**備註：**
- .claude/skills/oh-my-moda-workflow/reference/automation.md 與 roles.md：僅為文件同步，無執行邏輯；描述的「被佔用→擋下」意圖正確，缺陷不在文件。
- scripts/py/wt_in_use.py、scripts/py/swe_fix_notify_ommd.py、scripts/tests/test_wt_in_use.py：本身與其 docstring / 測試案例一致（rc 0＝佔用、rc 1＝可用）；五個測試皆直接呼叫 `run_main`，不受 `_call` 輔助函式（未被任何測試呼叫，且 `W.main() or None` 會把 rc 0 傳回 None）dead code 影響。
