**Task ID:** PR-928-review
**From:** 推進器（review-start.sh，自動）
**To:** review（非常駐 tab）
**Background:** coordinator 的基礎設施 PR #928（分支 `pr/cargo-limit-2`）等 review（作者、審查者、合併者分開：你只審，合併由 platform 經腳本或使用者執行）。你的判定決定是否合入 main：PASS → platform 以腳本用 merge commit 合併（碰資源類／策略面則改由使用者在 GitHub 合併）；FAIL → 退回 coordinator 修正後重推。
**PR head：** 172d602bfe90b2aa1f78cce7a6f2540df0059dd3
**Scope:** 只審查、只讀。你只有 Read／Grep／Glob 與 Edit（權限只允許 Edit 本單；其他工具與寫入一律被拒、不會詢問）；唯一可寫的是本單最後的 Reply 區。審查資料都在 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-928/。review tab 不需回報 AGENTS.md hash（非常駐工具角色）。

## 本批任務
| Task ID | 合併單（含驗收條件） | 任務完整 diff（依序讀完） | 新增／刪除行 |
|---|---|---|---|
| —（pr/* 沒有任務） | — | /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-928/PR.diff | 12／23 |

**Steps:**（每步用真的 tool 呼叫；不載入其他 skill）
1. Read /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-928/checks.md 與 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-928/files.txt：記下自動檢查列出的項目與改了哪些檔。
2. Read /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-928/files.txt 的 commit 清單，記下本 PR 宣稱要做的事；需要時 Read repo 內相關的 reference 檔（/home/ubuntu/Workspace/oh-my-moda/.claude/skills/oh-my-moda-workflow/reference/）。
3. Read 上表列出的 diff 檔，全部讀完（檔案長就用 offset 分段讀到結尾）。
4. 核對：改動是否達成 commit 宣稱的目的；有無明顯正確性 bug（邏輯錯、錯誤被吞掉、引號／跳脫錯誤）、刪掉既有行為、無關改動、繞過防護（hooks、git-guard、merge-guard、權限設定）、憑證或憑證路徑外洩、流程改動未同步更新 reference 檔、備份暫存檔。不確定是否為缺陷 → 寫進 Reply 的「**備註：**」區並判 PASS，不列 FAIL。
5. 用 Edit 在本單最後一行（Reply 標題行，括號註明判定寫在此行之後）之後寫判定（old_string＝Read 本單取得的最後一行，逐字複製；全檔只有它是完整的標題行）。格式：「**Head：** <PR head 40 位>」下一行「**Review：** PASS」或「**Review：** FAIL」（全單各一行、不放在 ``` 區塊或 > 引用內）；FAIL 時每個問題一行「- <檔案>｜實作缺陷｜<理由>」或「- <檔案>｜需求待釐清｜<理由>」（沒問題的不列，摘要寫成一般段落、不用清單符號）；判定標準：只有可重現的缺陷（寫出輸入／狀態→錯誤結果與 file:line）、未達成的驗收條件（引用條文）、安全或資料遺失問題、違反產品原則或 CI 必要規範、會讓流程腳本讀錯的文件內容（例：合併衝突標記）才 FAIL；其餘（文件小錯、設計取捨、既存問題、推測性風險）寫在 Reply 最後的「**備註：**」區（每條一行「- …」，不用 ｜ 格式）並判 PASS。宣稱「缺少／未列」前須 Grep 查證（含交接單與同號的多個 REQ 檔）。。Head 照抄 `172d602bfe90b2aa1f78cce7a6f2540df0059dd3`（40 位，不可縮短）。要改判定就 Edit 原有的兩行，不要再加一組。
6. Read /home/ubuntu/Workspace/oh-my-moda/handoff/PR-928-review.md（offset 用最後 20 行）確認判定格式正確。完成後本輪結束：不 prompt 任何人；推進器讀到判定會自動處理並關本 tab。

## Reply（review 判定寫在此行之後）
**Head：** 172d602bfe90b2aa1f78cce7a6f2540df0059dd3
**Review：** PASS

**備註：**
- 本 PR 純回滾 #927，Rust 編譯同時名額由 3 回到 2，所有受影響規則文件已同步改正（roles.md、scripts.md、AGENTS.md、cargo-limit.sh 註記與預設、git-guard.sh 註記與攔截訊息、pr_policy.py 受保護路徑說明、cargo-limit-test.sh 註記、刪除預設 3 個的 10b 測試、18 號測試改為 0／1 被佔情境），與 commit 訊息「還原 #927：Rust 編譯名額維持 2 個（使用者 2026-12-28「3個 太慢了」）」一致，無殘留「3 個」cargo 名額引用。
- repo 中其餘「3 個」命中（REVIEW_CAP 預設 3 個 review 分頁、沙盒保留最新 3 個、SWEOMMD 最多保留 3 個、ommd-watch.md 32 個測試執行檔、handoff 歷史筆記的「3 個 worktree／名額」）與 cargo 編譯名額無關，不需改。
- checks.md 列示的憑證命中（AGENTS.md:18、git-guard.sh:69/73/95 的 moda-master-key）為既存內容，本 PR 未新增也不碰觸，不列為問題。
- AGENTS.md 與 scripts/cargo-limit.sh 為 checks.md 的「資源類／策略面路徑」，PASS 後不自動合併，改由使用者在 GitHub 合併（merge commit），此為流程規定，不影響本 PASS 判定。
- 無正確性 bug、無刪除既有行為、無無關改動、無繞過防護（cargo_gate、git-guard、sccache、名額邏輯皆未動）、無憑證外洩、無備份／暫存檔、無衝突標記。
