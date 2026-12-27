**Task ID:** PR-893-review
**From:** 推進器（review-start.sh，自動）
**To:** review（非常駐 tab）
**Background:** coordinator 的基礎設施 PR #893（分支 `pr/pkill-guard`）等 review（作者、審查者、合併者分開：你只審，合併由 platform 經腳本或使用者執行）。你的判定決定是否合入 main：PASS → platform 以腳本用 merge commit 合併（碰資源類／策略面則改由使用者在 GitHub 合併）；FAIL → 退回 coordinator 修正後重推。
**PR head：** dadfa77399f1fcc2ff1f8a3a48607a2f13dab8d4
**Scope:** 只審查、只讀。你只有 Read／Grep／Glob 與 Edit（權限只允許 Edit 本單；其他工具與寫入一律被拒、不會詢問）；唯一可寫的是本單最後的 Reply 區。審查資料都在 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-893/。review tab 不需回報 AGENTS.md hash（非常駐工具角色）。

## 本批任務
| Task ID | 合併單（含驗收條件） | 任務完整 diff（依序讀完） | 新增／刪除行 |
|---|---|---|---|
| —（pr/* 沒有任務） | — | /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-893/PR.diff | 15／3 |

**Steps:**（每步用真的 tool 呼叫；不載入其他 skill）
1. Read /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-893/checks.md 與 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-893/files.txt：記下自動檢查列出的項目與改了哪些檔。
2. Read /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-893/files.txt 的 commit 清單，記下本 PR 宣稱要做的事；需要時 Read repo 內相關的 reference 檔（/home/ubuntu/Workspace/oh-my-moda/.claude/skills/oh-my-moda-workflow/reference/）。
3. Read 上表列出的 diff 檔，全部讀完（檔案長就用 offset 分段讀到結尾）。
4. 核對：改動是否達成 commit 宣稱的目的；有無明顯正確性 bug（邏輯錯、錯誤被吞掉、引號／跳脫錯誤）、刪掉既有行為、無關改動、繞過防護（hooks、git-guard、merge-guard、權限設定）、憑證或憑證路徑外洩、流程改動未同步更新 reference 檔、備份暫存檔。不確定是否為缺陷 → 寫進 Reply 的「**備註：**」區並判 PASS，不列 FAIL。
5. 用 Edit 在本單最後一行（Reply 標題行，括號註明判定寫在此行之後）之後寫判定（old_string＝Read 本單取得的最後一行，逐字複製；全檔只有它是完整的標題行）。格式：「**Head：** <PR head 40 位>」下一行「**Review：** PASS」或「**Review：** FAIL」（全單各一行、不放在 ``` 區塊或 > 引用內）；FAIL 時每個問題一行「- <檔案>｜實作缺陷｜<理由>」或「- <檔案>｜需求待釐清｜<理由>」（沒問題的不列，摘要寫成一般段落、不用清單符號）；判定標準：只有可重現的缺陷（寫出輸入／狀態→錯誤結果與 file:line）、未達成的驗收條件（引用條文）、安全或資料遺失問題、違反產品原則或 CI 必要規範、會讓流程腳本讀錯的文件內容（例：合併衝突標記）才 FAIL；其餘（文件小錯、設計取捨、既存問題、推測性風險）寫在 Reply 最後的「**備註：**」區（每條一行「- …」，不用 ｜ 格式）並判 PASS。宣稱「缺少／未列」前須 Grep 查證（含交接單與同號的多個 REQ 檔）。。Head 照抄 `dadfa77399f1fcc2ff1f8a3a48607a2f13dab8d4`（40 位，不可縮短）。要改判定就 Edit 原有的兩行，不要再加一組。
6. Read /home/ubuntu/Workspace/oh-my-moda/handoff/PR-893-review.md（offset 用最後 20 行）確認判定格式正確。完成後本輪結束：不 prompt 任何人；推進器讀到判定會自動處理並關本 tab。

## Reply（review 判定寫在此行之後）

**Head：** dadfa77399f1fcc2ff1f8a3a48607a2f13dab8d4
**Review：** PASS

判定摘要：PR #893（pr/pkill-guard，4 個 commit，head 與交接單一致）擋下過寬的 pkill／killall：`scripts/hooks/ommd-run-guard.sh` 在 pkill／killall 且不含 `-P` 時，以 ERE 逐詞比對常駐行程清單（ommd、claude、狀態回報、回歸、cargo test --workspace），相符即 `hook_deny`；`-P <父 PID>` 例外、不涵蓋 `kill $(pgrep …)` 與腳本檔內的 pkill 與 guards.md 說詞一致。`lib-hook.sh` 僅把 pkill／killall 加入 $DET 以啟動 F 旗標詳查，不改 detach 行為。快速放行條件加 `*kill*` 僅影響效能。diff 與各 commit 訊息一致（HEAD 為「恢復檢查每個參數」，實作確為逐詞比對，不限於第一個非選項參數）。hooks-test.sh 新增 17 條斷言（9 deny／8 allow）與實作對應，無誤判。checks.md 各項（無備份暫存檔、無衝突標記、無巢狀目錄、無 pr_policy.py 資源類路徑）皆通過；guards.md 中的 `moda-master-key` 命中為既有受保護路徑文件，非本 PR 新增憑證。

**備註：**
- `grep -qE -- "$w"` 依 ERE 解析；若樣式為無效正規式，被 `2>/dev/null &&` 短路而放行（fail-open），但 pkill 本身同樣會失敗，不會誤殺其他行程，屬設計邊界而非可重現缺陷。
