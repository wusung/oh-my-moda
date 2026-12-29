**Task ID:** PR-994-review
**From:** 推進器（review-start.sh，自動）
**To:** review（非常駐 tab）
**Background:** 任務 SA-344 的 PR #994（swe 分支 `SA-344-swe-20262641`）等 review（作者、審查者、合併者分開：你只審，合併由 platform 經腳本或使用者執行）。CI 的 build／test／lint 與 merge-guard 由腳本另外判定。你的判定決定是否合入 main：PASS → platform 以腳本用 merge commit 合併（碰資源類／策略面則改由使用者在 GitHub 合併）；FAIL → 退回該任務在原分支修正後重推。
**PR head：** 39b93e25ba3bf90f5fcba98186b503b37e5bded6
**Scope:** 只審查、只讀。你只有 Read／Grep／Glob 與 Edit（權限只允許 Edit 本單；其他工具與寫入一律被拒、不會詢問）；唯一可寫的是本單最後的 Reply 區。審查資料都在 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-994/。review tab 不需回報 AGENTS.md hash（非常駐工具角色）。

## 本批任務
| Task ID | 合併單（含驗收條件） | 任務完整 diff（依序讀完） | 新增／刪除行 |
|---|---|---|---|
| SA-344 | /home/ubuntu/Workspace/oh-my-moda/handoff/SA-344-merge-platform.md | /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-994/PR.diff | 400／32 |

