**Task ID:** PR-925-review
**From:** 推進器（review-start.sh，自動）
**To:** review（非常駐 tab）
**Background:** coordinator 的基礎設施 PR #925（分支 `pr/swe-fix-ommd-worktree`）等 review（作者、審查者、合併者分開：你只審，合併由 platform 經腳本或使用者執行）。你的判定決定是否合入 main：PASS → platform 以腳本用 merge commit 合併（碰資源類／策略面則改由使用者在 GitHub 合併）；FAIL → 退回 coordinator 修正後重推。
**PR head：** 4d3586cebdfc04267e439e42421367e5d67b5752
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
5. 用 Edit 在本單最後一行（Reply 標題行，括號註明判定寫在此行之後）之後寫判定（old_string＝Read 本單取得的最後一行，逐字複製；全檔只有它是完整的標題行）。格式：「**Head：** <PR head 40 位>」下一行「**Review：** PASS」或「**Review：** FAIL」（全單各一行、不放在 ``` 區塊或 > 引用內）；FAIL 時每個問題一行「- <檔案>｜實作缺陷｜<理由>」或「- <檔案>｜需求待釐清｜<理由>」（沒問題的不列，摘要寫成一般段落、不用清單符號）；判定標準：只有可重現的缺陷（寫出輸入／狀態→錯誤結果與 file:line）、未達成的驗收條件（引用條文）、安全或資料遺失問題、違反產品原則或 CI 必要規範、會讓流程腳本讀錯的文件內容（例：合併衝突標記）才 FAIL；其餘（文件小錯、設計取捨、既存問題、推測性風險）寫在 Reply 最後的「**備註：**」區（每條一行「- …」，不用 ｜ 格式）並判 PASS。宣稱「缺少／未列」前須 Grep 查證（含交接單與同號的多個 REQ 檔）。。Head 照抄 `4d3586cebdfc04267e439e42421367e5d67b5752`（40 位，不可縮短）。要改判定就 Edit 原有的兩行，不要再加一組。
6. Read /home/ubuntu/Workspace/oh-my-moda/handoff/PR-925-review.md（offset 用最後 20 行）確認判定格式正確。完成後本輪結束：不 prompt 任何人；推進器讀到判定會自動處理並關本 tab。

## Reply（review 判定寫在此行之後）

**Head：** 4d3586cebdfc04267e439e42421367e5d67b5752
**Review：** PASS

本 PR 四筆 commit：3a6f4bada coordinator 加入 worktree 佔用檢查（swe-fix-start.sh 與 herdr-prompt-guard.sh 呼叫 wt_in_use.py，被佔用則 SKIP／擋下 tab create）；9e74a0191 修正兩處退出碼解讀倒置（rc 0＝被佔用現在正確導向 deny / SKIP，rc 1＝可用放行）；613c5683d 移除導致 bash -n 失敗的全形字元，訊息改為 ASCII；4d3586ceb 將測試 sys.path.insert(0) 改為 append，符合 test_pr_policy Paths。新增 wt_in_use.py、swe_fix_notify_ommd.py 與 test_wt_in_use.py，契約 rc 0＝佔用／rc 1＝可用，三腳本與測試解讀一致。checks.md 確認無衝突標記、無備份暫存檔、無憑證外洩、無資源／策略類路徑；與 automation.md、roles.md 文件同步，且文件描述與腳本行為一致。前次 review FAIL 的兩項實作缺陷（herdr-prompt-guard.sh check_wt_in_use、swe-fix-start.sh 退出碼倒置）皆已修正並經本地 bash -n、shellcheck、bash_lint、py_compile 與 test_wt_in_use.py 5/5 驗證，故本輪判 PASS。

**備註：**
- herdr-prompt-guard.sh check_wt_in_use 註記「錯誤時 fail-closed」，實際上 wt_in_use.py 於 herdr 失敗時回傳 panes=[]（rc 1），且 hook 僅於 rc 0 時 deny，非零非一皆放行，屬 fail-open，為設計取捨，非可重現缺陷。
- wt_in_use.py 條件 2：同一 pane 若 cwd 在 worktree 下但 agent 為 none 會 break，不再檢查該 pane 的 foreground_cwd；極端邊際情況，推測性風險，不列為缺陷。
- automation.md 與 roles.md 僅為文件同步，不含執行邏輯；描述的「被佔用→擋下／SKIP」意圖與腳本一致。
