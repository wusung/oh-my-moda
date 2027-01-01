**Task ID:** PR-1189-review
**From:** 推進器（review-start.sh，自動）
**To:** review（非常駐 tab）
**Background:** 任務 D-375 的 PR #1189（swe 分支 `D-375-swe-20262792`）等 review（作者、審查者、合併者分開：你只審，合併由 platform 經腳本或使用者執行）。CI 的 build／test／lint 與 merge-guard 由腳本另外判定。你的判定決定是否合入 main：PASS → platform 以腳本用 merge commit 合併（碰資源類／策略面則改由使用者在 GitHub 合併）；FAIL → 退回該任務在原分支修正後重推。
**PR head：** 9908490ec25c42e90ac14f7e6ce1c75146870f69
**Scope:** 只審查、只讀。你只有 Read／Grep／Glob 與 Edit（權限只允許 Edit 本單；其他工具與寫入一律被拒、不會詢問）；唯一可寫的是本單最後的 Reply 區。審查資料都在 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-1189/。review tab 不需回報 AGENTS.md hash（非常駐工具角色）。

## 本批任務
| Task ID | 合併單（含驗收條件） | 任務完整 diff（依序讀完） | 新增／刪除行 |
|---|---|---|---|
| D-375 | /home/ubuntu/Workspace/oh-my-moda/handoff/D-375-merge-platform.md | /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-1189/PR.part-00.diff /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-1189/PR.part-01.diff | 1013／103 |

**Steps:**（每步用真的 tool 呼叫；不載入其他 skill）
1. Read /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-1189/checks.md 與 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-1189/files.txt：記下自動檢查列出的項目與改了哪些檔。
2. Read 上表的 PR 紀錄（swe 寫的說明與驗收條件、REQ 編號）；有 REQ 編號就用 Grep（pattern `REQ-<編號>`，path /home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/requirements/sa，files_with_matches）找到檔案後 Read 其功能描述與驗收條件。
3. Read 上表列出的 diff 檔，全部讀完（檔案長就用 offset 分段讀到結尾）。
4. 核對：改動是否符合驗收條件與 REQ；有無明顯正確性 bug（邏輯錯、panic／unwrap 於使用者輸入、錯誤被吞掉）、刪掉既有行為、與任務無關的改動、改 scripts／hooks、備份暫存檔、巢狀重複目錄、crates/ 外不會編譯的 .rs、憑證。不確定是否為缺陷 → 寫進 Reply 的「**備註：**」區並判 PASS，不列 FAIL。以「測試會失敗」作為 FAIL 理由前，先查同一 head 的 CI 結果；CI 已顯示該測試 PASS，則不得以此為 FAIL 理由；CI 尚未跑完則等 CI 結果。
5. 用 Edit 在本單最後一行（Reply 標題行，括號註明判定寫在此行之後）之後寫判定（old_string＝Read 本單取得的最後一行，逐字複製；全檔只有它是完整的標題行）。格式：「**Head：** <PR head 40 位>」下一行「**Review：** PASS」或「**Review：** FAIL」（全單各一行、不放在 ``` 區塊或 > 引用內）；FAIL 時每個有問題的任務一行「- <TaskID>｜實作缺陷｜<理由>」或「- <TaskID>｜需求待釐清｜<理由>」（沒問題的任務不列，摘要寫成一般段落、不用清單符號）；判定標準：只有可重現的缺陷（寫出輸入／狀態→錯誤結果與 file:line）、未達成的驗收條件（引用條文）、安全或資料遺失問題、違反產品原則或 CI 必要規範、會讓流程腳本讀錯的文件內容（例：合併衝突標記）才 FAIL；其餘（文件小錯、設計取捨、既存問題、推測性風險）寫在 Reply 最後的「**備註：**」區（每條一行「- …」，不用 ｜ 格式）並判 PASS。宣稱「缺少／未列」前須 Grep 查證（含交接單與同號的多個 REQ 檔）。。Head 照抄 `9908490ec25c42e90ac14f7e6ce1c75146870f69`（40 位，不可縮短）。要改判定就 Edit 原有的兩行，不要再加一組。
6. Read /home/ubuntu/Workspace/oh-my-moda/handoff/PR-1189-review.md（offset 用最後 20 行）確認判定格式正確。完成後本輪結束：不 prompt 任何人；推進器讀到判定會自動處理並關本 tab。

## Reply（review 判定寫在此行之後）
**Head：** 9908490ec25c42e90ac14f7e6ce1c75146870f69
**Review：** PASS

D-375（PR #1189）判定為 PASS。全部 25 個改動檔與 files.txt 一致；未改 scripts／hooks／.claude／.github／AGENTS.md；無巢狀重複目錄、備份／暫存檔、衝突標記；crates/ 外僅為文件與重現資料（docs/notes/swe/D-375、docs/usage.md），docs/usage.md:4847 的「私密金鑰」命中為既有 mTLS 環境變數說明的空白行，非憑證，亦不在本單改動行內。本單未引用 REQ 編號，requirements 目錄亦無 D-375 相關需求文件，無需另查驗收條文。

核心改動 `crates/oh-my-moda-config/src/file_update/in_place.rs`（新檔）：`overwrite` 以同一 inode 原地覆寫既有檔（連結寫入目標、連結保留），缺失時回 `false` 交由呼叫端以暫存檔＋rename 建立；寫入前檢查目標目錄寫入權限，不可寫則回 `PermissionDenied`，保留「寫入失敗→原檔不變」（目錄唯讀、暫存路徑被目錄佔據均回報錯誤而不寫入）；持共享 `flock`（與沙箱佔位者共存、擋住佔位釋放的排他鎖）並以 OFD 記錄鎖序列化寫入者，寫入失敗時寫回舊內容並 sync_all；等鎖期間檔案被刪除或換掉則重新開啟，仍缺失則回 `false`，不寫入已刪除的檔。其餘 9 個寫入點（auth/store、notebook_edit、auto_mode/reset、mcp config entry_edit、mcp local_choices、plugin hook_notice、plugin state、file_update replace_if_unchanged、local_rules write_file）均改為先原地寫入、檔案不存在時才退回暫存檔＋rename；讀取方以 `credentials::read_complete` 在內容非完整 JSON 時重讀一次，容錯並行原地寫入。新增單元測試與 d375_in_place 整合測試覆寫失敗回復、執行中沙箱保護不消失、inode 不變等情境；新增 Lock 與記錄鎖競爭測試。

驗收條件皆已通過（d263 更新失敗保留版本與檔案、d276 不可寫註冊檔回滾、sa344 失敗寫入保留檔案、ommd claude_json 失敗寫入保留原檔；`cargo-limit.sh check -p oh-my-moda-config -p oh-my-moda-cli --tests` 與 `module_lint.py` 皆 QUICK PASS），CI 在同一 head 已顯示 PASS，不得以「測試會失敗」列為 FAIL 理由。未發現明顯正確性 bug、刪除既有行為或與任務無關的改動。

**備註：**
- notebook_edit::save 對不存在的路徑會回錯誤而非建立新檔，但該函式先前已以 canonicalize() 開啟同一路徑，行為無實際退化。
- in_place 的目錄可寫檢查僅看擁有者寫入位元，以 root 或持 CAP_DAC_OVERRIDE 的行程執行時不適用，屬既知邊界，不影響本單判定。
