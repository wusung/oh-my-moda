**Task ID:** PR-818-review
**From:** 推進器（review-start.sh，自動）
**To:** review（非常駐 tab）
**Background:** coordinator 的基礎設施 PR #818（分支 `pr/no-release`）等 review（作者、審查者、合併者分開：你只審，合併由 platform 經腳本或使用者執行）。你的判定決定是否合入 main：PASS → platform 以腳本用 merge commit 合併（碰資源類／策略面則改由使用者在 GitHub 合併）；FAIL → 退回 coordinator 修正後重推。
**PR head：** 534f526a0f0260a24a1c10fadf668014bf116087
**Scope:** 只審查、只讀。你只有 Read／Grep／Glob 與 Edit（權限只允許 Edit 本單；其他工具與寫入一律被拒、不會詢問）；唯一可寫的是本單最後的 Reply 區。審查資料都在 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-818/。review tab 不需回報 AGENTS.md hash（非常駐工具角色）。

## 本批任務
| Task ID | 合併單（含驗收條件） | 任務完整 diff（依序讀完） | 新增／刪除行 |
|---|---|---|---|
| —（pr/* 沒有任務） | — | /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-818/PR.diff | 361／411 |

**Steps:**（每步用真的 tool 呼叫；不載入其他 skill）
1. Read /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-818/checks.md 與 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-818/files.txt：記下自動檢查列出的項目與改了哪些檔。
2. Read /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-818/files.txt 的 commit 清單，記下本 PR 宣稱要做的事；需要時 Read repo 內相關的 reference 檔（/home/ubuntu/Workspace/oh-my-moda/.claude/skills/oh-my-moda-workflow/reference/）。
3. Read 上表列出的 diff 檔，全部讀完（檔案長就用 offset 分段讀到結尾）。
4. 核對：改動是否達成 commit 宣稱的目的；有無明顯正確性 bug（邏輯錯、錯誤被吞掉、引號／跳脫錯誤）、刪掉既有行為、無關改動、繞過防護（hooks、git-guard、merge-guard、權限設定）、憑證或憑證路徑外洩、流程改動未同步更新 reference 檔、備份暫存檔。不確定是否為缺陷 → 寫進 Reply 的「**備註：**」區並判 PASS，不列 FAIL。
5. 用 Edit 在本單最後一行（Reply 標題行，括號註明判定寫在此行之後）之後寫判定（old_string＝Read 本單取得的最後一行，逐字複製；全檔只有它是完整的標題行）。格式：「**Head：** <PR head 40 位>」下一行「**Review：** PASS」或「**Review：** FAIL」（全單各一行、不放在 ``` 區塊或 > 引用內）；FAIL 時每個問題一行「- <檔案>｜實作缺陷｜<理由>」或「- <檔案>｜需求待釐清｜<理由>」（沒問題的不列，摘要寫成一般段落、不用清單符號）；判定標準：只有可重現的缺陷（寫出輸入／狀態→錯誤結果與 file:line）、未達成的驗收條件（引用條文）、安全或資料遺失問題、違反產品原則或 CI 必要規範、會讓流程腳本讀錯的文件內容（例：合併衝突標記）才 FAIL；其餘（文件小錯、設計取捨、既存問題、推測性風險）寫在 Reply 最後的「**備註：**」區（每條一行「- …」，不用 ｜ 格式）並判 PASS。宣稱「缺少／未列」前須 Grep 查證（含交接單與同號的多個 REQ 檔）。。Head 照抄 `534f526a0f0260a24a1c10fadf668014bf116087`（40 位，不可縮短）。要改判定就 Edit 原有的兩行，不要再加一組。
6. Read /home/ubuntu/Workspace/oh-my-moda/handoff/PR-818-review.md（offset 用最後 20 行）確認判定格式正確。完成後本輪結束：不 prompt 任何人；推進器讀到判定會自動處理並關本 tab。

## Reply（review 判定寫在此行之後）
**Head：** 534f526a0f0260a24a1c10fadf668014bf116087
**Review：** FAIL
- scripts/py/regress_line.py｜實作缺陷｜`verdict` 沒有走 main 模式。`scripts/regress-acceptance.sh:114` 傳 `--line "$SVL"`（`0.0.0-main.g<sha9>`），`norm_line` 轉成固定佔位 `0.0.0`，`applicable()` 仍依版本線挑判定：`lower` 恆為空，`same`／`unknown` 會蓋過檔案中較新的判定。重現 1：驗收檔先有標題無版號（或 hash 無 tag）段的 `ACCEPTANCE FAIL`，後有 `## 重驗（v0.11.0-rc.1）` 段的 `ACCEPTANCE PASS`，`applicable(vs, "0.0.0")` 回舊的 FAIL。重現 2：先有 `## 重驗（v0.0.0-main.gaaaaaaaaa）` FAIL，後有 `## 重驗（部署 ommd @ bbbbbbbbb）` PASS，同樣回舊的 FAIL。結果：已驗收任務在 main 回歸中 FAIL 時，走「只標 Redo、不擋」分支，不列入 newfail，也不開 REGRESS triage 單，真回歸被吞掉。修法：main 模式下 `verdict` 的 line 視為空（取全檔最新），並補上述兩個案例的測試；現有 `test_main_line_prefers_same_line_verdict` 用 `0.12.0`，main 部署不會產生這個版號。

其餘核對項目（停用閘門、三個出版啟動點移除、`deploy_main.py` 目標挑選、`--rollback` hold、ci.yml main 建置版號寫入 `GITHUB_ENV`）以讀碼方式檢查，未發現可重現缺陷；本輪未執行任何測試。

**備註：**
- 第一次 main 部署的回歸基準：出版分支上的舊報告不是 main 的祖先，可能取不到基準或只取到很舊的報告；`lf` 為空時，上一版 rc 的 `.prev` 也無法當基準執行檔。既有缺口可能被一次性列為新失敗（推測，未實測）。
- `.claude/skills/oh-my-moda-workflow/reference/automation.md` 等處仍有 1b／1e／1g 的交叉敘述；`release.md` 首節已聲明優先，屬清理項目。
