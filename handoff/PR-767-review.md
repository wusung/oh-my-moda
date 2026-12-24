**Task ID:** PR-767-review
**From:** 推進器（review-start.sh，自動）
**To:** review（非常駐 tab）
**Background:** 任務 D-263 的 PR #767（swe 分支 `D-263-swe-20262380`）等 review（作者、審查者、合併者分開：你只審，合併由 platform 經腳本或使用者執行）。CI 的 build／test／lint 與 merge-guard 由腳本另外判定。你的判定決定是否合入 main：PASS → platform 以腳本用 merge commit 合併（碰資源類／策略面則改由使用者在 GitHub 合併）；FAIL → 退回該任務在原分支修正後重推。
**PR head：** 6046d9e2b72d6d5262e24321ce0e911d40a783da
**Scope:** 只審查、只讀。你只有 Read／Grep／Glob 與 Edit（權限只允許 Edit 本單；其他工具與寫入一律被拒、不會詢問）；唯一可寫的是本單最後的 Reply 區。審查資料都在 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-767/。review tab 不需回報 AGENTS.md hash（非常駐工具角色）。

## 本批任務
| Task ID | 合併單（含驗收條件） | 任務完整 diff（依序讀完） | 新增／刪除行 |
|---|---|---|---|
| D-263 | /home/ubuntu/Workspace/oh-my-moda/handoff/D-263-merge-platform.md | /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-767/PR.part-00.diff /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-767/PR.part-01.diff | 1057／582 |

**Steps:**（每步用真的 tool 呼叫；不載入其他 skill）
1. Read /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-767/checks.md 與 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-767/files.txt：記下自動檢查列出的項目與改了哪些檔。
2. Read 上表的 PR 紀錄（swe 寫的說明與驗收條件、REQ 編號）；有 REQ 編號就用 Grep（pattern `REQ-<編號>`，path /home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/requirements/sa，files_with_matches）找到檔案後 Read 其功能描述與驗收條件。
3. Read 上表列出的 diff 檔，全部讀完（檔案長就用 offset 分段讀到結尾）。
4. 核對：改動是否符合驗收條件與 REQ；有無明顯正確性 bug（邏輯錯、panic／unwrap 於使用者輸入、錯誤被吞掉）、刪掉既有行為、與任務無關的改動、改 scripts／hooks、備份暫存檔、巢狀重複目錄、crates/ 外不會編譯的 .rs、憑證。有疑義但不確定是缺陷 → 分類寫「需求待釐清」。
5. 用 Edit 在本單最後一行（Reply 標題行，括號註明判定寫在此行之後）之後寫判定（old_string＝Read 本單取得的最後一行，逐字複製；全檔只有它是完整的標題行）。格式：「**Head：** <PR head 40 位>」下一行「**Review：** PASS」或「**Review：** FAIL」（全單各一行、不放在 ``` 區塊或 > 引用內）；FAIL 時每個有問題的任務一行「- <TaskID>｜實作缺陷｜<理由>」或「- <TaskID>｜需求待釐清｜<理由>」（沒問題的任務不列，摘要寫成一般段落、不用清單符號）。Head 照抄 `6046d9e2b72d6d5262e24321ce0e911d40a783da`（40 位，不可縮短）。要改判定就 Edit 原有的兩行，不要再加一組。
6. Read /home/ubuntu/Workspace/oh-my-moda/handoff/PR-767-review.md（offset 用最後 20 行）確認判定格式正確。完成後本輪結束：不 prompt 任何人；推進器讀到判定會自動處理並關本 tab。

## Reply（review 判定寫在此行之後）
**Head：** 6046d9e2b72d6d5262e24321ce0e911d40a783da
**Review：** FAIL
- D-263｜實作缺陷｜AC-331-14 要求 git 來源有新版本時，`plugin update` 後 `plugin list` 顯示新版本，目前做不到。`update/git.rs` 的 `reinstall` 換版後只改安裝紀錄的 `installed_at`，沒有更新 `version`；`list.rs:15` 印的正是安裝紀錄的 `version`。因此未指定版本安裝的外掛更新後仍顯示 `(v)`，以 `--version` 安裝的仍顯示舊值。`git_source_is_updated` 只檢查 SKILL.md 內容，沒有執行 `plugin list`；Reply 把 L3b（AC-331-14）列為已對應，沒有指出這項差異（派工單規定與條文不同時照條文並在 Reply 指出）。建議：更新成功後從新版 `plugin.json` 讀 `version` 寫入該筆紀錄，並加測「1.0.0 → 1.1.0，更新後 `plugin list` 顯示 1.1.0」；更新失敗時維持原值。若認為版本記錄應留給 SA-083，須先由 lead／sa 修訂 AC-331-14。

審查方式：讀完兩份 diff，並對照 worktree 的 `state.rs`、`install.rs`、`list.rs`、`layout.rs` 等檔；沒有執行程式或測試，以上由讀碼得出。

其餘核對未發現缺陷：五個命令 exit 1 且 stdout 為空；`prune` exit 0 且不宣稱已清理；六個命令都在載入設定、改寫安裝紀錄與啟動 MCP 之前處理；`update` 的來源判斷、安裝紀錄損壞與單一失敗後繼續處理都符合派工單。D-264 的實作與測試涵蓋 FR-063-06 表格各列、`--strict` 與讀不到的清單。沒有無關改動、備份檔或憑證。

不影響判定的事項：`plugin init` 把清單寫在外掛根目錄的 `plugin.json`，載入時也會讀這個位置，但 `validate` 指定目錄時只檢查 `.claude-plugin/`（符合現行條文），所以 `init` 產生的清單損壞時，以目錄驗證仍不會發現。建議由 lead 另行登錄。
