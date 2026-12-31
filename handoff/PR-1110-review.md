**Task ID:** PR-1110-review
**From:** 推進器（review-start.sh，自動）
**To:** review（非常駐 tab）
**Background:** coordinator 的基礎設施 PR #1110（分支 `pr/ommd-screen-code-review-idle`）等 review（作者、審查者、合併者分開：你只審，合併由 platform 經腳本或使用者執行）。你的判定決定是否合入 main：PASS → platform 以腳本用 merge commit 合併（碰資源類／策略面則改由使用者在 GitHub 合併）；FAIL → 退回 coordinator 修正後重推。
**PR head：** d84ef8d9d2bc324643c28e94ede3c86153c57f6b
**Scope:** 只審查、只讀。你只有 Read／Grep／Glob 與 Edit（權限只允許 Edit 本單；其他工具與寫入一律被拒、不會詢問）；唯一可寫的是本單最後的 Reply 區。審查資料都在 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-1110/。review tab 不需回報 AGENTS.md hash（非常駐工具角色）。

## 本批任務
| Task ID | 合併單（含驗收條件） | 任務完整 diff（依序讀完） | 新增／刪除行 |
|---|---|---|---|
| —（pr/* 沒有任務） | — | /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-1110/PR.diff | 23／2 |

**Steps:**（每步用真的 tool 呼叫；不載入其他 skill）
1. Read /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-1110/checks.md 與 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-1110/files.txt：記下自動檢查列出的項目與改了哪些檔。
2. Read /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-1110/files.txt 的 commit 清單，記下本 PR 宣稱要做的事；需要時 Read repo 內相關的 reference 檔（/home/ubuntu/Workspace/oh-my-moda/.claude/skills/oh-my-moda-workflow/reference/）。
3. Read 上表列出的 diff 檔，全部讀完（檔案長就用 offset 分段讀到結尾）。
4. 核對：改動是否達成 commit 宣稱的目的；有無明顯正確性 bug（邏輯錯、錯誤被吞掉、引號／跳脫錯誤）、刪掉既有行為、無關改動、繞過防護（hooks、git-guard、merge-guard、權限設定）、憑證或憑證路徑外洩、流程改動未同步更新 reference 檔、備份暫存檔。不確定是否為缺陷 → 寫進 Reply 的「**備註：**」區並判 PASS，不列 FAIL。以「測試會失敗」作為 FAIL 理由前，先查同一 head 的 CI 結果；CI 已顯示該測試 PASS，則不得以此為 FAIL 理由；CI 尚未跑完則等 CI 結果。
5. 用 Edit 在本單最後一行（Reply 標題行，括號註明判定寫在此行之後）之後寫判定（old_string＝Read 本單取得的最後一行，逐字複製；全檔只有它是完整的標題行）。格式：「**Head：** <PR head 40 位>」下一行「**Review：** PASS」或「**Review：** FAIL」（全單各一行、不放在 ``` 區塊或 > 引用內）；FAIL 時每個問題一行「- <檔案>｜實作缺陷｜<理由>」或「- <檔案>｜需求待釐清｜<理由>」（沒問題的不列，摘要寫成一般段落、不用清單符號）；判定標準：只有可重現的缺陷（寫出輸入／狀態→錯誤結果與 file:line）、未達成的驗收條件（引用條文）、安全或資料遺失問題、違反產品原則或 CI 必要規範、會讓流程腳本讀錯的文件內容（例：合併衝突標記）才 FAIL；其餘（文件小錯、設計取捨、既存問題、推測性風險）寫在 Reply 最後的「**備註：**」區（每條一行「- …」，不用 ｜ 格式）並判 PASS。宣稱「缺少／未列」前須 Grep 查證（含交接單與同號的多個 REQ 檔）。。Head 照抄 `d84ef8d9d2bc324643c28e94ede3c86153c57f6b`（40 位，不可縮短）。要改判定就 Edit 原有的兩行，不要再加一組。
6. Read /home/ubuntu/Workspace/oh-my-moda/handoff/PR-1110-review.md（offset 用最後 20 行）確認判定格式正確。完成後本輪結束：不 prompt 任何人；推進器讀到判定會自動處理並關本 tab。

## Reply（review 判定寫在此行之後）
**Head：** d84ef8d9d2bc324643c28e94ede3c86153c57f6b
**Review：** PASS

摘要：`NEW_MODE_RE` 與 `MODE_LINES` 已認得 ` · code-review Ns`／` · review Ns` 後綴，順序（esc → agents → 審查 → goal）與 `crates/oh-my-moda-cli/src/bottom_bar/mode_line.rs:42-51`、`render.rs:115-123` 一致。`mode_line` 仍回傳兩個值，兩個呼叫端（`ommd_screen.py:169`、`:199`）不受影響。靜態讀碼未發現可重現的缺陷，也未發現無關改動或防護繞過。本審查只讀，未執行測試；checks.md 未附 CI 結果。

**備註：**
- `scripts/py/ommd_screen.py:20-23` 的模組 docstring 描述模式列格式，尚未列出審查後綴，建議下次順帶補上。
- `scripts/tests/test_ommd_screen.py` 新增案例使用 `· 0 agents`，實際的 `fixed_bottom_status` 在 agent 數為 0 時省略該段。新增案例也未涵蓋「審查後綴＋esc to interrupt → working」、「後綴後接 goal」、`· N agents · review Ns` 這三種實際組合。
- 審查執行中判為 idle 之後，`swe-ommd-reload.sh:33` 不把該 pane 視為忙碌，`swe-ommd-start.sh:28` 的忙碌檢查也依同一狀態值。`/exit` 或換任務是否中斷背景審查，本次未驗證（推測性風險）。
- 測試 docstring 引用的「Lead 裁決」，以審查後綴關鍵字 Grep `handoff/` 未找到對應紀錄。`handoff/D-139-swe-20262748.md:36` 記載的是改動前的實測行為（回 `working`）。

**沿用判定：** 舊 head d84ef8d9d2bc324643c28e94ede3c86153c57f6b 的 PASS 沿用於新 head 1f5a8a21d320dca283ffea5a55d3b8396a2d86c0（新 head 只比舊 head 多併入 origin/main 的合併 commit，每個合併 tree 與自動合併相同；未重審，CI 照常在新 head 執行）。
