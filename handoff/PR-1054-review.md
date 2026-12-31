**Task ID:** PR-1054-review
**From:** 推進器（review-start.sh，自動）
**To:** review（非常駐 tab）
**Background:** 任務 SA-347 的 PR #1054（swe 分支 `SA-347-swe-20262713`）等 review（作者、審查者、合併者分開：你只審，合併由 platform 經腳本或使用者執行）。CI 的 build／test／lint 與 merge-guard 由腳本另外判定。你的判定決定是否合入 main：PASS → platform 以腳本用 merge commit 合併（碰資源類／策略面則改由使用者在 GitHub 合併）；FAIL → 退回該任務在原分支修正後重推。
**PR head：** a2ca935bfb8512fd5da31100b8fb8faf204e534d
**Scope:** 只審查、只讀。你只有 Read／Grep／Glob 與 Edit（權限只允許 Edit 本單；其他工具與寫入一律被拒、不會詢問）；唯一可寫的是本單最後的 Reply 區。審查資料都在 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-1054/。review tab 不需回報 AGENTS.md hash（非常駐工具角色）。

## 本批任務
| Task ID | 合併單（含驗收條件） | 任務完整 diff（依序讀完） | 新增／刪除行 |
|---|---|---|---|
| SA-347 | /home/ubuntu/Workspace/oh-my-moda/handoff/SA-347-merge-platform.md | /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-1054/PR.diff | 955／5 |

