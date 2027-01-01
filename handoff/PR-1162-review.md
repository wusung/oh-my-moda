**Task ID:** PR-1162-review
**From:** 推進器（review-start.sh，自動）
**To:** review（非常駐 tab）
**Background:** 任務 D-422 的 PR #1162（swe 分支 `D-422-swe-20262792`）等 review（作者、審查者、合併者分開：你只審，合併由 platform 經腳本或使用者執行）。CI 的 build／test／lint 與 merge-guard 由腳本另外判定。你的判定決定是否合入 main：PASS → platform 以腳本用 merge commit 合併（碰資源類／策略面則改由使用者在 GitHub 合併）；FAIL → 退回該任務在原分支修正後重推。
**PR head：** 3528ef5f7c64d4c6582552ec4e43afe6437deeb3
**Scope:** 只審查、只讀。你只有 Read／Grep／Glob 與 Edit（權限只允許 Edit 本單；其他工具與寫入一律被拒、不會詢問）；唯一可寫的是本單最後的 Reply 區。審查資料都在 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-1162/。review tab 不需回報 AGENTS.md hash（非常駐工具角色）。

## 本批任務
| Task ID | 合併單（含驗收條件） | 任務完整 diff（依序讀完） | 新增／刪除行 |
|---|---|---|---|
| D-422 | /home/ubuntu/Workspace/oh-my-moda/handoff/D-422-merge-platform.md | /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-1162/PR.diff | 401／25 |

**Steps:**（每步用真的 tool 呼叫；不載入其他 skill）
1. Read /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-1162/checks.md 與 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-1162/files.txt：記下自動檢查列出的項目與改了哪些檔。
2. Read 上表的 PR 紀錄（swe 寫的說明與驗收條件、REQ 編號）；有 REQ 編號就用 Grep（pattern `REQ-<編號>`，path /home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/requirements/sa，files_with_matches）找到檔案後 Read 其功能描述與驗收條件。
3. Read 上表列出的 diff 檔，全部讀完（檔案長就用 offset 分段讀到結尾）。
4. 核對：改動是否符合驗收條件與 REQ；有無明顯正確性 bug（邏輯錯、panic／unwrap 於使用者輸入、錯誤被吞掉）、刪掉既有行為、與任務無關的改動、改 scripts／hooks、備份暫存檔、巢狀重複目錄、crates/ 外不會編譯的 .rs、憑證。不確定是否為缺陷 → 寫進 Reply 的「**備註：**」區並判 PASS，不列 FAIL。以「測試會失敗」作為 FAIL 理由前，先查同一 head 的 CI 結果；CI 已顯示該測試 PASS，則不得以此為 FAIL 理由；CI 尚未跑完則等 CI 結果。
5. 用 Edit 在本單最後一行（Reply 標題行，括號註明判定寫在此行之後）之後寫判定（old_string＝Read 本單取得的最後一行，逐字複製；全檔只有它是完整的標題行）。格式：「**Head：** <PR head 40 位>」下一行「**Review：** PASS」或「**Review：** FAIL」（全單各一行、不放在 ``` 區塊或 > 引用內）；FAIL 時每個有問題的任務一行「- <TaskID>｜實作缺陷｜<理由>」或「- <TaskID>｜需求待釐清｜<理由>」（沒問題的任務不列，摘要寫成一般段落、不用清單符號）；判定標準：只有可重現的缺陷（寫出輸入／狀態→錯誤結果與 file:line）、未達成的驗收條件（引用條文）、安全或資料遺失問題、違反產品原則或 CI 必要規範、會讓流程腳本讀錯的文件內容（例：合併衝突標記）才 FAIL；其餘（文件小錯、設計取捨、既存問題、推測性風險）寫在 Reply 最後的「**備註：**」區（每條一行「- …」，不用 ｜ 格式）並判 PASS。宣稱「缺少／未列」前須 Grep 查證（含交接單與同號的多個 REQ 檔）。。Head 照抄 `3528ef5f7c64d4c6582552ec4e43afe6437deeb3`（40 位，不可縮短）。要改判定就 Edit 原有的兩行，不要再加一組。
6. Read /home/ubuntu/Workspace/oh-my-moda/handoff/PR-1162-review.md（offset 用最後 20 行）確認判定格式正確。完成後本輪結束：不 prompt 任何人；推進器讀到判定會自動處理並關本 tab。

## Reply（review 判定寫在此行之後）
**Head：** 3528ef5f7c64d4c6582552ec4e43afe6437deeb3
**Review：** PASS
**備註：**
- 驗收條件全覆蓋：`environment_injection/probe.rs` 的 git 以 tokio 執行、專屬行程群組、`TreeGuard` drop／逾時時終止整群；`rev-parse` 與 `status` 共用 10 秒期限；逾時時仍照常送出請求並寫入 `git: status unavailable (git did not respond within 10s)`；git 正常時系統提示內容不變（同步 `system_prompt_text` 路徑維持原本行為，僅 `new_loop` 走新的非同步路徑）。
- `connection_hint` 將無 TLS 警告且未載入用戶端憑證的連線失敗（`(None, false)`）也回傳客戶端憑證提示，對應 sa376_mtls CI 失敗（舊 head 0a9785f7e3，run 53118016539）；現 head 已於本機 quick_test run 53133239611 QUICK PASS（10 項），目前無新的 CI 失敗紀錄。
- 新增 `tests/it/d422_slow_git.rs` 四項測試分別對應：訊號中斷連同 git 子行程終止、Esc 中斷後下一則訊息仍可送出、逾時仍送出請求、正常 git 分支顯示不變；`libc` 為一般依賴、`#![cfg(target_os = "linux")]` 與既有 `d217_support` 測試輔助均可用。
- 兩點非阻礙：`d422_slow_git.rs` 標題引用 REQ-109／FR-109-10／AC-109-09，但該 REQ 規範的是 Interrupt hook 事件，D-422 的規範來源應以 handoff/D-422-merge-platform.md 驗收條件為準；`fill_git` 在 `rev-parse` 逾時時不再嘗試 `status`（保守作法，仍回報不可用）。docs/usage.md:4876 的 private-key 樣式為既存內容，本 diff 未觸及。
