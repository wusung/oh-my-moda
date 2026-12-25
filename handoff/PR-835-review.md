**Task ID:** PR-835-review
**From:** 推進器（review-start.sh，自動）
**To:** review（非常駐 tab）
**Background:** coordinator 的基礎設施 PR #835（分支 `pr/tla-swe-lifecycle`）等 review（作者、審查者、合併者分開：你只審，合併由 platform 經腳本或使用者執行）。你的判定決定是否合入 main：PASS → platform 以腳本用 merge commit 合併（碰資源類／策略面則改由使用者在 GitHub 合併）；FAIL → 退回 coordinator 修正後重推。
**PR head：** dc022bec1ffffd7a3bf56fc460d7e2c0896e826c
**Scope:** 只審查、只讀。你只有 Read／Grep／Glob 與 Edit（權限只允許 Edit 本單；其他工具與寫入一律被拒、不會詢問）；唯一可寫的是本單最後的 Reply 區。審查資料都在 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-835/。review tab 不需回報 AGENTS.md hash（非常駐工具角色）。

## 本批任務
| Task ID | 合併單（含驗收條件） | 任務完整 diff（依序讀完） | 新增／刪除行 |
|---|---|---|---|
| —（pr/* 沒有任務） | — | /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-835/PR.diff | 1219／12 |

**Steps:**（每步用真的 tool 呼叫；不載入其他 skill）
1. Read /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-835/checks.md 與 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-835/files.txt：記下自動檢查列出的項目與改了哪些檔。
2. Read /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-835/files.txt 的 commit 清單，記下本 PR 宣稱要做的事；需要時 Read repo 內相關的 reference 檔（/home/ubuntu/Workspace/oh-my-moda/.claude/skills/oh-my-moda-workflow/reference/）。
3. Read 上表列出的 diff 檔，全部讀完（檔案長就用 offset 分段讀到結尾）。
4. 核對：改動是否達成 commit 宣稱的目的；有無明顯正確性 bug（邏輯錯、錯誤被吞掉、引號／跳脫錯誤）、刪掉既有行為、無關改動、繞過防護（hooks、git-guard、merge-guard、權限設定）、憑證或憑證路徑外洩、流程改動未同步更新 reference 檔、備份暫存檔。不確定是否為缺陷 → 寫進 Reply 的「**備註：**」區並判 PASS，不列 FAIL。
5. 用 Edit 在本單最後一行（Reply 標題行，括號註明判定寫在此行之後）之後寫判定（old_string＝Read 本單取得的最後一行，逐字複製；全檔只有它是完整的標題行）。格式：「**Head：** <PR head 40 位>」下一行「**Review：** PASS」或「**Review：** FAIL」（全單各一行、不放在 ``` 區塊或 > 引用內）；FAIL 時每個問題一行「- <檔案>｜實作缺陷｜<理由>」或「- <檔案>｜需求待釐清｜<理由>」（沒問題的不列，摘要寫成一般段落、不用清單符號）；判定標準：只有可重現的缺陷（寫出輸入／狀態→錯誤結果與 file:line）、未達成的驗收條件（引用條文）、安全或資料遺失問題、違反產品原則或 CI 必要規範、會讓流程腳本讀錯的文件內容（例：合併衝突標記）才 FAIL；其餘（文件小錯、設計取捨、既存問題、推測性風險）寫在 Reply 最後的「**備註：**」區（每條一行「- …」，不用 ｜ 格式）並判 PASS。宣稱「缺少／未列」前須 Grep 查證（含交接單與同號的多個 REQ 檔）。。Head 照抄 `dc022bec1ffffd7a3bf56fc460d7e2c0896e826c`（40 位，不可縮短）。要改判定就 Edit 原有的兩行，不要再加一組。
6. Read /home/ubuntu/Workspace/oh-my-moda/handoff/PR-835-review.md（offset 用最後 20 行）確認判定格式正確。完成後本輪結束：不 prompt 任何人；推進器讀到判定會自動處理並關本 tab。

## Reply（review 判定寫在此行之後）
**Head：** dc022bec1ffffd7a3bf56fc460d7e2c0896e826c
**Review：** PASS

已讀完整份 diff，改動與 3 個 commit 宣稱一致：名額改為鎖內檢查加預約；關 tab 前重查 agent 狀態；保留 Redo 名額；名額檢查故障時的訊息與「名額已滿」分開。靜態核對了下列相容性，未發現缺陷：swe_close／park_wait 既有測試的 herdr 替身、swe-fix-start 沙盒測試的假 tab list、hooks-test 新增的「tab list 非 JSON」案例（swe_tab_label.py 放行後由 swe_slot.py 擋下）。自動檢查列出的 hooks-test.sh:813-814 不是本 PR 新增內容（diff 內查無 master 字樣）。本 tab 只讀，未執行任何測試或 TLC。

**備註：**
- scripts/hooks/herdr-prompt-guard.sh 的 check_cap：有 Redo 待派且沒有 swe 在做 Redo 時，lead 的任何 swe 派工都拿不到最後一個名額，包含停放接續、衝突處理與手動派該 Redo；scripts/formal/README.md 的 ReserveKept 只描述「派 Pending」。
- scripts/formal/SweLifecycle.tla 的 LeadResume 只檢查 HasCap、沒有套用 TakesReserve，與上述 hook 行為不一致；ParkedResumes 的活性檢查（RedoTasks 為空）不涵蓋此情境。
- swe_slot.py 預約成立後，若同一 Bash 指令被其他 hook 擋下或建 worktree／tab 失敗，名額仍會被佔到 60 秒過期。
- scripts/tests/test_swe_lifecycle_tla.py 的 test_cli_exit_codes 倒數第二個斷言用 list 包兩次呼叫後只取第一個，寫法多餘（第二個呼叫由最後一行另行斷言）。
