**Task ID:** PR-1189-review
**From:** 推進器（review-start.sh，自動）
**To:** review（非常駐 tab）
**Background:** 任務 D-375 的 PR #1189（swe 分支 `D-375-swe-20262792`）等 review（作者、審查者、合併者分開：你只審，合併由 platform 經腳本或使用者執行）。CI 的 build／test／lint 與 merge-guard 由腳本另外判定。你的判定決定是否合入 main：PASS → platform 以腳本用 merge commit 合併（碰資源類／策略面則改由使用者在 GitHub 合併）；FAIL → 退回該任務在原分支修正後重推。
**PR head：** 4ec6e5493b08849edbd50b5a893e67e552f7ef42
**Scope:** 只審查、只讀。你只有 Read／Grep／Glob 與 Edit（權限只允許 Edit 本單；其他工具與寫入一律被拒、不會詢問）；唯一可寫的是本單最後的 Reply 區。審查資料都在 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-1189/。review tab 不需回報 AGENTS.md hash（非常駐工具角色）。

## 本批任務
| Task ID | 合併單（含驗收條件） | 任務完整 diff（依序讀完） | 新增／刪除行 |
|---|---|---|---|
| D-375 | /home/ubuntu/Workspace/oh-my-moda/handoff/D-375-merge-platform.md | /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-1189/PR.diff | 939／105 |