**Steps:**（每步用真的 tool 呼叫；不載入其他 skill）
1. Read /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-1054/checks.md 與 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-1054/files.txt：記下自動檢查列出的項目與改了哪些檔。
2. Read 上表的 PR 紀錄（swe 寫的說明與驗收條件、REQ 編號）；有 REQ 編號就用 Grep（pattern `REQ-<編號>`，path /home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/requirements/sa，files_with_matches）找到檔案後 Read 其功能描述與驗收條件。
3. Read 上表列出的 diff 檔，全部讀完（檔案長就用 offset 分段讀到結尾）。
4. 核對：改動是否符合驗收條件與 REQ；有無明顯正確性 bug（邏輯錯、panic／unwrap 於使用者輸入、錯誤被吞掉）、刪掉既有行為、與任務無關的改動、改 scripts／hooks、備份暫存檔、巢狀重複目錄、crates/ 外不會編譯的 .rs、憑證。不確定是否為缺陷 → 寫進 Reply 的「**備註：**」區並判 PASS，不列 FAIL。以「測試會失敗」作為 FAIL 理由前，先查同一 head 的 CI 結果；CI 已顯示該測試 PASS，則不得以此為 FAIL 理由；CI 尚未跑完則等 CI 結果。
5. 用 Edit 在本單最後一行（Reply 標題行，括號註明判定寫在此行之後）之後寫判定（old_string＝Read 本單取得的最後一行，逐字複製；全檔只有它是完整的標題行）。格式：「**Head：** <PR head 40 位>」下一行「**Review：** PASS」或「**Review：** FAIL」（全單各一行、不放在 ``` 區塊或 > 引用內）；FAIL 時每個有問題的任務一行「- <TaskID>｜實作缺陷｜<理由>」或「- <TaskID>｜需求待釐清｜<理由>」（沒問題的任務不列，摘要寫成一般段落、不用清單符號）；判定標準：只有可重現的缺陷（寫出輸入／狀態→錯誤結果與 file:line）、未達成的驗收條件（引用條文）、安全或資料遺失問題、違反產品原則或 CI 必要規範、會讓流程腳本讀錯的文件內容（例：合併衝突標記）才 FAIL；其餘（文件小錯、設計取捨、既存問題、推測性風險）寫在 Reply 最後的「**備註：**」區（每條一行「- …」，不用 ｜ 格式）並判 PASS。宣稱「缺少／未列」前須 Grep 查證（含交接單與同號的多個 REQ 檔）。。Head 照抄 `a2ca935bfb8512fd5da31100b8fb8faf204e534d`（40 位，不可縮短）。要改判定就 Edit 原有的兩行，不要再加一組。
6. Read /home/ubuntu/Workspace/oh-my-moda/handoff/PR-1054-review.md（offset 用最後 20 行）確認判定格式正確。完成後本輪結束：不 prompt 任何人；推進器讀到判定會自動處理並關本 tab。

## Reply（review 判定寫在此行之後）
**Head：** a2ca935bfb8512fd5da31100b8fb8faf204e534d
**Review：** PASS

SA-347（PR #1054）：批次 5a（REQ-310 FR-310-18～20），摘要成功寫入會話紀錄後，以獨立的 `HistoryEntry::Injected` 附回壓縮前正在使用的狀態，不併入摘要；沒有任何狀態時不附。

對應驗收條件：
- AC-310-18 檔案：`compact/carry.rs::file_entries` 僅取 read/edit/write 且 ToolResult 非錯誤的呼叫；相對路徑補絕對、同一路徑留最近一次、最多 5 個、最近的在前，只列路徑不附內容（carry.rs:169-201；carry/tests.rs:287-300）。
- AC-310-19 技能：`skill_entries` 從會話紀錄的 Injected/User 內文取技能，每個上限 5,000 token（超過時僅保留開頭並加 `[skill content truncated]`），合計上限為 25,000 與視窗五分之一的較小值，最近用過的優先、同一目錄留最近一次、放不下的略過；不重新載入，內嵌命令不再執行（carry.rs:213-241；carry/tests.rs:303-328）。
- AC-310-20 待辦與背景工作：`loop_/compact_carry.rs::collect_live` 讀取 todowrite 項目、最新計畫檔、`tasks::list()` 中同啟動者且狀態為 Running 的背景命令，以及 `list_subagents` 的 Running 子代理；壓縮本身不停止任何背景工作（compact_carry.rs:497-550；compact_carry/tests.rs:562-571）。
- `-c` 恢復只有一份附回內容：`commit_summary` 在摘要寫入成功後才 `record(Injected)`（commit.rs:408-410）；auto 路徑重組 `messages` 時 `carried` 僅出現一次（auto_compact.rs:153-155）。CI 於此 head 的 sa347_compact_carry 情境 3 已驗「搭附內容應恰好一次」。

文件：`docs/usage.md` 與 `docs/notes/swe/SA-347.md` 已依批次 5a 更新（保留的狀態、技能上限與截斷、未完成待辦、背景命令與子代理提醒）；「尚未包含：PreCompact／SessionStart hook」仍保留，與本 PR 範圍一致。

檢查項目皆無異常：無 crates/ 外的 .rs、無巢狀重複目錄、無備份／暫存檔、無衝突標記、無 scripts／hooks／.claude／.github／AGENTS.md 異動、無資源類／策略類路徑、無可疑憑證；PR 內全部 15 個檔案的改動皆與 SA-347 相關。

CI：本 head 相關 commit 已綠燈（fe78a1ddd oh-my-moda-agent --lib 1458 項通過，其中附回內容 8 項；4ecd5e617 cli sa347_ 71 項，連續兩次 run 52829348119／52829829269 PASS；之後 17c6f4090、21d7c9d52 僅為文件更正）。故不以「測試會失敗」作 FAIL 理由。

備註：
- 待辦清單：只要還有一項未完成，`text()` 會把全部待辦（含 completed）一併列出；此為 carry/tests.rs 已定義的行為，非缺陷。
- REQ-310 批次 5 其餘項目（5b 子代理自動壓縮 FR-310-30、5c 摘要備援模型 FR-310-14、PreCompact／SessionStart 鉤 FR-310-21／22）已由 PR 說明與 docs 明確標註「不在這個 PR／還沒做」，不列為本 PR 缺陷。
