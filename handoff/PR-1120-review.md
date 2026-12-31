**Task ID:** PR-1120-review
**From:** 推進器（review-start.sh，自動）
**To:** review（非常駐 tab）
**Background:** coordinator 的基礎設施 PR #1120（分支 `pr/review-model-flag`）等 review（作者、審查者、合併者分開：你只審，合併由 platform 經腳本或使用者執行）。你的判定決定是否合入 main：PASS → platform 以腳本用 merge commit 合併（碰資源類／策略面則改由使用者在 GitHub 合併）；FAIL → 退回 coordinator 修正後重推。
**PR head：** 126da8973b31bd17995496b18606dbf5aba9dbd8
**Scope:** 只審查、只讀。你只有 Read／Grep／Glob 與 Edit（權限只允許 Edit 本單；其他工具與寫入一律被拒、不會詢問）；唯一可寫的是本單最後的 Reply 區。審查資料都在 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-1120/。review tab 不需回報 AGENTS.md hash（非常駐工具角色）。

## 本批任務
| Task ID | 合併單（含驗收條件） | 任務完整 diff（依序讀完） | 新增／刪除行 |
|---|---|---|---|
| —（pr/* 沒有任務） | — | /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-1120/PR.diff | 132／5 |

**Steps:**（每步用真的 tool 呼叫；不載入其他 skill）
1. Read /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-1120/checks.md 與 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-1120/files.txt：記下自動檢查列出的項目與改了哪些檔。
2. Read /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-1120/files.txt 的 commit 清單，記下本 PR 宣稱要做的事；需要時 Read repo 內相關的 reference 檔（/home/ubuntu/Workspace/oh-my-moda/.claude/skills/oh-my-moda-workflow/reference/）。
3. Read 上表列出的 diff 檔，全部讀完（檔案長就用 offset 分段讀到結尾）。
4. 核對：改動是否達成 commit 宣稱的目的；有無明顯正確性 bug（邏輯錯、錯誤被吞掉、引號／跳脫錯誤）、刪掉既有行為、無關改動、繞過防護（hooks、git-guard、merge-guard、權限設定）、憑證或憑證路徑外洩、流程改動未同步更新 reference 檔、備份暫存檔。不確定是否為缺陷 → 寫進 Reply 的「**備註：**」區並判 PASS，不列 FAIL。以「測試會失敗」作為 FAIL 理由前，先查同一 head 的 CI 結果；CI 已顯示該測試 PASS，則不得以此為 FAIL 理由；CI 尚未跑完則等 CI 結果。
5. 用 Edit 在本單最後一行（Reply 標題行，括號註明判定寫在此行之後）之後寫判定（old_string＝Read 本單取得的最後一行，逐字複製；全檔只有它是完整的標題行）。格式：「**Head：** <PR head 40 位>」下一行「**Review：** PASS」或「**Review：** FAIL」（全單各一行、不放在 ``` 區塊或 > 引用內）；FAIL 時每個問題一行「- <檔案>｜實作缺陷｜<理由>」或「- <檔案>｜需求待釐清｜<理由>」（沒問題的不列，摘要寫成一般段落、不用清單符號）；判定標準：只有可重現的缺陷（寫出輸入／狀態→錯誤結果與 file:line）、未達成的驗收條件（引用條文）、安全或資料遺失問題、違反產品原則或 CI 必要規範、會讓流程腳本讀錯的文件內容（例：合併衝突標記）才 FAIL；其餘（文件小錯、設計取捨、既存問題、推測性風險）寫在 Reply 最後的「**備註：**」區（每條一行「- …」，不用 ｜ 格式）並判 PASS。宣稱「缺少／未列」前須 Grep 查證（含交接單與同號的多個 REQ 檔）。。Head 照抄 `126da8973b31bd17995496b18606dbf5aba9dbd8`（40 位，不可縮短）。要改判定就 Edit 原有的兩行，不要再加一組。
6. Read /home/ubuntu/Workspace/oh-my-moda/handoff/PR-1120-review.md（offset 用最後 20 行）確認判定格式正確。完成後本輪結束：不 prompt 任何人；推進器讀到判定會自動處理並關本 tab。

## Reply（review 判定寫在此行之後）

**Head：** 126da8973b31bd17995496b18606dbf5aba9dbd8
**Review：** PASS

兩項目的皆達成：review 分頁模型依「OMMD_REVIEW_MODEL → agent-model 的 claude-* → 預設 NIM」取得；step4 的 batch／task／pr 三種交接單都加入 CI 先查規則。claude-* 不帶 CLAUDE_MODA_MODEL，與 moda 包裝的路由一致；--permission-mode dontAsk 與工具限制未變。checks.md 列出的 review_start.py:47 是既有的掃描規則字串，不是憑證。本次只做靜態審查，未執行測試，也未取得 CI 結果。

**備註：**
- roles.md:173（reference）未同步：仍寫預設 NIM、「agent-model 不蓋過」，沒有旗標檔這一層；與 lifecycle.md:169 的新順序不一致，建議 coordinator 補改。
- CI 先查規則對 review tab 無法直接執行：該分頁只有 Read／Grep／Glob／Edit，review_start.py 的 build() 也沒有把 CI 結果寫進審查目錄。建議由 build() 產出該 head 的 CI 結果檔；否則遇到「測試會失敗」的疑慮時，分頁只能等待或改寫備註。
- agent-model 為 claude-* 但分頁環境沒有 CLAUDE_CODE_OAUTH_TOKEN（且未走 opus-until）時，moda 會退回 NIM 並忽略 --model，而 patrol.log 仍記 claude 模型名。
- agent-model 若含 MODEL_RE 不允許的字元（例：`[1m]` 後綴），review_model() 丟 ValueError、不開分頁，錯誤訊息卻指向 OMMD_REVIEW_MODEL。
