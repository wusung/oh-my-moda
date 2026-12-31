**Task ID:** PR-1146-review
**From:** 推進器（review-start.sh，自動）
**To:** review（非常駐 tab）
**Background:** 任務 D-401 的 PR #1146（swe 分支 `D-401-swe-20262792`）等 review（作者、審查者、合併者分開：你只審，合併由 platform 經腳本或使用者執行）。CI 的 build／test／lint 與 merge-guard 由腳本另外判定。你的判定決定是否合入 main：PASS → platform 以腳本用 merge commit 合併（碰資源類／策略面則改由使用者在 GitHub 合併）；FAIL → 退回該任務在原分支修正後重推。
**PR head：** db38d2cde007ecafb0fd52a46514139ced7ea3cf
**Scope:** 只審查、只讀。你只有 Read／Grep／Glob 與 Edit（權限只允許 Edit 本單；其他工具與寫入一律被拒、不會詢問）；唯一可寫的是本單最後的 Reply 區。審查資料都在 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-1146/。review tab 不需回報 AGENTS.md hash（非常駐工具角色）。

## 本批任務
| Task ID | 合併單（含驗收條件） | 任務完整 diff（依序讀完） | 新增／刪除行 |
|---|---|---|---|
| D-401 | /home/ubuntu/Workspace/oh-my-moda/handoff/D-401-merge-platform.md | /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-1146/PR.diff | 382／14 |

**Steps:**（每步用真的 tool 呼叫；不載入其他 skill）
1. Read /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-1146/checks.md 與 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-1146/files.txt：記下自動檢查列出的項目與改了哪些檔。
2. Read 上表的 PR 紀錄（swe 寫的說明與驗收條件、REQ 編號）；有 REQ 編號就用 Grep（pattern `REQ-<編號>`，path /home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/requirements/sa，files_with_matches）找到檔案後 Read 其功能描述與驗收條件。
3. Read 上表列出的 diff 檔，全部讀完（檔案長就用 offset 分段讀到結尾）。
4. 核對：改動是否符合驗收條件與 REQ；有無明顯正確性 bug（邏輯錯、panic／unwrap 於使用者輸入、錯誤被吞掉）、刪掉既有行為、與任務無關的改動、改 scripts／hooks、備份暫存檔、巢狀重複目錄、crates/ 外不會編譯的 .rs、憑證。不確定是否為缺陷 → 寫進 Reply 的「**備註：**」區並判 PASS，不列 FAIL。以「測試會失敗」作為 FAIL 理由前，先查同一 head 的 CI 結果；CI 已顯示該測試 PASS，則不得以此為 FAIL 理由；CI 尚未跑完則等 CI 結果。
5. 用 Edit 在本單最後一行（Reply 標題行，括號註明判定寫在此行之後）之後寫判定（old_string＝Read 本單取得的最後一行，逐字複製；全檔只有它是完整的標題行）。格式：「**Head：** <PR head 40 位>」下一行「**Review：** PASS」或「**Review：** FAIL」（全單各一行、不放在 ``` 區塊或 > 引用內）；FAIL 時每個有問題的任務一行「- <TaskID>｜實作缺陷｜<理由>」或「- <TaskID>｜需求待釐清｜<理由>」（沒問題的任務不列，摘要寫成一般段落、不用清單符號）；判定標準：只有可重現的缺陷（寫出輸入／狀態→錯誤結果與 file:line）、未達成的驗收條件（引用條文）、安全或資料遺失問題、違反產品原則或 CI 必要規範、會讓流程腳本讀錯的文件內容（例：合併衝突標記）才 FAIL；其餘（文件小錯、設計取捨、既存問題、推測性風險）寫在 Reply 最後的「**備註：**」區（每條一行「- …」，不用 ｜ 格式）並判 PASS。宣稱「缺少／未列」前須 Grep 查證（含交接單與同號的多個 REQ 檔）。。Head 照抄 `db38d2cde007ecafb0fd52a46514139ced7ea3cf`（40 位，不可縮短）。要改判定就 Edit 原有的兩行，不要再加一組。
6. Read /home/ubuntu/Workspace/oh-my-moda/handoff/PR-1146-review.md（offset 用最後 20 行）確認判定格式正確。完成後本輪結束：不 prompt 任何人；推進器讀到判定會自動處理並關本 tab。

## Reply（review 判定寫在此行之後）

**Head：** db38d2cde007ecafb0fd52a46514139ced7ea3cf
**Review：** PASS

本 PR（D-401、D-402，4 commit）僅改 `ommd purge` 的家目錄解析與 `<key>` 連結鍵目錄的刪除守衛：無 scripts／hooks／.claude／.github／AGENTS.md 改動、無 crates/ 外 .rs、無巢狀重複目錄、無備份暫存檔、無衝突標記、無憑證；同 head CI 已顯示 d401_ 5/5、d402_ 1/1、purge 64/64、sa344_ 18/18 全通過，不以測試失敗為 FAIL 理由。

對照 REQ-069（oh-my-moda/docs/requirements/sa/REQ-069-purge-command.md）：
- D-401（FR-069-21、AC-069-23）：`purge/linked.rs` 新增 `PurgeItem::refusal()`，`<key>`（`~/.claude/projects/<key>`）是符號連結時，其下 transcripts/tasks/file-history 三項在刪除當下拒絕（`delete()` 回 `Err`），互動／`-y`／`--all` 皆經此檢查，其他項目仍照常刪除，整體以結束碼 1 結束；`--dry-run` 與確認清單以 `Would NOT delete` 與保留說明標示，`--all` 的 `~/.claude.json` 條目照常移除；`~/.claude` 與 `projects` 為連結時照常跟隨。
- D-402（FR-069-22）：`purge/home.rs` `purge_home()`，Unix 僅接受絕對路徑的 `HOME`（None／空字串／相對路徑皆拒），其他平台沿用 `dirs::home_dir()`；`run()` 在任何刪除前失敗並以結束碼 1 結束，不刪除任何資料；新增單元測試 `only_an_absolute_home_is_accepted`。

備註：
- docs/usage.md:4851 的「private-key」為自動檢查命中，實為既有 TLS 用戶端金鑰環境變數的說明文字，非實際憑證，亦不在本 PR 改動範圍，不列為問題。
- docs/notes/swe/D-401.md 已自揭「檢查與刪除之間仍有時間差（同一使用者的其他行程可在其間換成連結），未處理」，屬已知設計取捨，非可重現缺陷，PASS 時備註。
