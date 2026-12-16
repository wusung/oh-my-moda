**Task ID:** PR-207-review
**From:** 推進器（review-start.sh，自動）
**To:** review（非常駐 tab）
**Background:** 任務 SA-078 的 PR #207（swe 分支 `SA-078-swe-20261483`）等 review（作者、審查者、合併者分開：你只審，合併由 platform 經腳本或使用者執行）。CI 的 build／test／lint 與 merge-guard 由腳本另外判定。你的判定決定是否合入 main：PASS → platform 以腳本用 merge commit 合併（碰資源類／策略面則改由使用者在 GitHub 合併）；FAIL → 退回該任務在原分支修正後重推。
**PR head：** d006d9e12f8de00deb5d2f5378d07065e2e48d6e
**Scope:** 只審查、只讀。你只有 Read／Grep／Glob／Edit／Write；唯一可寫的是本單最後的 Reply 區。審查資料都在 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-207/。review tab 不需回報 AGENTS.md hash（非常駐工具角色）。

## 本批任務
| Task ID | 合併單（含驗收條件） | 任務完整 diff（依序讀完） | 新增／刪除行 |
|---|---|---|---|
| SA-078 | /home/ubuntu/Workspace/oh-my-moda/handoff/SA-078-merge-platform.md | /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-207/PR.diff | 59／25 |

**Steps:**（每步用真的 tool 呼叫；不載入其他 skill）
1. Read /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-207/checks.md 與 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-207/files.txt：記下自動檢查列出的項目與改了哪些檔。
2. Read 上表的 PR 紀錄（swe 寫的說明與驗收條件、REQ 編號）；有 REQ 編號就用 Grep（pattern `REQ-<編號>`，path /home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/requirements/sa，files_with_matches）找到檔案後 Read 其功能描述與驗收條件。
3. Read 上表列出的 diff 檔，全部讀完（檔案長就用 offset 分段讀到結尾）。
4. 核對：改動是否符合驗收條件與 REQ；有無明顯正確性 bug（邏輯錯、panic／unwrap 於使用者輸入、錯誤被吞掉）、刪掉既有行為、與任務無關的改動、改 scripts／hooks、備份暫存檔、巢狀重複目錄、crates/ 外不會編譯的 .rs、憑證。有疑義但不確定是缺陷 → 分類寫「需求待釐清」。
5. 用 Edit 在本單最後一行（Reply 標題行，括號註明判定寫在此行之後）之後寫判定（old_string＝Read 本單取得的最後一行，逐字複製；全檔只有它是完整的標題行）。格式：「**Head：** <PR head 40 位>」下一行「**Review：** PASS」或「**Review：** FAIL」（全單各一行、不放在 ``` 區塊或 > 引用內）；FAIL 時每個有問題的任務一行「- <TaskID>｜實作缺陷｜<理由>」或「- <TaskID>｜需求待釐清｜<理由>」（沒問題的任務不列，摘要寫成一般段落、不用清單符號）。Head 照抄 `d006d9e12f8de00deb5d2f5378d07065e2e48d6e`（40 位，不可縮短）。要改判定就 Edit 原有的兩行，不要再加一組。
6. Read /home/ubuntu/Workspace/oh-my-moda/handoff/PR-207-review.md（offset 用最後 20 行）確認判定格式正確。完成後本輪結束：不 prompt 任何人；推進器讀到判定會自動處理並關本 tab。

## Reply（review 判定寫在此行之後）
**Head：** d006d9e12f8de00deb5d2f5378d07065e2e48d6e
**Review：** PASS

所有驗收條件均已實作：AC-021-01 成功時輸出 `Startup files downloaded` 並以碼 0 結束；AC-021-02 失敗時輸出 `Error: failed to download startup files` 並以非零碼（1）結束；AC-021-03 網路/HTTP 錯誤重試最多 3 次後仍失敗則回報錯誤並以非零碼結束；AC-021-04 寫入前比對 SHA256，不符則 `bail` 且不建立檔案。FR-021-04 重試、FR-021-05 SHA256 驗證、NFR-021-03 非同步執行（`async`／`.await`）、NFR-021-04 目標目錄 `$HOME/.ommd/startup/` 不存在時自動 `create_dir_all` 均符合。diff 僅碰 `default.rs`、`startup.rs` 與 swe 筆記 `SA-078.md`，無 scripts/hooks/.claude/.github/AGENTS.md 變更、無備份暫存檔、無巢狀重複目錄、無 crates/ 外 `.rs`、無憑證；筆記已附 結果／根因／教訓。

一處需釐清（不阻塞合併）：REQ-021 的 NFR-021-02 要求下載失敗訊息以 JSON 回報，與 AC-021-02 規定的純文字 `Error: failed to download startup files` 衝突；實作依可測試的 AC 與合併單驗收範圍（AC-021-01~04）維持純文字，建議與 SA 確認以哪者為準。