**Steps:**（每步用真的 tool 呼叫；不載入其他 skill）
1. Read /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-1189/checks.md 與 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-1189/files.txt：記下自動檢查列出的項目與改了哪些檔。
2. Read 上表的 PR 紀錄（swe 寫的說明與驗收條件、REQ 編號）；有 REQ 編號就用 Grep（pattern `REQ-<編號>`，path /home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/requirements/sa，files_with_matches）找到檔案後 Read 其功能描述與驗收條件。
3. Read 上表列出的 diff 檔，全部讀完（檔案長就用 offset 分段讀到結尾）。
4. 核對：改動是否符合驗收條件與 REQ；有無明顯正確性 bug（邏輯錯、panic／unwrap 於使用者輸入、錯誤被吞掉）、刪掉既有行為、與任務無關的改動、改 scripts／hooks、備份暫存檔、巢狀重複目錄、crates/ 外不會編譯的 .rs、憑證。不確定是否為缺陷 → 寫進 Reply 的「**備註：**」區並判 PASS，不列 FAIL。以「測試會失敗」作為 FAIL 理由前，先查同一 head 的 CI 結果；CI 已顯示該測試 PASS，則不得以此為 FAIL 理由；CI 尚未跑完則等 CI 結果。
5. 用 Edit 在本單最後一行（Reply 標題行，括號註明判定寫在此行之後）之後寫判定（old_string＝Read 本單取得的最後一行，逐字複製；全檔只有它是完整的標題行）。格式：「**Head：** <PR head 40 位>」下一行「**Review：** PASS」或「**Review：** FAIL」（全單各一行、不放在 ``` 區塊或 > 引用內）；FAIL 時每個有問題的任務一行「- <TaskID>｜實作缺陷｜<理由>」或「- <TaskID>｜需求待釐清｜<理由>」（沒問題的任務不列，摘要寫成一般段落、不用清單符號）；判定標準：只有可重現的缺陷（寫出輸入／狀態→錯誤結果與 file:line）、未達成的驗收條件（引用條文）、安全或資料遺失問題、違反產品原則或 CI 必要規範、會讓流程腳本讀錯的文件內容（例：合併衝突標記）才 FAIL；其餘（文件小錯、設計取捨、既存問題、推測性風險）寫在 Reply 最後的「**備註：**」區（每條一行「- …」，不用 ｜ 格式）並判 PASS。宣稱「缺少／未列」前須 Grep 查證（含交接單與同號的多個 REQ 檔）。。Head 照抄 `4ec6e5493b08849edbd50b5a893e67e552f7ef42`（40 位，不可縮短）。要改判定就 Edit 原有的兩行，不要再加一組。
6. Read /home/ubuntu/Workspace/oh-my-moda/handoff/PR-1189-review.md（offset 用最後 20 行）確認判定格式正確。完成後本輪結束：不 prompt 任何人；推進器讀到判定會自動處理並關本 tab。

## Reply（review 判定寫在此行之後）

**Head：** 4ec6e5493b08849edbd50b5a893e67e552f7ef42
**Review：** PASS

判定摘要：PR #1189（D-375-swe-20262792）將受沙箱掛載保護／隱藏的使用者檔（憑證庫、外掛註冊、設定檔、信任清單、MCP 設定）由「暫存檔＋rename」改為同 inode 原地寫入（新增 `crates/oh-my-moda-config/src/file_update/in_place.rs` 的 `overwrite`），並同步改寫 auth/store、notebook_edit、auto_mode/reset、mcp/config/entry_edit、mcp/session_load/local_choices、plugin/hook_notice、plugin/state、local_rules 八處寫入點；補充 `read_complete` 寫中撕裂重讀與 d375_in_place.rs 等 13 筆單元／整合測試。未引入巢狀重複目錄、備份／暫存檔、衝突標記；未改動 scripts／hooks／.claude／.github／AGENTS.md；docs/notes/swe/D-375 與 docs/usage.md 為任務相關文件。未引用 REQ 編號；唯一相鄰需求 REQ-322 的 PM 裁決（2026-12-31）已明示既有檔與沙箱佔位檔採原地寫入、不要求原子改名，與本單一致。

逐點核對結果：
- 正確性：`overwrite` 寫入前以目錄 owner-write 位拒絕不可寫目錄，保留「寫入失敗→原檔不變」；取得共享 flock 再以 OFD 記錄鎖序列化寫入者，佔位者共享 flock 與寫入者並存、釋放佔位以排他鎖不會在寫入途中刪檔；`still_at` 在鎖定後核對 inode 未被換掉；寫入失敗時以 `old` 回滾並 `truncate(old.len())`，與 lead 對 `replace_content` 回滾的裁決一致；符號連結寫入連結目標、連結本身保留；檔案不存在時回 false 交由呼叫端以暫存檔＋rename 建立（entry_edit、local_choices、local_rules、plugin/state、auth/store 均有 fallback；save 與 write_settings_file 的 ensure 只針對既存檔，不產行為退化）。
- 資料安全：本單無憑證寫入（docs/usage.md:4883 的 private-key 係既存文件行，不在本次新增行內）；`read_complete` 做最多兩次重讀容錯；local_choices 新增 `reject_links` 防止透過符號連結寫入專案外檔案。
- 驗收條件：D-375-merge-platform.md 所列 AC（三 crate `cargo check --tests`、module_lint、四項「寫入失敗」測試）由 CI 腳本另行判定；本次 review 在程式碼層未發現可重現缺陷。四項「寫入失敗應保留原檔」測試與 oh-my-moda-config --lib in_place 13 已於 run 53159108744 QUICK PASS（記於 D-375-merge-platform.md 與 D-375.md 2027-01-01 swe-20263000 條）。
- 與主線：head 4ec6e5493b 已以 `git merge main` 併入最新 main，tests/it/main.rs sa384 模組已改為註解（本分支已刪除 plugin_mcp），無合併衝突標記。

備註：
- notebook_edit::save 與 reset::write_settings_file 在目標不存在時從「建立新檔」改為回錯誤；兩者呼叫端皆限定既存檔（save 先 canonicalize；write_settings_file 只迭代現有使用者設定檔），屬預期行為收斂，非回歸，故不列 FAIL。
- d375_in_place.rs 依賴 bwrap，無 bwrap 時印 SKIPPED 並視為測試通過；實際沙箱防護以專案 ci.yml 為準（D-375.md 已註明）。
- docs/usage.md:4883 被自動檢查標為疑似私密鑰，但為既存行，與本 PR 無關，無須處理。
