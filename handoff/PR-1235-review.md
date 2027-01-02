**Task ID:** PR-1235-review
**From:** 推進器（review-start.sh，自動）
**To:** review（非常駐 tab）
**Background:** 任務 D-396 的 PR #1235（swe 分支 `D-396-swe-20263069`）等 review（作者、審查者、合併者分開：你只審，合併由 platform 經腳本或使用者執行）。CI 的 build／test／lint 與 merge-guard 由腳本另外判定。你的判定決定是否合入 main：PASS → platform 以腳本用 merge commit 合併（碰資源類／策略面則改由使用者在 GitHub 合併）；FAIL → 退回該任務在原分支修正後重推。
**PR head：** 8fd71032d2a27dd13c82172eaef26cba2af5d220
**Scope:** 只審查、只讀。你只有 Read／Grep／Glob 與 Edit（權限只允許 Edit 本單；其他工具與寫入一律被拒、不會詢問）；唯一可寫的是本單最後的 Reply 區。審查資料都在 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-1235/。review tab 不需回報 AGENTS.md hash（非常駐工具角色）。

## 本批任務
| Task ID | 合併單（含驗收條件） | 任務完整 diff（依序讀完） | 新增／刪除行 |
|---|---|---|---|
| D-396 | /home/ubuntu/Workspace/oh-my-moda/handoff/D-396-merge-platform.md | /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-1235/PR.diff | 324／22 |

**Steps:**（每步用真的 tool 呼叫；不載入其他 skill）
1. Read /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-1235/checks.md 與 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-1235/files.txt：記下自動檢查列出的項目與改了哪些檔。
2. Read 上表的 PR 紀錄（swe 寫的說明與驗收條件、REQ 編號）；有 REQ 編號就用 Grep（pattern `REQ-<編號>`，path /home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/requirements/sa，files_with_matches）找到檔案後 Read 其功能描述與驗收條件。
3. Read 上表列出的 diff 檔，全部讀完（檔案長就用 offset 分段讀到結尾）。
4. 核對：改動是否符合驗收條件與 REQ；有無明顯正確性 bug（邏輯錯、panic／unwrap 於使用者輸入、錯誤被吞掉）、刪掉既有行為、與任務無關的改動、改 scripts／hooks、備份暫存檔、巢狀重複目錄、crates/ 外不會編譯的 .rs、憑證。不確定是否為缺陷 → 寫進 Reply 的「**備註：**」區並判 PASS，不列 FAIL。以「測試會失敗」作為 FAIL 理由前，先查同一 head 的 CI 結果；CI 已顯示該測試 PASS，則不得以此為 FAIL 理由；CI 尚未跑完則等 CI 結果。
5. 用 Edit 在本單最後一行（Reply 標題行，括號註明判定寫在此行之後）之後寫判定（old_string＝Read 本單取得的最後一行，逐字複製；全檔只有它是完整的標題行）。格式：「**Head：** <PR head 40 位>」下一行「**Review：** PASS」或「**Review：** FAIL」（全單各一行、不放在 ``` 區塊或 > 引用內）；FAIL 時每個有問題的任務一行「- <TaskID>｜實作缺陷｜<理由>」或「- <TaskID>｜需求待釐清｜<理由>」（沒問題的任務不列，摘要寫成一般段落、不用清單符號）；判定標準：只有可重現的缺陷（寫出輸入／狀態→錯誤結果與 file:line）、未達成的驗收條件（引用條文）、安全或資料遺失問題、違反產品原則或 CI 必要規範、會讓流程腳本讀錯的文件內容（例：合併衝突標記）才 FAIL；其餘（文件小錯、設計取捨、既存問題、推測性風險）寫在 Reply 最後的「**備註：**」區（每條一行「- …」，不用 ｜ 格式）並判 PASS。宣稱「缺少／未列」前須 Grep 查證（含交接單與同號的多個 REQ 檔）。。Head 照抄 `8fd71032d2a27dd13c82172eaef26cba2af5d220`（40 位，不可縮短）。要改判定就 Edit 原有的兩行，不要再加一組。
6. Read /home/ubuntu/Workspace/oh-my-moda/handoff/PR-1235-review.md（offset 用最後 20 行）確認判定格式正確。完成後本輪結束：不 prompt 任何人；推進器讀到判定會自動處理並關本 tab。

## Reply（review 判定寫在此行之後）

**Head：** 8fd71032d2a27dd13c82172eaef26cba2af5d220
**Review：** PASS

D-396（PR #1235）PASS，可合入 main。

審查範圍：7 檔、324 新增／22 刪除；僅 docs/notes/swe/D-396.md 與 oh-my-moda/crates/oh-my-moda-agent 下四檔，無 scripts／hooks／.claude／.github／AGENTS.md 變更，無憑證、無巢狀重複目錄、無備份暫存檔、無衝突標記（checks.md 全項通過）。

驗收條件核對：
- REQ-291 AC-291-16b：alpha、beta 各有技能 dup → 目錄兩筆 alpha:dup、beta:dup；Skill("alpha:dup")／Skill("beta:dup") 各載入自內容；Skill("dup") 回 `Unknown skill: dup. Several skills match that name: alpha:dup, beta:dup — invoke one by its full name.`，is_error=true。新增 d396_dup_skill.rs 兩項測試直接斷言上述行為。
- REQ-311 FR-311-03：只略過衝突技能，不略過整個外掛；不同外掛同名技能於目錄層並存。loading.rs 已改為以「明確載入外掛（registered == None）的裸名」為 taken，registry 外掛彼此不去重。

CI（合併單記載）：cargo check --tests QUICK PASS；d131_ 20 passed；session_plugins 4 passed（含 already_loaded_skill_wins_over_registry、enabled_plugin_is_loaded_and_disabled_is_not、missing_dir_and_missing_path_only_warn）；sa348_load_hooks 9 passed（含 L4 裸名先贏警告）；d396_dup_skill 2 passed（AC-291-16b 兩項驗收）。

**備註：**
- loading.rs 的 taken 僅納入 registered == None 的明確載入外掛技能名；若 registry 外掛先於命令列外掛載入，後方同名技能不會被去重，「明確載入者優先」與載入順序相關，本 PR 未測該順序；屬設計取捨／推測性風險，非可重現缺陷，不列為 FAIL。
- AC-291-16b 尚提及 `/dup` 裸名載入 --plugin-dir 順序在前者，屬 slash 指令既有行為，本 PR 未變更；本 PR 以 Skill 工具裸名歧義回報驗收。