**Steps:**（每步用真的 tool 呼叫；不載入其他 skill）
1. Read /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-994/checks.md 與 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-994/files.txt：記下自動檢查列出的項目與改了哪些檔。
2. Read 上表的 PR 紀錄（swe 寫的說明與驗收條件、REQ 編號）；有 REQ 編號就用 Grep（pattern `REQ-<編號>`，path /home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/requirements/sa，files_with_matches）找到檔案後 Read 其功能描述與驗收條件。
3. Read 上表列出的 diff 檔，全部讀完（檔案長就用 offset 分段讀到結尾）。
4. 核對：改動是否符合驗收條件與 REQ；有無明顯正確性 bug（邏輯錯、panic／unwrap 於使用者輸入、錯誤被吞掉）、刪掉既有行為、與任務無關的改動、改 scripts／hooks、備份暫存檔、巢狀重複目錄、crates/ 外不會編譯的 .rs、憑證。不確定是否為缺陷 → 寫進 Reply 的「**備註：**」區並判 PASS，不列 FAIL。以「測試會失敗」作為 FAIL 理由前，先查同一 head 的 CI 結果；CI 已顯示該測試 PASS，則不得以此為 FAIL 理由；CI 尚未跑完則等 CI 結果。
5. 用 Edit 在本單最後一行（Reply 標題行，括號註明判定寫在此行之後）之後寫判定（old_string＝Read 本單取得的最後一行，逐字複製；全檔只有它是完整的標題行）。格式：「**Head：** <PR head 40 位>」下一行「**Review：** PASS」或「**Review：** FAIL」（全單各一行、不放在 ``` 區塊或 > 引用內）；FAIL 時每個有問題的任務一行「- <TaskID>｜實作缺陷｜<理由>」或「- <TaskID>｜需求待釐清｜<理由>」（沒問題的任務不列，摘要寫成一般段落、不用清單符號）；判定標準：只有可重現的缺陷（寫出輸入／狀態→錯誤結果與 file:line）、未達成的驗收條件（引用條文）、安全或資料遺失問題、違反產品原則或 CI 必要規範、會讓流程腳本讀錯的文件內容（例：合併衝突標記）才 FAIL；其餘（文件小錯、設計取捨、既存問題、推測性風險）寫在 Reply 最後的「**備註：**」區（每條一行「- …」，不用 ｜ 格式）並判 PASS。宣稱「缺少／未列」前須 Grep 查證（含交接單與同號的多個 REQ 檔）。。Head 照抄 `39b93e25ba3bf90f5fcba98186b503b37e5bded6`（40 位，不可縮短）。要改判定就 Edit 原有的兩行，不要再加一組。
6. Read /home/ubuntu/Workspace/oh-my-moda/handoff/PR-994-review.md（offset 用最後 20 行）確認判定格式正確。完成後本輪結束：不 prompt 任何人；推進器讀到判定會自動處理並關本 tab。

## Reply（review 判定寫在此行之後）
**Head：** 39b93e25ba3bf90f5fcba98186b503b37e5bded6
**Review：** PASS

SA-344 第 1 批（REQ-069 FR-069-15，AC-069-14～16）：實作符合驗收條件。

- `purge/background.rs` 新增：依 `<id>` 組 `.log`/`.json` 路徑刪除（不採用紀錄中的 `log_path`），先刪 `.log` 再刪 `.json`，只處理 `<UUID>.json`/`<UUID>.log` 檔名；`log_path` 指向目錄外時該檔不刪且在「Not deleted」列出路徑；`<id>.log`/`<id>.json` 為符號連結時只刪連結不動目標。`sessions.rs` 的 `owner`、`file_names` 已提昇為 pub(super) 供複用，歸屬比對用 `Path::starts_with`（元件比對，`/work/app` 不會誤包 `/work/app-2`）。
- 執行中偵測共用 `BackgroundSessionRecord::live_status()`（PID + `/proc/<pid>/stat` 啟動時間，與 `ommd stop`/`ommd rm` 同一機制）：執行中保留、列出短 ID 與 `ommd stop <短 id>` 提示、不影響結束碼、`--all` 與 `-i` 相同且不詢問這些項目；紀錄寫著執行中但程序已消失或 PID 已被其他行程使用視為已結束並刪除；無 PID 的「running」紀錄視為剛啟動而保留。刪除每項前於 `background::delete` 再執行一次 `is_running` 重檢（FR-069-15 (e)）。
- `purge.rs`：`PurgeItem::delete` 改傳回 `Result<bool, String>`，背景工作階段因執行中被保留時 `deleted=false`、`error=None`，不導致退出碼 1；`find_sessions_or_exit` 將背景工作階段群組合併進 `found.groups`，並把 `background_kept`/`background_running`/`other_logs` 傳入 `Notes`。
- `notes.rs`：計畫/摘要分別列出保留的背景工作階段、執行中者、目錄外的輸出檔；不再把 `~/.moda/background-sessions` 列在「不刪除」清單。
- 測試：新增 `background/tests.rs` 2 項單元測試與整合測試 `sa344_purge_background.rs` 6 項（AC-069-14 子目錄歸屬、`--dry-run` 與實際刪除一致、`--all`/環境變數目錄；AC-069-15 執行中保留與 `ommd stop` 提示；AC-069-16 目錄外檔案不動、符號連結、PID 已消失、無 cwd/壞 JSON/孤兒 `.log` 保留並列出數量、僅 `--all` 刪除、`notes.txt` 不動）。CI 已於 head 39b93e25b 顯示 sa344_ 4、sa089_ 11、purge 44、d155_ 27、background_mode 15、d114_ 63、d248_ 20 通過，以及本 PR 的 2 項 bin 單元測試；故不以「測試可能失敗」列為 FAIL。
- `docs/usage.md` 新增 v0.12.0 節並從不刪除清單移除 `~/.moda/background-sessions`，與新行為一致；`docs/notes/swe/SA-344.md` 新增 swe 筆記。
- 未改動 scripts／hooks／.claude／.github／AGENTS.md；無巢狀重複目錄、備份／暫存檔、衝突標記、憑證；亦未碰第 2 批範圍（`~/.ommd.json`、`trusted-folders`、`tool-results`）。

備註：
- `docs/usage.md` 說「執行中的背景工作階段……它的對話紀錄仍會刪除」，實作上背景工作階段的紀錄與輸出在執行中全數保留；此句若指 `ommd session` 的對話紀錄，則屬 FR-069-12 (d) 的既有行為，與本 PR 無衝突，建議下一輪文件修訂時釐清 wording（非缺陷，PASS 不受影響）。
- `BackgroundSessionStore::default_dir()` 會先檢查 `trust::linked_store()`，再才處理 `OMMD_BACKGROUND_SESSIONS_DIR`；此為既存 store 行為，CI 已綠，執行 `purge --all` 或指定 `OMMD_BACKGROUND_SESSIONS_DIR` 時可留意。
