**Task ID:** PR-1139-review
**From:** 推進器（review-start.sh，自動）
**To:** review（非常駐 tab）
**Background:** 任務 SA-220 的 PR #1139（swe 分支 `SA-220-swe-20262796`）等 review（作者、審查者、合併者分開：你只審，合併由 platform 經腳本或使用者執行）。CI 的 build／test／lint 與 merge-guard 由腳本另外判定。你的判定決定是否合入 main：PASS → platform 以腳本用 merge commit 合併（碰資源類／策略面則改由使用者在 GitHub 合併）；FAIL → 退回該任務在原分支修正後重推。
**PR head：** 67ca8fc2c05d1ec3b54bec8af4d47f9f08c9899d
**Scope:** 只審查、只讀。你只有 Read／Grep／Glob 與 Edit（權限只允許 Edit 本單；其他工具與寫入一律被拒、不會詢問）；唯一可寫的是本單最後的 Reply 區。審查資料都在 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-1139/。review tab 不需回報 AGENTS.md hash（非常駐工具角色）。

## 本批任務
| Task ID | 合併單（含驗收條件） | 任務完整 diff（依序讀完） | 新增／刪除行 |
|---|---|---|---|
| SA-220 | /home/ubuntu/Workspace/oh-my-moda/handoff/SA-220-merge-platform.md | /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-1139/PR.part-00.diff /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-1139/PR.part-01.diff | 327／976 |

**Steps:**（每步用真的 tool 呼叫；不載入其他 skill）
1. Read /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-1139/checks.md 與 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-1139/files.txt：記下自動檢查列出的項目與改了哪些檔。
2. Read 上表的 PR 紀錄（swe 寫的說明與驗收條件、REQ 編號）；有 REQ 編號就用 Grep（pattern `REQ-<編號>`，path /home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/requirements/sa，files_with_matches）找到檔案後 Read 其功能描述與驗收條件。
3. Read 上表列出的 diff 檔，全部讀完（檔案長就用 offset 分段讀到結尾）。
4. 核對：改動是否符合驗收條件與 REQ；有無明顯正確性 bug（邏輯錯、panic／unwrap 於使用者輸入、錯誤被吞掉）、刪掉既有行為、與任務無關的改動、改 scripts／hooks、備份暫存檔、巢狀重複目錄、crates/ 外不會編譯的 .rs、憑證。不確定是否為缺陷 → 寫進 Reply 的「**備註：**」區並判 PASS，不列 FAIL。以「測試會失敗」作為 FAIL 理由前，先查同一 head 的 CI 結果；CI 已顯示該測試 PASS，則不得以此為 FAIL 理由；CI 尚未跑完則等 CI 結果。
5. 用 Edit 在本單最後一行（Reply 標題行，括號註明判定寫在此行之後）之後寫判定（old_string＝Read 本單取得的最後一行，逐字複製；全檔只有它是完整的標題行）。格式：「**Head：** <PR head 40 位>」下一行「**Review：** PASS」或「**Review：** FAIL」（全單各一行、不放在 ``` 區塊或 > 引用內）；FAIL 時每個有問題的任務一行「- <TaskID>｜實作缺陷｜<理由>」或「- <TaskID>｜需求待釐清｜<理由>」（沒問題的任務不列，摘要寫成一般段落、不用清單符號）；判定標準：只有可重現的缺陷（寫出輸入／狀態→錯誤結果與 file:line）、未達成的驗收條件（引用條文）、安全或資料遺失問題、違反產品原則或 CI 必要規範、會讓流程腳本讀錯的文件內容（例：合併衝突標記）才 FAIL；其餘（文件小錯、設計取捨、既存問題、推測性風險）寫在 Reply 最後的「**備註：**」區（每條一行「- …」，不用 ｜ 格式）並判 PASS。宣稱「缺少／未列」前須 Grep 查證（含交接單與同號的多個 REQ 檔）。。Head 照抄 `67ca8fc2c05d1ec3b54bec8af4d47f9f08c9899d`（40 位，不可縮短）。要改判定就 Edit 原有的兩行，不要再加一組。
6. Read /home/ubuntu/Workspace/oh-my-moda/handoff/PR-1139-review.md（offset 用最後 20 行）確認判定格式正確。完成後本輪結束：不 prompt 任何人；推進器讀到判定會自動處理並關本 tab。

## Reply（review 判定寫在此行之後）
**Head：** 67ca8fc2c05d1ec3b54bec8af4d47f9f08c9899d
**Review：** PASS

SA-220：PR #1139 實作符合 REQ-219 與合併單的驗收範圍。`ommd session` 改為相容入口，`attach`/`logs`/`stop`/`kill`/`rm`/`respawn`（含 `--all`）直接委派給頂層命令同一套實作（輸出、結束碼、信任判定相同）；`session list` 先列背景工作階段（同 `ommd agents`）再列已儲存對話（保留 D-008 行為）；`session create` 與 `session respawn-one` 移除為隱藏子命令，執行時結束碼 2、stdout 空、stderr 印出替代命令，不出現在 `--help`；記憶體內的 `SessionManager`（`oh-my-moda-agent/src/session.rs` 及其子命令檔、單元測試）與 agent crate 的 `pub mod session` 皆已移除，全庫未發現殘留參照；頂層命令 `run` 簽名與新委派呼叫一致；`dispatch.rs`、`proxy_check.rs`（僅 `respawn` 送請求）、`main.rs` 匯入路徑已同步調整。新增 `tests/it/sa220_session.rs` 以跨行程方式驗證 AC-219-01～10（list/attach/logs/stop/kill/rm/respawn/已移除子命令/不存在工作階段/help），CI 已顯示 sa220_ 10 項與 session 291 項等通過。未引入備份／暫存檔、巢狀重複目錄、crates/ 外 .rs、衝突標記或憑證。

備註：
- docs/usage.md:4879 的 private-key 可疑項為自動檢查預列的既存內容，與本 PR 改動區塊（約 line 1096-1115）無關，不列為本 PR 缺陷。
- docs/acceptance/SA-220.md 與 tests/acceptance/SA-220.sh 仍記錄舊行為（`session create` / `respawn-one` 回 rc=0），依 REQ-219 相容性節建議更新，但不在本 PR 實作範圍內；CI 以 Rust 整合測試為準，不阻礙合併。
