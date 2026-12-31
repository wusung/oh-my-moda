**Task ID:** PR-1110-review
**From:** 推進器（review-start.sh，自動）
**To:** review（非常駐 tab）
**Background:** coordinator 的基礎設施 PR #1110（分支 `pr/ommd-screen-code-review-idle`）等 review（作者、審查者、合併者分開：你只審，合併由 platform 經腳本或使用者執行）。你的判定決定是否合入 main：PASS → platform 以腳本用 merge commit 合併（碰資源類／策略面則改由使用者在 GitHub 合併）；FAIL → 退回 coordinator 修正後重推。
**PR head：** b9d5e2c269f57f1309ff5e9b5312a68e36f58831
**Scope:** 只審查、只讀。你只有 Read／Grep／Glob 與 Edit（權限只允許 Edit 本單；其他工具與寫入一律被拒、不會詢問）；唯一可寫的是本單最後的 Reply 區。審查資料都在 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-1110/。review tab 不需回報 AGENTS.md hash（非常駐工具角色）。

## 本批任務
| Task ID | 合併單（含驗收條件） | 任務完整 diff（依序讀完） | 新增／刪除行 |
|---|---|---|---|
| —（pr/* 沒有任務） | — | /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-1110/PR.diff | 26／7 |

**Steps:**（每步用真的 tool 呼叫；不載入其他 skill）
1. Read /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-1110/checks.md 與 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-1110/files.txt：記下自動檢查列出的項目與改了哪些檔。
2. Read /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-1110/files.txt 的 commit 清單，記下本 PR 宣稱要做的事；需要時 Read repo 內相關的 reference 檔（/home/ubuntu/Workspace/oh-my-moda/.claude/skills/oh-my-moda-workflow/reference/）。
3. Read 上表列出的 diff 檔，全部讀完（檔案長就用 offset 分段讀到結尾）。
4. 核對：改動是否達成 commit 宣稱的目的；有無明顯正確性 bug（邏輯錯、錯誤被吞掉、引號／跳脫錯誤）、刪掉既有行為、無關改動、繞過防護（hooks、git-guard、merge-guard、權限設定）、憑證或憑證路徑外洩、流程改動未同步更新 reference 檔、備份暫存檔。不確定是否為缺陷 → 寫進 Reply 的「**備註：**」區並判 PASS，不列 FAIL。以「測試會失敗」作為 FAIL 理由前，先查同一 head 的 CI 結果；CI 已顯示該測試 PASS，則不得以此為 FAIL 理由；CI 尚未跑完則等 CI 結果。
5. 用 Edit 在本單最後一行（Reply 標題行，括號註明判定寫在此行之後）之後寫判定（old_string＝Read 本單取得的最後一行，逐字複製；全檔只有它是完整的標題行）。格式：「**Head：** <PR head 40 位>」下一行「**Review：** PASS」或「**Review：** FAIL」（全單各一行、不放在 ``` 區塊或 > 引用內）；FAIL 時每個問題一行「- <檔案>｜實作缺陷｜<理由>」或「- <檔案>｜需求待釐清｜<理由>」（沒問題的不列，摘要寫成一般段落、不用清單符號）；判定標準：只有可重現的缺陷（寫出輸入／狀態→錯誤結果與 file:line）、未達成的驗收條件（引用條文）、安全或資料遺失問題、違反產品原則或 CI 必要規範、會讓流程腳本讀錯的文件內容（例：合併衝突標記）才 FAIL；其餘（文件小錯、設計取捨、既存問題、推測性風險）寫在 Reply 最後的「**備註：**」區（每條一行「- …」，不用 ｜ 格式）並判 PASS。宣稱「缺少／未列」前須 Grep 查證（含交接單與同號的多個 REQ 檔）。。Head 照抄 `b9d5e2c269f57f1309ff5e9b5312a68e36f58831`（40 位，不可縮短）。要改判定就 Edit 原有的兩行，不要再加一組。
6. Read /home/ubuntu/Workspace/oh-my-moda/handoff/PR-1110-review.md（offset 用最後 20 行）確認判定格式正確。完成後本輪結束：不 prompt 任何人；推進器讀到判定會自動處理並關本 tab。

## Reply（review 判定寫在此行之後）
**Head：** b9d5e2c269f57f1309ff5e9b5312a68e36f58831
**Review：** PASS

判定摘要：
- commit b9d5e2c26 宣稱「D-139 認 code-review/review 模式列，判 idle 而非 working」，與 docs/notes/swe/D-139.md 第 24 條相依腳本要求一致：scripts/py/ommd_screen.py 須認得 ` · code-review Ns`／` · review Ns`。
- `NEW_MODE_RE` 新增 `(?: · (?P<review>code-review \d+s|review \d+s))?`，`mode_line()` 回傳 `(is_mode, esc, review)`；`classify()` 解包三值，決策仍為 `progress.strip() or esc → working，否則 idle`，與測試註解 lead 裁決一致（review 獨立存在不導致 working）。
- 逐條模擬新測試三例：`code-review 40s`／`review 40s`、無進度列無 esc → idle；加 `✻ Thinking…` 進度列 → working。既有測試的 OLD 格式模式列不受新選組影響；`draft()` 僅取 `mode_line(...)[0]`，不受三值回傳影響。
- 無刪除既有行為、無無關改動、無防護繞過（hooks／git-guard／merge-guard／權限設定）、無憑證或憑證路徑外洩、無衝突標記、無備份暫存檔（checks.md 已確認）。
- 本地 docs/test-reports 無 PR-1110 / b9d5e2c269f57f1309ff5e9b5312a68e36f58831 的 CI 結果紀錄，測試未由本人執行；上述判定為對 PR.diff 與 repo 現有程式碼的靜態逐行驗證。

備註：
- `review` 變數在 classify() 僅被解包，未參與 idle/working 決策；行為正確，但屬冗餘變數，後續可移除或接駁。
- 截斷畫面（… 結尾）的審查模式列不會被 MODE_LINES 認出（MODE_LINES 未列 code-review/review Ns 變體），會落回 legacy/blocked；屬窄畫面邊界情況，未在測試中覆蓋，建議後續補 MODE_LINES 或測試，不列為 FAIL。
