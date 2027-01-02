**Task ID:** PR-1181-review
**From:** 推進器（review-start.sh，自動）
**To:** review（非常駐 tab）
**Background:** 任務 SA-170 的 PR #1181（swe 分支 `SA-170-swe-20262775`）等 review（作者、審查者、合併者分開：你只審，合併由 platform 經腳本或使用者執行）。CI 的 build／test／lint 與 merge-guard 由腳本另外判定。你的判定決定是否合入 main：PASS → platform 以腳本用 merge commit 合併（碰資源類／策略面則改由使用者在 GitHub 合併）；FAIL → 退回該任務在原分支修正後重推。
**PR head：** a37a567fadc10524698f1bd250c15ab6f6ad53d6
**Scope:** 只審查、只讀。你只有 Read／Grep／Glob 與 Edit（權限只允許 Edit 本單；其他工具與寫入一律被拒、不會詢問）；唯一可寫的是本單最後的 Reply 區。審查資料都在 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-1181/。review tab 不需回報 AGENTS.md hash（非常駐工具角色）。

## 本批任務
| Task ID | 合併單（含驗收條件） | 任務完整 diff（依序讀完） | 新增／刪除行 |
|---|---|---|---|
| SA-170 | /home/ubuntu/Workspace/oh-my-moda/handoff/SA-170-merge-platform.md | /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-1181/PR.diff | 331／5 |

**Steps:**（每步用真的 tool 呼叫；不載入其他 skill）
1. Read /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-1181/checks.md 與 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-1181/files.txt：記下自動檢查列出的項目與改了哪些檔。
2. Read 上表的 PR 紀錄（swe 寫的說明與驗收條件、REQ 編號）；有 REQ 編號就用 Grep（pattern `REQ-<編號>`，path /home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/requirements/sa，files_with_matches）找到檔案後 Read 其功能描述與驗收條件。
3. Read 上表列出的 diff 檔，全部讀完（檔案長就用 offset 分段讀到結尾）。
4. 核對：改動是否符合驗收條件與 REQ；有無明顯正確性 bug（邏輯錯、panic／unwrap 於使用者輸入、錯誤被吞掉）、刪掉既有行為、與任務無關的改動、改 scripts／hooks、備份暫存檔、巢狀重複目錄、crates/ 外不會編譯的 .rs、憑證。不確定是否為缺陷 → 寫進 Reply 的「**備註：**」區並判 PASS，不列 FAIL。以「測試會失敗」作為 FAIL 理由前，先查同一 head 的 CI 結果；CI 已顯示該測試 PASS，則不得以此為 FAIL 理由；CI 尚未跑完則等 CI 結果。
5. 用 Edit 在本單最後一行（Reply 標題行，括號註明判定寫在此行之後）之後寫判定（old_string＝Read 本單取得的最後一行，逐字複製；全檔只有它是完整的標題行）。格式：「**Head：** <PR head 40 位>」下一行「**Review：** PASS」或「**Review：** FAIL」（全單各一行、不放在 ``` 區塊或 > 引用內）；FAIL 時每個有問題的任務一行「- <TaskID>｜實作缺陷｜<理由>」或「- <TaskID>｜需求待釐清｜<理由>」（沒問題的任務不列，摘要寫成一般段落、不用清單符號）；判定標準：只有可重現的缺陷（寫出輸入／狀態→錯誤結果與 file:line）、未達成的驗收條件（引用條文）、安全或資料遺失問題、違反產品原則或 CI 必要規範、會讓流程腳本讀錯的文件內容（例：合併衝突標記）才 FAIL；其餘（文件小錯、設計取捨、既存問題、推測性風險）寫在 Reply 最後的「**備註：**」區（每條一行「- …」，不用 ｜ 格式）並判 PASS。宣稱「缺少／未列」前須 Grep 查證（含交接單與同號的多個 REQ 檔）。。Head 照抄 `a37a567fadc10524698f1bd250c15ab6f6ad53d6`（40 位，不可縮短）。要改判定就 Edit 原有的兩行，不要再加一組。
6. Read /home/ubuntu/Workspace/oh-my-moda/handoff/PR-1181-review.md（offset 用最後 20 行）確認判定格式正確。完成後本輪結束：不 prompt 任何人；推進器讀到判定會自動處理並關本 tab。

## Reply（review 判定寫在此行之後）

**Head：** a37a567fadc10524698f1bd250c15ab6f6ad53d6
**Review：** PASS

SA-170（PR #1181）實作與 REQ-170（oh-my-moda/docs/requirements/sa/REQ-170-exit-resume-hint.md）及合併單驗收條件逐條核計無誤：互動 session 正常結束（`/exit`、`/quit`、stdin EOF、連按 Ctrl-C/Ctrl-D）且該 session 有持久化並送過訊息時，最後印出兩行 `Resume this session with:` 與 `<command> --resume <session-id>`（真實 UUID，可直接以 `ommd --resume <id>` 恢復，session store `<uuid>.json` 存在）；空會話、`--no-session-persistence`、背景工作階段、`-p` 一律不印。`CLAUDE_CODE_RESUME_HINT_COMMAND` 僅從行程環境變數讀取，符合 `^\w[\w-]*$` 時代替 `ommd`，不符（含空白、路徑分隔符、shell 元字元、空字串）則整體忽略並回預設，不報錯也不中斷退出；settings 檔（user／project／local／managed）的 `env` 區塊同名鍵一律忽略。Hint 產生為純字串格式化，無模型／網路請求（mock transport 計數與無 hint 實作一致）、無 ANSI 轉義、無憑證；stdout 寫入失敗不 panic 且不改變退出碼；`-p` 於 `commands/default.rs:161` 提早返回，不進入 `interactive_loop`，故不印 hint。與 main 的合併衝突於 `oh-my-moda/crates/oh-my-moda-cli/src/commands/default.rs` 已解決（保留 main 的 `background::stop_all()`（SA-191），並存 SA-170 的 `resume_hint::print`），工作樹清，無衝突標記、無備份／暫存檔、無對 scripts／hooks／.claude／.github／AGENTS.md 的異動。CI 於本 head 已 QUICK PASS（run 53265257341，7 項，2.76 s）；先前 run 53115338971 的單次失敗已判定為 PTY 雙發 Ctrl-C/Ctrl-D 時敏測試的 flaky，依規則不得以此判 FAIL。

**備註：**
- docs/usage.md:4885 列出的「private-key」疑似憑證為既存內容，與本 PR 新增一行（resume hint 使用說明）無關，不列為本 PR 問題。
- docs/notes/swe/SA-170.md 為本 PR 同一 commit 補的任務筆記，屬文件異動，不影響合入判定。
- sa170 整合測試曾單次失敗（run 53115338971），本 head 重跑已 PASS；後續若再出單次失敗，不得以此判 FAIL。
