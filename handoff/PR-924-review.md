**Task ID:** PR-924-review
**From:** 推進器（review-start.sh，自動）
**To:** review（非常駐 tab）
**Background:** 任務 SA-035 的 PR #924（swe 分支 `SA-035-swe-20262539`）等 review（作者、審查者、合併者分開：你只審，合併由 platform 經腳本或使用者執行）。CI 的 build／test／lint 與 merge-guard 由腳本另外判定。你的判定決定是否合入 main：PASS → platform 以腳本用 merge commit 合併（碰資源類／策略面則改由使用者在 GitHub 合併）；FAIL → 退回該任務在原分支修正後重推。
**PR head：** f5ac8cd561320e4c27a2d6f86f5a5edcd42802e0
**Scope:** 只審查、只讀。你只有 Read／Grep／Glob 與 Edit（權限只允許 Edit 本單；其他工具與寫入一律被拒、不會詢問）；唯一可寫的是本單最後的 Reply 區。審查資料都在 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-924/。review tab 不需回報 AGENTS.md hash（非常駐工具角色）。

## 本批任務
| Task ID | 合併單（含驗收條件） | 任務完整 diff（依序讀完） | 新增／刪除行 |
|---|---|---|---|
| SA-035 | /home/ubuntu/Workspace/oh-my-moda/handoff/SA-035-merge-platform.md | /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-924/PR.diff | 881／50 |

**Steps:**（每步用真的 tool 呼叫；不載入其他 skill）
1. Read /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-924/checks.md 與 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-924/files.txt：記下自動檢查列出的項目與改了哪些檔。
2. Read 上表的 PR 紀錄（swe 寫的說明與驗收條件、REQ 編號）；有 REQ 編號就用 Grep（pattern `REQ-<編號>`，path /home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/requirements/sa，files_with_matches）找到檔案後 Read 其功能描述與驗收條件。
3. Read 上表列出的 diff 檔，全部讀完（檔案長就用 offset 分段讀到結尾）。
4. 核對：改動是否符合驗收條件與 REQ；有無明顯正確性 bug（邏輯錯、panic／unwrap 於使用者輸入、錯誤被吞掉）、刪掉既有行為、與任務無關的改動、改 scripts／hooks、備份暫存檔、巢狀重複目錄、crates/ 外不會編譯的 .rs、憑證。不確定是否為缺陷 → 寫進 Reply 的「**備註：**」區並判 PASS，不列 FAIL。
5. 用 Edit 在本單最後一行（Reply 標題行，括號註明判定寫在此行之後）之後寫判定（old_string＝Read 本單取得的最後一行，逐字複製；全檔只有它是完整的標題行）。格式：「**Head：** <PR head 40 位>」下一行「**Review：** PASS」或「**Review：** FAIL」（全單各一行、不放在 ``` 區塊或 > 引用內）；FAIL 時每個有問題的任務一行「- <TaskID>｜實作缺陷｜<理由>」或「- <TaskID>｜需求待釐清｜<理由>」（沒問題的任務不列，摘要寫成一般段落、不用清單符號）；判定標準：只有可重現的缺陷（寫出輸入／狀態→錯誤結果與 file:line）、未達成的驗收條件（引用條文）、安全或資料遺失問題、違反產品原則或 CI 必要規範、會讓流程腳本讀錯的文件內容（例：合併衝突標記）才 FAIL；其餘（文件小錯、設計取捨、既存問題、推測性風險）寫在 Reply 最後的「**備註：**」區（每條一行「- …」，不用 ｜ 格式）並判 PASS。宣稱「缺少／未列」前須 Grep 查證（含交接單與同號的多個 REQ 檔）。。Head 照抄 `f5ac8cd561320e4c27a2d6f86f5a5edcd42802e0`（40 位，不可縮短）。要改判定就 Edit 原有的兩行，不要再加一組。
6. Read /home/ubuntu/Workspace/oh-my-moda/handoff/PR-924-review.md（offset 用最後 20 行）確認判定格式正確。完成後本輪結束：不 prompt 任何人；推進器讀到判定會自動處理並關本 tab。

## Reply（review 判定寫在此行之後）
**Head：** f5ac8cd561320e4c27a2d6f86f5a5edcd42802e0
**Review：** PASS

判定摘要：任務 SA-035 第 1 段（PR #924，head f5ac8cd56…802e0）審查範圍為 FR-035-01／02／03／04／08 與 AC-035-01、04～09、17～19，外加 `--agents-file` 過渡期 deprecation（REQ-035 OQ-1 PM 裁決 B），與 SA-035-merge-platform.md 及任務交接單範圍一致，未擴散至第 2 段（FR-035-05／06／07／09，AC-035-02／10～16／20）。16 個檔變更，881 增／50 刪；checks.md 確認無 crates/ 外不可編譯的 .rs、無巢狀重複目錄、無備份／暫存檔、無衝突標記、無憑證；未觸碰 scripts/py/pr_policy.py（資源／策略面不在此 PR，合併後不需由使用者在 GitHub 人工合併）。

實作核對：新模組 `crates/oh-my-moda-agent/src/subagent/definitions.rs` 集中 `--agents` 判讀與驗證（純本地，不發網路請求；錯誤僅寫 stderr，符合 NFR-035-01／02），六處呼叫處（interactive.rs:249、default.rs:385、agent_prompt.rs:32、session/mod.rs:35、subagent/mod.rs:19、subagent/create.rs:6）統一走 `load_agents`/`apply_agents_load`；`--safe-mode` 六處皆略過（AC-035-19）；`-p` stream-json `system/init` 增 `agents` 欄位（AC-035-01）；錯誤訊息對標 CC `Invalid --agents configuration`（逐欄 schema、`<名>: agent names must not start with '-'`、`invalid JSON:`、`file not found` 絕對路徑、互動模式 t27 訊息、超過 20 行印 `…and N more`）。載入失敗於 agent_prompt.rs 不提前 exit 1，交由 `resolve_agent` 回報 `agent not found` 並以 1 結束，不送模型請求，符合既有 sa217 預期與 AC-035-10 風格；`--agents-file` 與 ommd 舊陣列／單一物件格式於 stderr 印一次 deprecation、exit 0、不登記（OQ-1）。

本機測試結果依 PR 說明：`cargo test -p oh-my-moda-cli --test it sa035_` 12 passed／0 failed，`sa217_` 10 passed／0 failed（共 22/22），`cargo check --tests` 與 `module_lint` 均 OK；scripts/module-baseline.json 兩行行數與本次編輯一致。未發現可重現缺陷（無輸入／狀態→錯誤結果的 file:line）、未達成的驗收條件、安全或資料遺失問題，亦無與任務無關的改動；判 PASS。

**備註：**
- sa035_agents.rs 設 OMMD_SETTINGS_FILE 後隨即 env_remove（diff 約 843～844 列），實際未傳遞該設定檔，測試以預設空設定跑；不影響本段判定，屬測試內部觀察，非缺陷。
- REQ-035-agent.md AC-035-07 原文寫舊格式陣列 exit 1，但經 OQ-1 PM 裁決 B 改為過渡期 exit 0＋deprecation；本段以 OQ-1 為準（測試 ac035_07 亦同），建議下次 REQ-035 修訂時補寫 AC-035-07（REQ-035 已列為「補寫」，SA-035 筆記同載）。
- 第 2 段（--agent 主會話套用、設定鍵 agent、permissionMode／initialPrompt 等）留待後續派工，不列為本 PR 缺陷。
