**Task ID:** PR-1189-review
**From:** 推進器（review-start.sh，自動）
**To:** review（非常駐 tab）
**Background:** 任務 D-375 的 PR #1189（swe 分支 `D-375-swe-20262792`）等 review（作者、審查者、合併者分開：你只審，合併由 platform 經腳本或使用者執行）。CI 的 build／test／lint 與 merge-guard 由腳本另外判定。你的判定決定是否合入 main：PASS → platform 以腳本用 merge commit 合併（碰資源類／策略面則改由使用者在 GitHub 合併）；FAIL → 退回該任務在原分支修正後重推。
**PR head：** cd841f994e96a65f47fa97aa117b63ea9959e3bf
**Scope:** 只審查、只讀。你只有 Read／Grep／Glob 與 Edit（權限只允許 Edit 本單；其他工具與寫入一律被拒、不會詢問）；唯一可寫的是本單最後的 Reply 區。審查資料都在 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-1189/。review tab 不需回報 AGENTS.md hash（非常駐工具角色）。

## 本批任務
| Task ID | 合併單（含驗收條件） | 任務完整 diff（依序讀完） | 新增／刪除行 |
|---|---|---|---|
| D-375 | /home/ubuntu/Workspace/oh-my-moda/handoff/D-375-merge-platform.md | /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-1189/PR.part-00.diff /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-1189/PR.part-01.diff | 1019／103 |

**Steps:**（每步用真的 tool 呼叫；不載入其他 skill）
1. Read /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-1189/checks.md 與 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-1189/files.txt：記下自動檢查列出的項目與改了哪些檔。
2. Read 上表的 PR 紀錄（swe 寫的說明與驗收條件、REQ 編號）；有 REQ 編號就用 Grep（pattern `REQ-<編號>`，path /home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/requirements/sa，files_with_matches）找到檔案後 Read 其功能描述與驗收條件。
3. Read 上表列出的 diff 檔，全部讀完（檔案長就用 offset 分段讀到結尾）。
4. 核對：改動是否符合驗收條件與 REQ；有無明顯正確性 bug（邏輯錯、panic／unwrap 於使用者輸入、錯誤被吞掉）、刪掉既有行為、與任務無關的改動、改 scripts／hooks、備份暫存檔、巢狀重複目錄、crates/ 外不會編譯的 .rs、憑證。不確定是否為缺陷 → 寫進 Reply 的「**備註：**」區並判 PASS，不列 FAIL。以「測試會失敗」作為 FAIL 理由前，先查同一 head 的 CI 結果；CI 已顯示該測試 PASS，則不得以此為 FAIL 理由；CI 尚未跑完則等 CI 結果。
5. 用 Edit 在本單最後一行（Reply 標題行，括號註明判定寫在此行之後）之後寫判定（old_string＝Read 本單取得的最後一行，逐字複製；全檔只有它是完整的標題行）。格式：「**Head：** <PR head 40 位>」下一行「**Review：** PASS」或「**Review：** FAIL」（全單各一行、不放在 ``` 區塊或 > 引用內）；FAIL 時每個有問題的任務一行「- <TaskID>｜實作缺陷｜<理由>」或「- <TaskID>｜需求待釐清｜<理由>」（沒問題的任務不列，摘要寫成一般段落、不用清單符號）；判定標準：只有可重現的缺陷（寫出輸入／狀態→錯誤結果與 file:line）、未達成的驗收條件（引用條文）、安全或資料遺失問題、違反產品原則或 CI 必要規範、會讓流程腳本讀錯的文件內容（例：合併衝突標記）才 FAIL；其餘（文件小錯、設計取捨、既存問題、推測性風險）寫在 Reply 最後的「**備註：**」區（每條一行「- …」，不用 ｜ 格式）並判 PASS。宣稱「缺少／未列」前須 Grep 查證（含交接單與同號的多個 REQ 檔）。。Head 照抄 `cd841f994e96a65f47fa97aa117b63ea9959e3bf`（40 位，不可縮短）。要改判定就 Edit 原有的兩行，不要再加一組。
6. Read /home/ubuntu/Workspace/oh-my-moda/handoff/PR-1189-review.md（offset 用最後 20 行）確認判定格式正確。完成後本輪結束：不 prompt 任何人；推進器讀到判定會自動處理並關本 tab。

## Reply（review 判定寫在此行之後）
**Head：** cd841f994e96a65f47fa97aa117b63ea9959e3bf
**Review：** PASS

D-375（PR #1189）全部 25 個檔案的 diff 已逐一讀完，並與 PR 說明與驗收條件逐條對照：

- 設定檔、`~/.ommd.json`、信任清單（local_rules）、憑證庫（auth/store）、外掛註冊檔（plugin/state、hook_notice）、`auto-mode reset`（reset）、NotebookEdit：既有檔皆改由 `file_update::in_place::overwrite` 在同一 inode 寫入；不存在時呼叫端照原本方式以暫存檔＋rename 建立（store.rs、entry_edit.rs、local_choices.rs）。
- 寫入持共享 `flock` 與 OFD 記錄鎖，上限 10s（`WAIT`），逾時回 `TimedOut`，不阻塞 HTTP；沙箱佔位持共享鎖可並存，釋放佔位需排他鎖，不會在寫入途中刪檔（in_place.rs）。
- 寫入失敗時寫回舊內容並回報錯誤；目錄不可寫或暫存檔路徑被目錄佔據時不寫入、回錯誤，保留「寫入失敗則原檔不變」（in_place.rs；save_registry 增加暫存檔被目錄佔據的防禦）。先前 4 項「寫入失敗應保留原檔」CI NEWFAIL 已由本單的修正 commit 消除。
- 讀取憑證庫（store_key）與外掛註冊（load_registry、mark_notified）改用 `credentials::read_complete`，內容非完整 JSON 時稍候重讀一次。
- `reset-project-choices`（clear）在寫入前以 `symlink_metadata` 檢查 `.claude` 目錄與 `settings.local.json` 本身，是連結則拒絕（reject_links）。
- 權限不足的既有檔（例如 0400）以 `read+write` 開啟失敗，回報錯誤而不取代；docs/usage.md 已補上 v0.12.0 行為說明與「其他程式改名取代仍失去保護」的警告。
- 新增單元測試 10 項與整合測試 d375_in_place.rs（6 項 d375_ 沙箱案例，bwrap 不可用時 SKIPPED，OMMD_TEST_REQUIRE_BWRAP=1 時失敗）；tests/it/main.rs 依慣例加入 `// d375` 等預留行。

無可重現缺陷、無未達成驗收條件、無安全或資料遺失問題、無與任務無關的改動、無 scripts/hooks/AGENTS.md 變更、無備份暫存檔、無巢狀重複目錄、無衝突標記。CI 自檢（lib 測試與 d375_）於本 head 已顯示通過，因此不以「測試會失敗」作為 FAIL 理由。非資源類／策略面路徑，合併由 platform 以腳本執行。

**備註：**
- docs/usage.md:4869 的「私鑰」標記屬既有 mTLS 說明文，非本單新增，與本 PR 無關，不列為問題。
- auth/store.rs 新增 `use std::io::Write;` 目前未被引用，屬編譯警告層級的小錯，不影響判定，建議併同清理。
- 本單不裁定與 main 的合併性及 CI build/test/lint/merge-guard，由平台腳本另行判定。
