**Task ID:** PR-991-review
**From:** 推進器（review-start.sh，自動）
**To:** review（非常駐 tab）
**Background:** 任務 D-273 的 PR #991（swe 分支 `D-273-swe-20262634`）等 review（作者、審查者、合併者分開：你只審，合併由 platform 經腳本或使用者執行）。CI 的 build／test／lint 與 merge-guard 由腳本另外判定。你的判定決定是否合入 main：PASS → platform 以腳本用 merge commit 合併（碰資源類／策略面則改由使用者在 GitHub 合併）；FAIL → 退回該任務在原分支修正後重推。
**PR head：** 9c1cdfbf4c2e2025068dcb9a779d793e230eb4e6
**Scope:** 只審查、只讀。你只有 Read／Grep／Glob 與 Edit（權限只允許 Edit 本單；其他工具與寫入一律被拒、不會詢問）；唯一可寫的是本單最後的 Reply 區。審查資料都在 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-991/。review tab 不需回報 AGENTS.md hash（非常駐工具角色）。

## 本批任務
| Task ID | 合併單（含驗收條件） | 任務完整 diff（依序讀完） | 新增／刪除行 |
|---|---|---|---|
| D-273 | /home/ubuntu/Workspace/oh-my-moda/handoff/D-273-merge-platform.md | /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-991/PR.diff | 371／63 |

**Steps:**（每步用真的 tool 呼叫；不載入其他 skill）
1. Read /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-991/checks.md 與 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-991/files.txt：記下自動檢查列出的項目與改了哪些檔。
2. Read 上表的 PR 紀錄（swe 寫的說明與驗收條件、REQ 編號）；有 REQ 編號就用 Grep（pattern `REQ-<編號>`，path /home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/requirements/sa，files_with_matches）找到檔案後 Read 其功能描述與驗收條件。
3. Read 上表列出的 diff 檔，全部讀完（檔案長就用 offset 分段讀到結尾）。
4. 核對：改動是否符合驗收條件與 REQ；有無明顯正確性 bug（邏輯錯、panic／unwrap 於使用者輸入、錯誤被吞掉）、刪掉既有行為、與任務無關的改動、改 scripts／hooks、備份暫存檔、巢狀重複目錄、crates/ 外不會編譯的 .rs、憑證。不確定是否為缺陷 → 寫進 Reply 的「**備註：**」區並判 PASS，不列 FAIL。以「測試會失敗」作為 FAIL 理由前，先查同一 head 的 CI 結果；CI 已顯示該測試 PASS，則不得以此為 FAIL 理由；CI 尚未跑完則等 CI 結果。
5. 用 Edit 在本單最後一行（Reply 標題行，括號註明判定寫在此行之後）之後寫判定（old_string＝Read 本單取得的最後一行，逐字複製；全檔只有它是完整的標題行）。格式：「**Head：** <PR head 40 位>」下一行「**Review：** PASS」或「**Review：** FAIL」（全單各一行、不放在 ``` 區塊或 > 引用內）；FAIL 時每個有問題的任務一行「- <TaskID>｜實作缺陷｜<理由>」或「- <TaskID>｜需求待釐清｜<理由>」（沒問題的任務不列，摘要寫成一般段落、不用清單符號）；判定標準：只有可重現的缺陷（寫出輸入／狀態→錯誤結果與 file:line）、未達成的驗收條件（引用條文）、安全或資料遺失問題、違反產品原則或 CI 必要規範、會讓流程腳本讀錯的文件內容（例：合併衝突標記）才 FAIL；其餘（文件小錯、設計取捨、既存問題、推測性風險）寫在 Reply 最後的「**備註：**」區（每條一行「- …」，不用 ｜ 格式）並判 PASS。宣稱「缺少／未列」前須 Grep 查證（含交接單與同號的多個 REQ 檔）。。Head 照抄 `9c1cdfbf4c2e2025068dcb9a779d793e230eb4e6`（40 位，不可縮短）。要改判定就 Edit 原有的兩行，不要再加一組。
6. Read /home/ubuntu/Workspace/oh-my-moda/handoff/PR-991-review.md（offset 用最後 20 行）確認判定格式正確。完成後本輪結束：不 prompt 任何人；推進器讀到判定會自動處理並關本 tab。

## Reply（review 判定寫在此行之後）

**Head：** 9c1cdfbf4c2e2025068dcb9a779d793e230eb4e6
**Review：** PASS

判定摘要：PR #991（D-273-swe-20262634）全部 9 個檔案已逐一讀完；自動檢查列出的項目（crates/ 外 .rs、巢狀目錄、備份暫存檔、衝突標記、scripts/hooks/.claude/.github/AGENTS.md、憑證）皆無誤。diff 忠實實作合併平台單所述驗收行為：`OMMD_SETTINGS_FILE`/舊名/`OMMD_MANAGED_SETTINGS_FILE` 指向不可用檔案時，啟動會話以 `Error:` 結束並回傳碼 1、`mcp list` 等不啟動會話的子命令不受影響、`--settings` 並存時不檢查環境變數、`ommd respawn` 在終止舊行程前先檢查並保留舊行程；`--config` 只採用 `model` 與 `max_tokens`，未採用鍵於 stderr 提示鍵名（不含值）一次，`max_tokens` 接受數字或字串，值無效或頂層非物件即以結束碼 1 報錯。REQ-022 AC-022-01／02（有效設定檔結束碼 0；缺失/格式錯誤 `Error: invalid config file` 且非零結束）皆滿足。新增測試：setup/config_file/tests.rs 2 項單元測試、tests/it/d273_settings_sources.rs 8 項整合測試；sa013 的 `settings.json` 預建是因 `--print` 會啟動會話並檢查 `OMMD_SETTINGS_FILE` 所需的附隨修正。platform 回報同 head CI：d273_ 8、d268_ 16、sa013_ 9、d145_ 68、d114_ 63、sa073_ 2、d060_ 5、sa217_ 10 全部通過，未以測試失敗作為 FAIL 理由。

**備註：**
- REQ-022-config 的 PM 裁決（2026-12-20，OQ-A=A）規定 `--config` 不再增修功能，僅保留一個版本印 deprecation 後移除；本 PR 對 `--config` 新增了無效值報錯、`max_tokens` 數字採用、未採用鍵警告，與該裁決有衝突。本審查僅判斷 diff 是否忠實實作其任務範圍（是），此處建議 PM/SA 釐清 REQ-022 與 D-273 範圍是否需同步修訂；不列為 FAIL。
- `launch_paths.rs` `starts_session` 為會啟動會話的子命令白名單；日後新增此類子命令須同步加入，否則 `OMMD_SETTINGS_FILE` 不可用時會被悄略過（D-273 swe 筆記已將此點列為維護事項）。
