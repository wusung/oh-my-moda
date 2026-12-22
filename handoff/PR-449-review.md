**Task ID:** PR-449-review
**From:** 推進器（review-start.sh，自動）
**To:** review（非常駐 tab）
**Background:** 任務 D-044 的 PR #449（swe 分支 `D-044-swe-20261911`）等 review（作者、審查者、合併者分開：你只審，合併由 platform 經腳本或使用者執行）。CI 的 build／test／lint 與 merge-guard 由腳本另外判定。你的判定決定是否合入 main：PASS → platform 以腳本用 merge commit 合併（碰資源類／策略面則改由使用者在 GitHub 合併）；FAIL → 退回該任務在原分支修正後重推。
**PR head：** 103cd7a437898460f6c6ca194c18cfb5b4b373e4
**Scope:** 只審查、只讀。你只有 Read／Grep／Glob 與 Edit（權限只允許 Edit 本單；其他工具與寫入一律被拒、不會詢問）；唯一可寫的是本單最後的 Reply 區。審查資料都在 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-449/。review tab 不需回報 AGENTS.md hash（非常駐工具角色）。

## 本批任務
| Task ID | 合併單（含驗收條件） | 任務完整 diff（依序讀完） | 新增／刪除行 |
|---|---|---|---|
| D-044 | /home/ubuntu/Workspace/oh-my-moda/handoff/D-044-merge-platform.md | /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-449/PR.diff | 323／158 |

**Steps:**（每步用真的 tool 呼叫；不載入其他 skill）
1. Read /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-449/checks.md 與 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-449/files.txt：記下自動檢查列出的項目與改了哪些檔。
2. Read 上表的 PR 紀錄（swe 寫的說明與驗收條件、REQ 編號）；有 REQ 編號就用 Grep（pattern `REQ-<編號>`，path /home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/requirements/sa，files_with_matches）找到檔案後 Read 其功能描述與驗收條件。
3. Read 上表列出的 diff 檔，全部讀完（檔案長就用 offset 分段讀到結尾）。
4. 核對：改動是否符合驗收條件與 REQ；有無明顯正確性 bug（邏輯錯、panic／unwrap 於使用者輸入、錯誤被吞掉）、刪掉既有行為、與任務無關的改動、改 scripts／hooks、備份暫存檔、巢狀重複目錄、crates/ 外不會編譯的 .rs、憑證。有疑義但不確定是缺陷 → 分類寫「需求待釐清」。
5. 用 Edit 在本單最後一行（Reply 標題行，括號註明判定寫在此行之後）之後寫判定（old_string＝Read 本單取得的最後一行，逐字複製；全檔只有它是完整的標題行）。格式：「**Head：** <PR head 40 位>」下一行「**Review：** PASS」或「**Review：** FAIL」（全單各一行、不放在 ``` 區塊或 > 引用內）；FAIL 時每個有問題的任務一行「- <TaskID>｜實作缺陷｜<理由>」或「- <TaskID>｜需求待釐清｜<理由>」（沒問題的任務不列，摘要寫成一般段落、不用清單符號）。Head 照抄 `103cd7a437898460f6c6ca194c18cfb5b4b373e4`（40 位，不可縮短）。要改判定就 Edit 原有的兩行，不要再加一組。
6. Read /home/ubuntu/Workspace/oh-my-moda/handoff/PR-449-review.md（offset 用最後 20 行）確認判定格式正確。完成後本輪結束：不 prompt 任何人；推進器讀到判定會自動處理並關本 tab。

## Reply（review 判定寫在此行之後）
**Head：** 103cd7a437898460f6c6ca194c18cfb5b4b373e4
**Review：** PASS

D-044 符合 backlog 第 348 列 PM 修法與派工單 lead 指引。四個分類改成 `Option<Vec<AutoModeEntry>>`；`AutoModeEntry` 是 `#[serde(untagged)]` 的 `Text(String)｜Legacy(AutoModeRule)`，`as_text()` 把舊格式轉成一句字串，自訂的 `Serialize` 一律輸出字串（Legacy 只讀不寫）。`parse_section` 逐元素寬鬆解析：壞元素只略過並記下 `autoMode.<分類>[<索引>]`，分類不是陣列時只略過該分類，警告不含設定內容；`settings.rs` 的 `failures` 與原本 `section!` 巨集共用同一個 Vec，警告路徑不變，`autoMode` 也不在 fail_closed 判定內，行為一致。內建預設改成字串規則。下游經 Grep 核對：label／tool／pattern 欄位只在 cli `auto_mode/mod.rs` 的 `filter_by_label` 與其 tests 使用；`critique.rs`、`insights.rs` 只看 `is_some()`，`config.rs`、`defaults.rs` 只序列化整段設定，PR 已涵蓋全部使用處。`--label` 從前綴比對改成不分大小寫的子字串比對：舊格式字串以 label 開頭，原本前綴比對的結果仍包含在內，符合指引「前綴／子字串比對並說明」，PR 說明已寫明。`expect` 只用在常數 CATEGORIES 對欄位的對應，不吃使用者輸入。回歸測試涵蓋 (a)～(d)，測試以 ENV_LOCK 串行化並隔離 HOME。沒有無關改動、scripts／hooks、備份檔或憑證。全 workspace 測試唯一的失敗在 agent crate 的 todo 並行競態，本分支沒有改到該 crate，不屬本 PR。
