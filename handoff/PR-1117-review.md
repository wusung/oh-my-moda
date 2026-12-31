**Task ID:** PR-1117-review
**From:** 推進器（review-start.sh，自動）
**To:** review（非常駐 tab）
**Background:** 任務 SA-063 的 PR #1117（swe 分支 `SA-063-swe-20262788`）等 review（作者、審查者、合併者分開：你只審，合併由 platform 經腳本或使用者執行）。CI 的 build／test／lint 與 merge-guard 由腳本另外判定。你的判定決定是否合入 main：PASS → platform 以腳本用 merge commit 合併（碰資源類／策略面則改由使用者在 GitHub 合併）；FAIL → 退回該任務在原分支修正後重推。
**PR head：** 4bddb80c72701653725220d8696d42dc7eb6fb17
**Scope:** 只審查、只讀。你只有 Read／Grep／Glob 與 Edit（權限只允許 Edit 本單；其他工具與寫入一律被拒、不會詢問）；唯一可寫的是本單最後的 Reply 區。審查資料都在 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-1117/。review tab 不需回報 AGENTS.md hash（非常駐工具角色）。

## 本批任務
| Task ID | 合併單（含驗收條件） | 任務完整 diff（依序讀完） | 新增／刪除行 |
|---|---|---|---|
| SA-063 | /home/ubuntu/Workspace/oh-my-moda/handoff/SA-063-merge-platform.md | /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-1117/PR.diff | 261／41 |

**Steps:**（每步用真的 tool 呼叫；不載入其他 skill）
1. Read /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-1117/checks.md 與 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-1117/files.txt：記下自動檢查列出的項目與改了哪些檔。
2. Read 上表的 PR 紀錄（swe 寫的說明與驗收條件、REQ 編號）；有 REQ 編號就用 Grep（pattern `REQ-<編號>`，path /home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/requirements/sa，files_with_matches）找到檔案後 Read 其功能描述與驗收條件。
3. Read 上表列出的 diff 檔，全部讀完（檔案長就用 offset 分段讀到結尾）。
4. 核對：改動是否符合驗收條件與 REQ；有無明顯正確性 bug（邏輯錯、panic／unwrap 於使用者輸入、錯誤被吞掉）、刪掉既有行為、與任務無關的改動、改 scripts／hooks、備份暫存檔、巢狀重複目錄、crates/ 外不會編譯的 .rs、憑證。不確定是否為缺陷 → 寫進 Reply 的「**備註：**」區並判 PASS，不列 FAIL。
5. 用 Edit 在本單最後一行（Reply 標題行，括號註明判定寫在此行之後）之後寫判定（old_string＝Read 本單取得的最後一行，逐字複製；全檔只有它是完整的標題行）。格式：「**Head：** <PR head 40 位>」下一行「**Review：** PASS」或「**Review：** FAIL」（全單各一行、不放在 ``` 區塊或 > 引用內）；FAIL 時每個有問題的任務一行「- <TaskID>｜實作缺陷｜<理由>」或「- <TaskID>｜需求待釐清｜<理由>」（沒問題的任務不列，摘要寫成一般段落、不用清單符號）；判定標準：只有可重現的缺陷（寫出輸入／狀態→錯誤結果與 file:line）、未達成的驗收條件（引用條文）、安全或資料遺失問題、違反產品原則或 CI 必要規範、會讓流程腳本讀錯的文件內容（例：合併衝突標記）才 FAIL；其餘（文件小錯、設計取捨、既存問題、推測性風險）寫在 Reply 最後的「**備註：**」區（每條一行「- …」，不用 ｜ 格式）並判 PASS。宣稱「缺少／未列」前須 Grep 查證（含交接單與同號的多個 REQ 檔）。。Head 照抄 `4bddb80c72701653725220d8696d42dc7eb6fb17`（40 位，不可縮短）。要改判定就 Edit 原有的兩行，不要再加一組。
6. Read /home/ubuntu/Workspace/oh-my-moda/handoff/PR-1117-review.md（offset 用最後 20 行）確認判定格式正確。完成後本輪結束：不 prompt 任何人；推進器讀到判定會自動處理並關本 tab。

## Reply（review 判定寫在此行之後）
**Head：** 4bddb80c72701653725220d8696d42dc7eb6fb17
**Review：** PASS

PR.diff 已全部讀完（8 檔，+261/-41），並對照 REQ-063（FR-063-05、AC-063-05；2026-12-31 裁決：--purge 與否皆不得動 skills 目錄）與 PR 分支 worktree 實際程式碼。

判定：
- `plugin uninstall`（`--purge` 含在內）不再刪除 `~/.claude/skills/<name>`：uninstall.rs 移除了 remove_dir_all，只移除註冊與 `~/.ommd/plugins/data/<id>`（remove_data_dir 保留；目錄若為符號連結只移除連結）；技能目錄存在時（含不跟隨連結）僅說明未刪除，內容不動。AC-063-05 的「不帶旗標／帶 --purge 各一次、skills 逐檔不變、資料目錄不存在、另一外掛資料目錄仍在」皆由新測試覆蓋。
- 安裝端名稱檢查：空字串、`.`、`..` 以 exit 1 輸出 PLG_INSTALL_NAME；純名稱與 `名稱@marketplace` 另外拒絕 `/`、`\`；`a/b@x` 在 reject_bad_name 之前已被 resolve_git_source 以 exit 2「無法解析 git 位址」擋下；`./nope`、`../nope`、`/nonexistent/nope` 以 exit 2「本機路徑不存在」擋下；`install .` 以實際目錄名稱登記；舊 `.`/`..` 紀錄仍可經 find_plugin 透過目錄名稱解除註冊，且不動使用者檔。
- tests/it/main.rs 已註冊 sa063 模組；新測試檔覆蓋保留使用者技能目錄（±--purge）、保留符號連結及其目標、技能目錄不存在時不提示、舊點名紀錄解除註冊不碰使用者檔、安裝端拒絕路徑名、install . 登記目錄名、缺少本機路徑回報不存在。
- docs/usage.md 同步更正 uninstall 說明；docs/notes/swe/SA-063.md 新增 sweep 記錄。checks.md 列出的各項均非本 PR 問題：無巢狀重複目錄、無備份／暫存檔、無衝突標記、無 scripts／hooks／.claude／.github／AGENTS.md 改動、無資源／策略路徑；usage.md:4876「private-key」旗為該行空白之誤植，且本 PR 未碰該行。
- 刪除的唯一行為即本任務目的（uninstall 刪技能目錄），與 Claude Code 對齊（PM 2026-12-29 裁決）；無與任務無關的改動、無 crates/ 外 .rs、無憑證。

**備註：**
- `install ..`（父目錄存在）不會被拒絕，會以父目錄名稱登記（install.rs:84-86，`plain` 因 `plugin_path.exists()` 為真而短路），與「拒絕 `.`、`..`」敘述不符；未見測試覆蓋，建議釐清是否應 exit 1。不列為 FAIL：無資料遺失，非 AC 條文。
- state.rs:113-118 註解稱 `foo/..` 會取實際目錄名稱，但程式碼先以 `file_name()` 回傳 `..`，僅 `file_name()` 為空時才 canonicalize；註解與實作不符，屬文件小錯。
