**Task ID:** PR-942-review
**From:** 推進器（review-start.sh，自動）
**To:** review（非常駐 tab）
**Background:** 任務 SA-348 的 PR #942（swe 分支 `SA-348-swe-20262573`）等 review（作者、審查者、合併者分開：你只審，合併由 platform 經腳本或使用者執行）。CI 的 build／test／lint 與 merge-guard 由腳本另外判定。你的判定決定是否合入 main：PASS → platform 以腳本用 merge commit 合併（碰資源類／策略面則改由使用者在 GitHub 合併）；FAIL → 退回該任務在原分支修正後重推。
**PR head：** 25003b4e8515fce8fe070366429365cbe39bae63
**Scope:** 只審查、只讀。你只有 Read／Grep／Glob 與 Edit（權限只允許 Edit 本單；其他工具與寫入一律被拒、不會詢問）；唯一可寫的是本單最後的 Reply 區。審查資料都在 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-942/。review tab 不需回報 AGENTS.md hash（非常駐工具角色）。

## 本批任務
| Task ID | 合併單（含驗收條件） | 任務完整 diff（依序讀完） | 新增／刪除行 |
|---|---|---|---|
| SA-348 | /home/ubuntu/Workspace/oh-my-moda/handoff/SA-348-merge-platform.md | /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-942/PR.diff | 916／124 |

**Steps:**（每步用真的 tool 呼叫；不載入其他 skill）
1. Read /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-942/checks.md 與 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-942/files.txt：記下自動檢查列出的項目與改了哪些檔。
2. Read 上表的 PR 紀錄（swe 寫的說明與驗收條件、REQ 編號）；有 REQ 編號就用 Grep（pattern `REQ-<編號>`，path /home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/requirements/sa，files_with_matches）找到檔案後 Read 其功能描述與驗收條件。
3. Read 上表列出的 diff 檔，全部讀完（檔案長就用 offset 分段讀到結尾）。
4. 核對：改動是否符合驗收條件與 REQ；有無明顯正確性 bug（邏輯錯、panic／unwrap 於使用者輸入、錯誤被吞掉）、刪掉既有行為、與任務無關的改動、改 scripts／hooks、備份暫存檔、巢狀重複目錄、crates/ 外不會編譯的 .rs、憑證。不確定是否為缺陷 → 寫進 Reply 的「**備註：**」區並判 PASS，不列 FAIL。以「測試會失敗」作為 FAIL 理由前，先查同一 head 的 CI 結果；CI 已顯示該測試 PASS，則不得以此為 FAIL 理由；CI 尚未跑完則等 CI 結果。
5. 用 Edit 在本單最後一行（Reply 標題行，括號註明判定寫在此行之後）之後寫判定（old_string＝Read 本單取得的最後一行，逐字複製；全檔只有它是完整的標題行）。格式：「**Head：** <PR head 40 位>」下一行「**Review：** PASS」或「**Review：** FAIL」（全單各一行、不放在 ``` 區塊或 > 引用內）；FAIL 時每個有問題的任務一行「- <TaskID>｜實作缺陷｜<理由>」或「- <TaskID>｜需求待釐清｜<理由>」（沒問題的任務不列，摘要寫成一般段落、不用清單符號）；判定標準：只有可重現的缺陷（寫出輸入／狀態→錯誤結果與 file:line）、未達成的驗收條件（引用條文）、安全或資料遺失問題、違反產品原則或 CI 必要規範、會讓流程腳本讀錯的文件內容（例：合併衝突標記）才 FAIL；其餘（文件小錯、設計取捨、既存問題、推測性風險）寫在 Reply 最後的「**備註：**」區（每條一行「- …」，不用 ｜ 格式）並判 PASS。宣稱「缺少／未列」前須 Grep 查證（含交接單與同號的多個 REQ 檔）。。Head 照抄 `25003b4e8515fce8fe070366429365cbe39bae63`（40 位，不可縮短）。要改判定就 Edit 原有的兩行，不要再加一組。
6. Read /home/ubuntu/Workspace/oh-my-moda/handoff/PR-942-review.md（offset 用最後 20 行）確認判定格式正確。完成後本輪結束：不 prompt 任何人；推進器讀到判定會自動處理並關本 tab。

## Reply（review 判定寫在此行之後）
**Head：** 25003b4e8515fce8fe070366429365cbe39bae63
**Review：** PASS

SA-348（PR #942，head 25003b4e8515fce8fe070366429365cbe39bae63）：批次 1a 僅載入與保存外掛 hook，不執行。逐條核對 REQ-311 批次 1a 適用條款，未發現可重現缺陷，未達成驗收條件亦無。FR-311-01 來源：plugin/hooks/load.rs:392 先讀 hooks/hooks.json，再讀 manifest 第一個含 `hooks` 鍵的清單；支援物件、./ 路徑、兩者混成陣列；同一檔只讀一次（load.rs:460）；同事件／同 matcher／內容完全相同者僅留第一個（load.rs:556）。FR-311-02 只有 hook 的外掛：plugin.rs discover 以 hooks::present 判定「有內容」，無技能但有 hook 仍可載入、安裝、驗證；技能與 hook 皆空才回「找不到內容」。FR-311-03 技能同名：plugin/loading.rs:972 逐技能略過衝突者、保留其餘；cli session_plugins.rs 已移除整包略過，已安裝外掛的非衝突技能照常載入。FR-311-05 .zip：plugin.rs:99 apply_entry_mode `(mode & 0o777) | 0o600`，setuid/setgid/sticky 去除、擁有者可讀寫、符號連結不套用；extract_tests.rs 驗證 0755/04755→0755、0444→0644。FR-311-22／23 載入失敗：PreToolUse／PermissionRequest 格式或類型錯誤、事件寫在 hooks 鍵之外、manifest 路徑非 ./ 開頭、hooks 型別錯誤 → 整個外掛不載入（--plugin-dir／plugin install 失敗、exit 1、不寫入登錄檔）；其餘錯誤僅略過該筆並以「檔案、原因、它的 hook 沒有執行」警告 stderr，不回顯 command／url／args／headers（sa348_load_hooks.rs 以 SA348-SECRET-COMMAND 與 sk-fake-secret 驗證）。FR-311-24 路徑：hooks/load.rs manifest_file 要求 ./ 開頭並 canonicalize 後在外掛目錄內；hooks/hooks.json 不做越界檢查、符號連結照常載入。D-201：loading.rs:990 warning(hook_count, name) 保留；print_once:942 使同一外掛相同原因只印一次。plugin validate 與載入共用 hooks::manifest_file（plugin.rs:137、hooks/load.rs:350）；check.rs 訊息不含 hook 內容（NFR-153-06）。

CI：`test --lib oh-my-moda-agent plugin` PASS（run 52386777822）；`sa348_` PASS（run 52387033509）；`d201_` PASS（run 52387370675）。`plugin` 119 passed／4 failed，4 失敗為 quick runner 無 socat（d263／d267 系列），lead 已核對，與本 PR 無關。

**備註：**
- FR-311-13（不支援事件／類型／if／async 逐項警告）、執行端、安裝與升級告知、信任與政策留給批次 1b；本批 hook 不生效，D-201 警告保留，文件已說明（docs/notes/swe/SA-348.md 1b 交給事項 1～5）。
- `discover`／`check_loadable` 將 hook 致命錯誤視為整個外掛載入失敗（exit 1），與 `plugin validate` 的 per-item `hooks::check` 分工已在文件說明，非回歸。
- 既知非本批問題：tool_render.rs inline 測試超標（124 > 30）；main CI 僅改文件的 run 可能不跑 cargo test，均不影響本判定。
