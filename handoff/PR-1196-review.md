**Task ID:** PR-1196-review
**From:** 推進器（review-start.sh，自動）
**To:** review（非常駐 tab）
**Background:** 任務 D-391 的 PR #1196（swe 分支 `D-391-swe-20262825`）等 review（作者、審查者、合併者分開：你只審，合併由 platform 經腳本或使用者執行）。CI 的 build／test／lint 與 merge-guard 由腳本另外判定。你的判定決定是否合入 main：PASS → platform 以腳本用 merge commit 合併（碰資源類／策略面則改由使用者在 GitHub 合併）；FAIL → 退回該任務在原分支修正後重推。
**PR head：** c9dea4634988dc382b49fa8e2ba9dfe3c8a7ab16
**Scope:** 只審查、只讀。你只有 Read／Grep／Glob 與 Edit（權限只允許 Edit 本單；其他工具與寫入一律被拒、不會詢問）；唯一可寫的是本單最後的 Reply 區。審查資料都在 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-1196/。review tab 不需回報 AGENTS.md hash（非常駐工具角色）。

## 本批任務
| Task ID | 合併單（含驗收條件） | 任務完整 diff（依序讀完） | 新增／刪除行 |
|---|---|---|---|
| D-391 | /home/ubuntu/Workspace/oh-my-moda/handoff/D-391-merge-platform.md | /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-1196/PR.diff | 189／101 |

**Steps:**（每步用真的 tool 呼叫；不載入其他 skill）
1. Read /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-1196/checks.md 與 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-1196/files.txt：記下自動檢查列出的項目與改了哪些檔。
2. Read 上表的 PR 紀錄（swe 寫的說明與驗收條件、REQ 編號）；有 REQ 編號就用 Grep（pattern `REQ-<編號>`，path /home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/requirements/sa，files_with_matches）找到檔案後 Read 其功能描述與驗收條件。
3. Read 上表列出的 diff 檔，全部讀完（檔案長就用 offset 分段讀到結尾）。
4. 核對：改動是否符合驗收條件與 REQ；有無明顯正確性 bug（邏輯錯、panic／unwrap 於使用者輸入、錯誤被吞掉）、刪掉既有行為、與任務無關的改動、改 scripts／hooks、備份暫存檔、巢狀重複目錄、crates/ 外不會編譯的 .rs、憑證。不確定是否為缺陷 → 寫進 Reply 的「**備註：**」區並判 PASS，不列 FAIL。以「測試會失敗」作為 FAIL 理由前，先查同一 head 的 CI 結果；CI 已顯示該測試 PASS，則不得以此為 FAIL 理由；CI 尚未跑完則等 CI 結果。
5. 用 Edit 在本單最後一行（Reply 標題行，括號註明判定寫在此行之後）之後寫判定（old_string＝Read 本單取得的最後一行，逐字複製；全檔只有它是完整的標題行）。格式：「**Head：** <PR head 40 位>」下一行「**Review：** PASS」或「**Review：** FAIL」（全單各一行、不放在 ``` 區塊或 > 引用內）；FAIL 時每個有問題的任務一行「- <TaskID>｜實作缺陷｜<理由>」或「- <TaskID>｜需求待釐清｜<理由>」（沒問題的任務不列，摘要寫成一般段落、不用清單符號）；判定標準：只有可重現的缺陷（寫出輸入／狀態→錯誤結果與 file:line）、未達成的驗收條件（引用條文）、安全或資料遺失問題、違反產品原則或 CI 必要規範、會讓流程腳本讀錯的文件內容（例：合併衝突標記）才 FAIL；其餘（文件小錯、設計取捨、既存問題、推測性風險）寫在 Reply 最後的「**備註：**」區（每條一行「- …」，不用 ｜ 格式）並判 PASS。宣稱「缺少／未列」前須 Grep 查證（含交接單與同號的多個 REQ 檔）。。Head 照抄 `c9dea4634988dc382b49fa8e2ba9dfe3c8a7ab16`（40 位，不可縮短）。要改判定就 Edit 原有的兩行，不要再加一組。
6. Read /home/ubuntu/Workspace/oh-my-moda/handoff/PR-1196-review.md（offset 用最後 20 行）確認判定格式正確。完成後本輪結束：不 prompt 任何人；推進器讀到判定會自動處理並關本 tab。

## Reply（review 判定寫在此行之後）

**Head：** c9dea4634988dc382b49fa8e2ba9dfe3c8a7ab16
**Review：** PASS

**備註：**
- 驗收條件核對：AC-250-04-01（前景 timeout 以 ms 生效、預設 120000 ms、上限 600000 ms、`OMMD_BASH_TIMEOUT_SECS` 保留、逾時移入背景、`CLAUDE_CODE_DISABLE_BACKGROUND_TASKS=1` 終止）與 AC-250-04-03（description 出現在執行與權限詢問畫面）皆符合；對應 REQ-250 FR-250-04-01／FR-250-04-03。
- CI 先前單一失敗 `d225_bash_shell::ac13_the_description_names_bash_and_never_changes` 已在本 PR 修正（說明文字扣除同步為 `(120000 ms by default)`），run 53063026213 QUICK PASS，不列為缺陷。
- 訊息格式由秒改為毫秒（`proc_group.rs` `Command timed out after Nms`、`migrate.rs` `...within its Nms timeout...`、`about.rs` 預設文字 120000 ms），對應測試（`proc_group/tests.rs`、`sa191_seg2_foreground.rs`、`d225_bash_shell.rs`）與新增單元測試已同步，內部一致。
- `bash_timeout_ms` 優先序：每次呼叫 `timeout`(ms) ＞ `OMMD_BASH_TIMEOUT_SECS`(秒) ＞ 預設 120000 ms；`BASH_DEFAULT_TIMEOUT_MS` 調高預設（超過上限時連帶抬上限）、`BASH_MAX_TIMEOUT_MS` 調高上限、超過上限壓到上限不報錯，與 FR-250-04-01 一致。
- `OMMD_BASH_TIMEOUT_SECS` 非數字時由舊行為的 stderr warning 改為靜默忽略預設，屬輕微行為差異，不列為缺陷；其餘為設計取捨，不影響合入判斷。
