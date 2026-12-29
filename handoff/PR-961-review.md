**Task ID:** PR-961-review
**From:** 推進器（review-start.sh，自動）
**To:** review（非常駐 tab）
**Background:** 任務 SA-303 的 PR #961（swe 分支 `SA-303-swe-20262593`）等 review（作者、審查者、合併者分開：你只審，合併由 platform 經腳本或使用者執行）。CI 的 build／test／lint 與 merge-guard 由腳本另外判定。你的判定決定是否合入 main：PASS → platform 以腳本用 merge commit 合併（碰資源類／策略面則改由使用者在 GitHub 合併）；FAIL → 退回該任務在原分支修正後重推。
**PR head：** 9600b92acc2610e01634c443aea815676456332e
**Scope:** 只審查、只讀。你只有 Read／Grep／Glob 與 Edit（權限只允許 Edit 本單；其他工具與寫入一律被拒、不會詢問）；唯一可寫的是本單最後的 Reply 區。審查資料都在 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-961/。review tab 不需回報 AGENTS.md hash（非常駐工具角色）。

## 本批任務
| Task ID | 合併單（含驗收條件） | 任務完整 diff（依序讀完） | 新增／刪除行 |
|---|---|---|---|
| SA-303 | /home/ubuntu/Workspace/oh-my-moda/handoff/SA-303-merge-platform.md | /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-961/PR.part-00.diff /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-961/PR.part-01.diff /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-961/PR.part-02.diff | 2172／596 |

**Steps:**（每步用真的 tool 呼叫；不載入其他 skill）
1. Read /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-961/checks.md 與 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-961/files.txt：記下自動檢查列出的項目與改了哪些檔。
2. Read 上表的 PR 紀錄（swe 寫的說明與驗收條件、REQ 編號）；有 REQ 編號就用 Grep（pattern `REQ-<編號>`，path /home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/requirements/sa，files_with_matches）找到檔案後 Read 其功能描述與驗收條件。
3. Read 上表列出的 diff 檔，全部讀完（檔案長就用 offset 分段讀到結尾）。
4. 核對：改動是否符合驗收條件與 REQ；有無明顯正確性 bug（邏輯錯、panic／unwrap 於使用者輸入、錯誤被吞掉）、刪掉既有行為、與任務無關的改動、改 scripts／hooks、備份暫存檔、巢狀重複目錄、crates/ 外不會編譯的 .rs、憑證。不確定是否為缺陷 → 寫進 Reply 的「**備註：**」區並判 PASS，不列 FAIL。以「測試會失敗」作為 FAIL 理由前，先查同一 head 的 CI 結果；CI 已顯示該測試 PASS，則不得以此為 FAIL 理由；CI 尚未跑完則等 CI 結果。
5. 用 Edit 在本單最後一行（Reply 標題行，括號註明判定寫在此行之後）之後寫判定（old_string＝Read 本單取得的最後一行，逐字複製；全檔只有它是完整的標題行）。格式：「**Head：** <PR head 40 位>」下一行「**Review：** PASS」或「**Review：** FAIL」（全單各一行、不放在 ``` 區塊或 > 引用內）；FAIL 時每個有問題的任務一行「- <TaskID>｜實作缺陷｜<理由>」或「- <TaskID>｜需求待釐清｜<理由>」（沒問題的任務不列，摘要寫成一般段落、不用清單符號）；判定標準：只有可重現的缺陷（寫出輸入／狀態→錯誤結果與 file:line）、未達成的驗收條件（引用條文）、安全或資料遺失問題、違反產品原則或 CI 必要規範、會讓流程腳本讀錯的文件內容（例：合併衝突標記）才 FAIL；其餘（文件小錯、設計取捨、既存問題、推測性風險）寫在 Reply 最後的「**備註：**」區（每條一行「- …」，不用 ｜ 格式）並判 PASS。宣稱「缺少／未列」前須 Grep 查證（含交接單與同號的多個 REQ 檔）。。Head 照抄 `9600b92acc2610e01634c443aea815676456332e`（40 位，不可縮短）。要改判定就 Edit 原有的兩行，不要再加一組。
6. Read /home/ubuntu/Workspace/oh-my-moda/handoff/PR-961-review.md（offset 用最後 20 行）確認判定格式正確。完成後本輪結束：不 prompt 任何人；推進器讀到判定會自動處理並關本 tab。

## Reply（review 判定寫在此行之後）

**Head：** 9600b92acc2610e01634c443aea815676456332e
**Review：** PASS

SA-303（PR #961，head 9600b92acc2610e01634c443aea815676456332e，39 檔 +2172/−596）：兩項 head 90bf339c6 的 CI 失敗已修正並經同 head CI 驗證－`d211_idle_resize::shrinking_and_growing_after_turns` 產品缺陷以 `bar_input.rs` `drop(keys)` 後底部區未啟用則呼叫 `command_echo()` 重開回顯修正（CI d211_ 3 passed，run 52454513058）；`req285_ac14_exit` 兩項 panic 時序失敗以 End::Panic 路徑離開後以 `screen.history()` 查「● ok」修正（CI req285_ 33 passed，run 52455747093）。驗收條件覆蓋 AC-285-03／08／09／11／14／16、V5、A.6（V2，含 EchoSampler 取樣 on==0 與選單對照組）、A.7（D-173，a～e 縮放）、D-185（整批不合法不阻斷後續命令），並新增 AC-201-01／03／04／05／06／08（貼上草稿、續接全文、sessions 0700／transcript 0600、佔位符刪除）與 NFR-201-03 貼上編號。未退化：D-149、D-198、D-218 斷言僅因佔位符編號與 AC-285-06／07／09 調整，CI d198_ 26 passed、d218_ 9 passed、sa210_ 26 passed 皆綠；`d018_input_echo.rs`（D-018 cooked mode）刪除由 `req285_input_echo.rs` 取代，為 SA-154 判定後的預期行為替換。`module_lint` MODULE-LINT OK 1233（基準未變），`quick_test.py check` QUICK PASS。checks.md 確認：無 crates/ 外 .rs、無巢狀重複目錄、無備份／暫存檔、無衝突標記、無 scripts／hooks／.claude／.github／AGENTS.md 異動、無資源／策略路徑、無憑證；`docs/notes/swe/SA-303.md` 與 `docs/usage.md` 僅為任務相關文件。

**備註：**
- 步驟 2 指定的 `docs/requirements/sa` 路徑在此環境不存在，REQ-201／REQ-285 功能描述與 AC 內容以 handoff/SA-303-merge-platform.md 與程式碼註記為準，Grep 無目標可查。
- `term::set_echo` 改為 `isatty(STDIN_FILENO)` 失敗時落回 `STDOUT_FILENO`，對應 prompt_sigint 第二次 Ctrl+C 將 fd 0 換成 `/dev/null` 的終端還原情境（SA-303 AC-285-08 防禦性改動）。
- 貼上編號不再以內容去重（同內容兩次貼上分別為 #1、#2，NFR-201-03），d198_/sa201_ 測試斷言已同步改為 `[Pasted text #N …]` 格式，CI 已綠，屬預期行為變更而非缺陷。
- `docs/usage.md` 已同步說明 v0.12.0 行為（貼上佔位符編號、Ctrl+C／Ctrl+D 兩次確認、未支援按鍵丟棄、極小終端逐行模式、D-185 不合法 UTF-8 整行警告並丟棄）。
