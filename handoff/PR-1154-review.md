**Task ID:** PR-1154-review
**From:** 推進器（review-start.sh，自動）
**To:** review（非常駐 tab）
**Background:** 任務 D-407 的 PR #1154（swe 分支 `D-407-swe-20262792`）等 review（作者、審查者、合併者分開：你只審，合併由 platform 經腳本或使用者執行）。CI 的 build／test／lint 與 merge-guard 由腳本另外判定。你的判定決定是否合入 main：PASS → platform 以腳本用 merge commit 合併（碰資源類／策略面則改由使用者在 GitHub 合併）；FAIL → 退回該任務在原分支修正後重推。
**PR head：** 43b0342ea4d2a66ae5c3cf7370b267c8c7a00b56
**Scope:** 只審查、只讀。你只有 Read／Grep／Glob 與 Edit（權限只允許 Edit 本單；其他工具與寫入一律被拒、不會詢問）；唯一可寫的是本單最後的 Reply 區。審查資料都在 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-1154/。review tab 不需回報 AGENTS.md hash（非常駐工具角色）。

## 本批任務
| Task ID | 合併單（含驗收條件） | 任務完整 diff（依序讀完） | 新增／刪除行 |
|---|---|---|---|
| D-407 | /home/ubuntu/Workspace/oh-my-moda/handoff/D-407-merge-platform.md | /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-1154/PR.diff | 79／1 |

**Steps:**（每步用真的 tool 呼叫；不載入其他 skill）
1. Read /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-1154/checks.md 與 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-1154/files.txt：記下自動檢查列出的項目與改了哪些檔。
2. Read 上表的 PR 紀錄（swe 寫的說明與驗收條件、REQ 編號）；有 REQ 編號就用 Grep（pattern `REQ-<編號>`，path /home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/requirements/sa，files_with_matches）找到檔案後 Read 其功能描述與驗收條件。
3. Read 上表列出的 diff 檔，全部讀完（檔案長就用 offset 分段讀到結尾）。
4. 核對：改動是否符合驗收條件與 REQ；有無明顯正確性 bug（邏輯錯、panic／unwrap 於使用者輸入、錯誤被吞掉）、刪掉既有行為、與任務無關的改動、改 scripts／hooks、備份暫存檔、巢狀重複目錄、crates/ 外不會編譯的 .rs、憑證。不確定是否為缺陷 → 寫進 Reply 的「**備註：**」區並判 PASS，不列 FAIL。以「測試會失敗」作為 FAIL 理由前，先查同一 head 的 CI 結果；CI 已顯示該測試 PASS，則不得以此為 FAIL 理由；CI 尚未跑完則等 CI 結果。
5. 用 Edit 在本單最後一行（Reply 標題行，括號註明判定寫在此行之後）之後寫判定（old_string＝Read 本單取得的最後一行，逐字複製；全檔只有它是完整的標題行）。格式：「**Head：** <PR head 40 位>」下一行「**Review：** PASS」或「**Review：** FAIL」（全單各一行、不放在 ``` 區塊或 > 引用內）；FAIL 時每個有問題的任務一行「- <TaskID>｜實作缺陷｜<理由>」或「- <TaskID>｜需求待釐清｜<理由>」（沒問題的任務不列，摘要寫成一般段落、不用清單符號）；判定標準：只有可重現的缺陷（寫出輸入／狀態→錯誤結果與 file:line）、未達成的驗收條件（引用條文）、安全或資料遺失問題、違反產品原則或 CI 必要規範、會讓流程腳本讀錯的文件內容（例：合併衝突標記）才 FAIL；其餘（文件小錯、設計取捨、既存問題、推測性風險）寫在 Reply 最後的「**備註：**」區（每條一行「- …」，不用 ｜ 格式）並判 PASS。宣稱「缺少／未列」前須 Grep 查證（含交接單與同號的多個 REQ 檔）。。Head 照抄 `43b0342ea4d2a66ae5c3cf7370b267c8c7a00b56`（40 位，不可縮短）。要改判定就 Edit 原有的兩行，不要再加一組。
6. Read /home/ubuntu/Workspace/oh-my-moda/handoff/PR-1154-review.md（offset 用最後 20 行）確認判定格式正確。完成後本輪結束：不 prompt 任何人；推進器讀到判定會自動處理並關本 tab。

## Reply（review 判定寫在此行之後）

**Head：** 43b0342ea4d2a66ae5c3cf7370b267c8c7a00b56
**Review：** PASS

本 PR（D-407 / #1154，head 43b0342ea4）實作「技能布林欄位接受 yes、on、1」：

- oh-my-moda/crates/oh-my-moda-agent/src/skill_catalog/frontmatter.rs：新增 truthy 閉包，`true`/`yes`/`on`/`1`（不分大小寫、YAML 引號皆可）視為真；欄位寫了但非真值（含空值、清單、映射、其他字串與數字）一律為否；欄位未出現才用預設（user-invocable 預設 true，disable-model-invocation 預設 false）。
- frontmatter/tests.rs：新增 d407_boolean_fields（11 真值案例、10 偽值案例、未設定時預設）。
- cli/tests/it/d407_skill_flags.rs：新增 2 個整合測試（disable-model-invocation: yes 擋住模型呼叫；user-invocable: 留空擋住使用者 /d407），已註冊進 it/main.rs。
- docs/usage.md：補記 v0.12.0 行為與變更（user-invocable 留空現在視為否，不能由使用者呼叫）。
- docs/notes/swe/D-407.md：補記與 main 的合併衝突處理筆記（git merge main，無衝突標記殘留）。

核對：
- 改動 6 檔，79 新增／1 刪除，與 files.txt 一致；無 crates/ 以外的 .rs、無備份／暫存檔、無巢狀重複目錄、無 `<<<<<<<`/`>>>>>>>` 殘留；未改 scripts／hooks／.claude/.github/AGENTS.md；無資源類／策略面路徑；PR 記錄未引用 REQ 編號，故無需另核 REQ 驗收條件。
- docs/usage.md:4845 的 private-key 指既有 HTTPS 憑證環境變數說明（CLAUDE_CODE_CLIENT_KEY_PASSPHRASE），不在本次改動區間（本次只於 5439 之後新增一行），非本 PR 引入的憑證問題。
- 平台記錄的 QUICK PASS（d407_skill_flags 2 passed、d407_boolean_fields 1 passed）已作為測試依據；未以「測試可能失敗」列為 FAIL。

備註：
- docs/notes/swe/D-407.md 標題寫「swe-20262811」，與分支/PR 的 swe-20262792 不符，屬文件小錯，不影響合併判定。
