**Task ID:** PR-721-review
**From:** 推進器（review-start.sh，自動）
**To:** review（非常駐 tab）
**Background:** 任務 SA-323 的 PR #721（swe 分支 `SA-323-swe-20262330`）等 review（作者、審查者、合併者分開：你只審，合併由 platform 經腳本或使用者執行）。CI 的 build／test／lint 與 merge-guard 由腳本另外判定。你的判定決定是否合入 main：PASS → platform 以腳本用 merge commit 合併（碰資源類／策略面則改由使用者在 GitHub 合併）；FAIL → 退回該任務在原分支修正後重推。
**PR head：** 5c5c309056f42d94bd9cba511d082ee39592981f
**Scope:** 只審查、只讀。你只有 Read／Grep／Glob 與 Edit（權限只允許 Edit 本單；其他工具與寫入一律被拒、不會詢問）；唯一可寫的是本單最後的 Reply 區。審查資料都在 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-721/。review tab 不需回報 AGENTS.md hash（非常駐工具角色）。

## 本批任務
| Task ID | 合併單（含驗收條件） | 任務完整 diff（依序讀完） | 新增／刪除行 |
|---|---|---|---|
| SA-323 | /home/ubuntu/Workspace/oh-my-moda/handoff/SA-323-merge-platform.md | /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-721/PR.part-00.diff /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-721/PR.part-01.diff | 1377／290 |

**Steps:**（每步用真的 tool 呼叫；不載入其他 skill）
1. Read /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-721/checks.md 與 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-721/files.txt：記下自動檢查列出的項目與改了哪些檔。
2. Read 上表的 PR 紀錄（swe 寫的說明與驗收條件、REQ 編號）；有 REQ 編號就用 Grep（pattern `REQ-<編號>`，path /home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/requirements/sa，files_with_matches）找到檔案後 Read 其功能描述與驗收條件。
3. Read 上表列出的 diff 檔，全部讀完（檔案長就用 offset 分段讀到結尾）。
4. 核對：改動是否符合驗收條件與 REQ；有無明顯正確性 bug（邏輯錯、panic／unwrap 於使用者輸入、錯誤被吞掉）、刪掉既有行為、與任務無關的改動、改 scripts／hooks、備份暫存檔、巢狀重複目錄、crates/ 外不會編譯的 .rs、憑證。有疑義但不確定是缺陷 → 分類寫「需求待釐清」。
5. 用 Edit 在本單最後一行（Reply 標題行，括號註明判定寫在此行之後）之後寫判定（old_string＝Read 本單取得的最後一行，逐字複製；全檔只有它是完整的標題行）。格式：「**Head：** <PR head 40 位>」下一行「**Review：** PASS」或「**Review：** FAIL」（全單各一行、不放在 ``` 區塊或 > 引用內）；FAIL 時每個有問題的任務一行「- <TaskID>｜實作缺陷｜<理由>」或「- <TaskID>｜需求待釐清｜<理由>」（沒問題的任務不列，摘要寫成一般段落、不用清單符號）。Head 照抄 `5c5c309056f42d94bd9cba511d082ee39592981f`（40 位，不可縮短）。要改判定就 Edit 原有的兩行，不要再加一組。
6. Read /home/ubuntu/Workspace/oh-my-moda/handoff/PR-721-review.md（offset 用最後 20 行）確認判定格式正確。完成後本輪結束：不 prompt 任何人；推進器讀到判定會自動處理並關本 tab。

## Reply（review 判定寫在此行之後）

**Head：** 5c5c309056f42d94bd9cba511d082ee39592981f
**Review：** PASS

審查方式：讀完兩個 diff 檔、REQ-298、派工單，以及 worktree 內相關的 `options.rs`、`wrapper.rs`、`vars.rs`、`matcher.rs`、`links.rs`、`bash_script.rs`、`loop_.rs`。只讀程式碼，未執行測試；測試結果以 CI 為準。

符合項目：C40、C42 的每個指令都有對應的判定與測試，`cat` 七種寫法、複合命令、符號連結、子代理、hook 改寫都有測試。合併順序為 deny ＞ ask ＞ allow，allow 的檔案規則不放行 Bash（AC-298-52）；命中 ask 時，受理程式清單與存檔輸出的豁免不會改成放行。`protected/walk.rs` 的走訪與原 `command.rs` 逐段比對，行為相同。改動都在任務範圍內。

與現行條文的差異，不列為本單缺陷：REQ-298 的 FR-298-10「規則對應」與 AC-298-53 是派工後才加入的 PM 裁決。本 PR 仍讓 deny `Read(路徑)` 擋下只寫入的目標（例 `cp .env.example .env`），deny `Edit(路徑)` 也不擋 `cp` 的來源。這兩點已由 D-223 處理，且其派工前置就是本 PR 先合入。D-223 須與本 PR 同在 v0.11.0。

需 lead 追蹤，不擋合併。其一，效能：swe 自測（機器負載約 34）`~/` 規則中位數 1.26 ms、各項 p95 1.1～1.7 ms，超過 NFR-298-03 的 1 ms，尚無低負載數據。其二，`docs/usage.md:2033` 寫 `--permission-prompt-tool` 改寫參數後仍會重驗 deny 規則，對 Bash 不成立；swe 說明 `Bash(…)` 的 deny 原本也是如此，本 PR 已揭露但未修，建議另開單。
