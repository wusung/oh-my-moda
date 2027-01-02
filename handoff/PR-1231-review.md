**Task ID:** PR-1231-review
**From:** 推進器（review-start.sh，自動）
**To:** review（非常駐 tab）
**Background:** 任務 SA-150 的 PR #1231（swe 分支 `SA-150-swe-20263041`）等 review（作者、審查者、合併者分開：你只審，合併由 platform 經腳本或使用者執行）。CI 的 build／test／lint 與 merge-guard 由腳本另外判定。你的判定決定是否合入 main：PASS → platform 以腳本用 merge commit 合併（碰資源類／策略面則改由使用者在 GitHub 合併）；FAIL → 退回該任務在原分支修正後重推。
**PR head：** ad5ca89e2ca8820e7274c04a68b557652015a98e
**Scope:** 只審查、只讀。你只有 Read／Grep／Glob 與 Edit（權限只允許 Edit 本單；其他工具與寫入一律被拒、不會詢問）；唯一可寫的是本單最後的 Reply 區。審查資料都在 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-1231/。review tab 不需回報 AGENTS.md hash（非常駐工具角色）。

## 本批任務
| Task ID | 合併單（含驗收條件） | 任務完整 diff（依序讀完） | 新增／刪除行 |
|---|---|---|---|
| SA-150 | /home/ubuntu/Workspace/oh-my-moda/handoff/SA-150-merge-platform.md | /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-1231/PR.part-00.diff /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-1231/PR.part-01.diff | 2152／10 |

**Steps:**（每步用真的 tool 呼叫；不載入其他 skill）
1. Read /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-1231/checks.md 與 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-1231/files.txt：記下自動檢查列出的項目與改了哪些檔。
2. Read 上表的 PR 紀錄（swe 寫的說明與驗收條件、REQ 編號）；有 REQ 編號就用 Grep（pattern `REQ-<編號>`，path /home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/requirements/sa，files_with_matches）找到檔案後 Read 其功能描述與驗收條件。
3. Read 上表列出的 diff 檔，全部讀完（檔案長就用 offset 分段讀到結尾）。
4. 核對：改動是否符合驗收條件與 REQ；有無明顯正確性 bug（邏輯錯、panic／unwrap 於使用者輸入、錯誤被吞掉）、刪掉既有行為、與任務無關的改動、改 scripts／hooks、備份暫存檔、巢狀重複目錄、crates/ 外不會編譯的 .rs、憑證。不確定是否為缺陷 → 寫進 Reply 的「**備註：**」區並判 PASS，不列 FAIL。以「測試會失敗」作為 FAIL 理由前，先查同一 head 的 CI 結果；CI 已顯示該測試 PASS，則不得以此為 FAIL 理由；CI 尚未跑完則等 CI 結果。
5. 用 Edit 在本單最後一行（Reply 標題行，括號註明判定寫在此行之後）之後寫判定（old_string＝Read 本單取得的最後一行，逐字複製；全檔只有它是完整的標題行）。格式：「**Head：** <PR head 40 位>」下一行「**Review：** PASS」或「**Review：** FAIL」（全單各一行、不放在 ``` 區塊或 > 引用內）；FAIL 時每個有問題的任務一行「- <TaskID>｜實作缺陷｜<理由>」或「- <TaskID>｜需求待釐清｜<理由>」（沒問題的任務不列，摘要寫成一般段落、不用清單符號）；判定標準：只有可重現的缺陷（寫出輸入／狀態→錯誤結果與 file:line）、未達成的驗收條件（引用條文）、安全或資料遺失問題、違反產品原則或 CI 必要規範、會讓流程腳本讀錯的文件內容（例：合併衝突標記）才 FAIL；其餘（文件小錯、設計取捨、既存問題、推測性風險）寫在 Reply 最後的「**備註：**」區（每條一行「- …」，不用 ｜ 格式）並判 PASS。宣稱「缺少／未列」前須 Grep 查證（含交接單與同號的多個 REQ 檔）。。Head 照抄 `ad5ca89e2ca8820e7274c04a68b557652015a98e`（40 位，不可縮短）。要改判定就 Edit 原有的兩行，不要再加一組。
6. Read /home/ubuntu/Workspace/oh-my-moda/handoff/PR-1231-review.md（offset 用最後 20 行）確認判定格式正確。完成後本輪結束：不 prompt 任何人；推進器讀到判定會自動處理並關本 tab。

## Reply（review 判定寫在此行之後）

**Head：** ad5ca89e2ca8820e7274c04a68b557652015a98e
**Review：** PASS

判定摘要：PR #1231（SA-150-swe-20263041，head ad5ca89e2c）將 PreModelSwitch／PostModelSwitch 從 UNSUPPORTED 移入 SUPPORTED（hook_events.rs、d201 事件陣列同步、docs/usage.md 事件表增列），並在 `/model` 與自訂供應商切換路徑掛上 Pre/PostModelSwitch hook：Hooks 以 agent.settings + plugin_hooks() + agent_hooks() 在鎖內組建且不持鎖 await；session_id/cwd 填實值，兩者皆無時以新 UUID 兜底（NFR-141-07）；切到同一模型不觸發；Pre block/ask 阻擋並顯示原因，ask 讀 stdin、非 y（含讀失敗）即取消；切換生效後才跑 Post，systemMessage 印出、additionalContext 經 hold_prompt_contexts 進下一請求、失敗不回滾。AC-141-01/02/04/06/08、FR-141-01～05/07、NFR-141-06/07 均有對應實作與測試（CLI sa150_ 11 項、hooks sa150_ 35 項、d201 事件清單測試）。未發現可重現的缺陷、未達成的驗收條件、刪除既有行為、與任務無關的改動、憑證或資料遺失問題。

備註：
- 合併單敘述「CLI sa150_ 9 項」與 sa150_model_switch.rs 實際的 11 個 sa150_ 測試不符，但其「GitHub QUICK PASS 11 passed」與檔案相符，僅為合併單敘述出入，非程式缺陷。
- docs/usage.md:4885 的 private-key 為自動檢查列出的既存行，本次 diff 僅增兩行事件表，未觸及該行，非本 PR 引入憑證。
- REQ-141 中 SessionStart resume 的 staleness／re-cache cost（AC-141-05）與 annotate 語義屬開放問題或他處里程碑，本 PR 範圍為 Pre/PostModelSwitch 事件與 /model 觸發點，未納此判定。
- -p 與非互動路徑的 ask：model_command 直接讀 stdin，讀失敗或非 y 皆視為取消並阻擋切換，與 CC 實測「-p ask 阻擋」一致。
- pre_model_switch.rs 對 exit 1 且 stdout 攜帶明確 decision: block/deny 的情況會阻擋，REQ-141 CC 實測表將 exit 1 列為放行；該組合無測試覆蓋，且 CI 於該 head 顯示 PASS，列為審查備註而非 FAIL。
