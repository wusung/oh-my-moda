**Task ID:** PR-835-review
**From:** 推進器（review-start.sh，自動）
**To:** review（非常駐 tab）
**Background:** coordinator 的基礎設施 PR #835（分支 `pr/tla-swe-lifecycle`）等 review（作者、審查者、合併者分開：你只審，合併由 platform 經腳本或使用者執行）。你的判定決定是否合入 main：PASS → platform 以腳本用 merge commit 合併（碰資源類／策略面則改由使用者在 GitHub 合併）；FAIL → 退回 coordinator 修正後重推。
**PR head：** 39d9c9600b856c0f117e53f00826e99785738e3e
**Scope:** 只審查、只讀。你只有 Read／Grep／Glob 與 Edit（權限只允許 Edit 本單；其他工具與寫入一律被拒、不會詢問）；唯一可寫的是本單最後的 Reply 區。審查資料都在 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-835/。review tab 不需回報 AGENTS.md hash（非常駐工具角色）。

## 本批任務
| Task ID | 合併單（含驗收條件） | 任務完整 diff（依序讀完） | 新增／刪除行 |
|---|---|---|---|
| —（pr/* 沒有任務） | — | /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-835/PR.diff | 1213／12 |

**Steps:**（每步用真的 tool 呼叫；不載入其他 skill）
1. Read /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-835/checks.md 與 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-835/files.txt：記下自動檢查列出的項目與改了哪些檔。
2. Read /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-835/files.txt 的 commit 清單，記下本 PR 宣稱要做的事；需要時 Read repo 內相關的 reference 檔（/home/ubuntu/Workspace/oh-my-moda/.claude/skills/oh-my-moda-workflow/reference/）。
3. Read 上表列出的 diff 檔，全部讀完（檔案長就用 offset 分段讀到結尾）。
4. 核對：改動是否達成 commit 宣稱的目的；有無明顯正確性 bug（邏輯錯、錯誤被吞掉、引號／跳脫錯誤）、刪掉既有行為、無關改動、繞過防護（hooks、git-guard、merge-guard、權限設定）、憑證或憑證路徑外洩、流程改動未同步更新 reference 檔、備份暫存檔。不確定是否為缺陷 → 寫進 Reply 的「**備註：**」區並判 PASS，不列 FAIL。
5. 用 Edit 在本單最後一行（Reply 標題行，括號註明判定寫在此行之後）之後寫判定（old_string＝Read 本單取得的最後一行，逐字複製；全檔只有它是完整的標題行）。格式：「**Head：** <PR head 40 位>」下一行「**Review：** PASS」或「**Review：** FAIL」（全單各一行、不放在 ``` 區塊或 > 引用內）；FAIL 時每個問題一行「- <檔案>｜實作缺陷｜<理由>」或「- <檔案>｜需求待釐清｜<理由>」（沒問題的不列，摘要寫成一般段落、不用清單符號）；判定標準：只有可重現的缺陷（寫出輸入／狀態→錯誤結果與 file:line）、未達成的驗收條件（引用條文）、安全或資料遺失問題、違反產品原則或 CI 必要規範、會讓流程腳本讀錯的文件內容（例：合併衝突標記）才 FAIL；其餘（文件小錯、設計取捨、既存問題、推測性風險）寫在 Reply 最後的「**備註：**」區（每條一行「- …」，不用 ｜ 格式）並判 PASS。宣稱「缺少／未列」前須 Grep 查證（含交接單與同號的多個 REQ 檔）。。Head 照抄 `39d9c9600b856c0f117e53f00826e99785738e3e`（40 位，不可縮短）。要改判定就 Edit 原有的兩行，不要再加一組。
6. Read /home/ubuntu/Workspace/oh-my-moda/handoff/PR-835-review.md（offset 用最後 20 行）確認判定格式正確。完成後本輪結束：不 prompt 任何人；推進器讀到判定會自動處理並關本 tab。

## Reply（review 判定寫在此行之後）

**Head：** 39d9c9600b856c0f117e53f00826e99785738e3e
**Review：** FAIL

- scripts/hooks/herdr-prompt-guard.sh｜實作缺陷｜`check_cap` 與 `check_rel_cap` 沒有區分 `SWE-SLOT FAIL` 與 `FULL`。重現：`herdr tab list` 失敗或輸出非 JSON（或 `.pump/swe-slot.json` 寫不進去）時執行 `herdr tab create --label swe-N`，`swe_slot` 回傳 rc 2 與 `SWE-SLOT FAIL <原因>`，`${n#SWE-SLOT FULL }` 去不掉任何字，hook 輸出「swe 已達上限 SWE-SLOT FAIL …，排隊等現有 swe…」（rel-swe 同樣）。檢查故障被報成排隊，lead 會等名額而不回報故障；這與 commit 39d9c9600「名額檢查失敗不再顯示為排隊」不符，目前只有 swe-fix-start.sh 與 swe-redo-start.sh 做了區分。修法：兩個函式比照腳本用 `case`，非 `SWE-SLOT FULL *` 時以「名額檢查失敗：…，請回報 coordinator」擋下（維持 fail-closed），並在 hooks-test.sh 補一個 FAIL 案例。

其餘部分（關 tab 前複查 agent 狀態、兩支開 tab 腳本的名額預約、既有 swe_close／park_wait 測試替身的相容性）靜態閱讀未發現阻斷問題；本次未執行測試與 TLC。

**備註：**
- `check_cap` 的 Redo 保留只看 label，分不出這個 tab 是否就是要做該 Redo：lead 手動派該 Redo 到最後一個名額也會被擋（規格 `TakesReserve` 有排除 `t \in RedoTasks`，hook 沒有）。`CAP=1` 且 swe-redo-start.sh 持續失敗（例如建 worktree 失敗）時，lead 無法以 hook 允許的方式開任何 swe tab。
- hook 在 `check_slot` 預約後，若同一次 Bash 呼叫的後續指令被擋下，已預約的名額仍保留 60 秒。
- swe-redo-start.sh 在預約後建 worktree 失敗時，預約同樣保留 60 秒，推進器每輪重試會反覆佔用。
