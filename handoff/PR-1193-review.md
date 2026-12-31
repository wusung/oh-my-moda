**Task ID:** PR-1193-review
**From:** 推進器（review-start.sh，自動）
**To:** review（非常駐 tab）
**Background:** 任務 D-384 的 PR #1193（swe 分支 `D-384-swe-20262796`）等 review（作者、審查者、合併者分開：你只審，合併由 platform 經腳本或使用者執行）。CI 的 build／test／lint 與 merge-guard 由腳本另外判定。你的判定決定是否合入 main：PASS → platform 以腳本用 merge commit 合併（碰資源類／策略面則改由使用者在 GitHub 合併）；FAIL → 退回該任務在原分支修正後重推。
**PR head：** 2ff5d69563e1ae69db7bf297f3f4194133fe6ef5
**Scope:** 只審查、只讀。你只有 Read／Grep／Glob 與 Edit（權限只允許 Edit 本單；其他工具與寫入一律被拒、不會詢問）；唯一可寫的是本單最後的 Reply 區。審查資料都在 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-1193/。review tab 不需回報 AGENTS.md hash（非常駐工具角色）。

## 本批任務
| Task ID | 合併單（含驗收條件） | 任務完整 diff（依序讀完） | 新增／刪除行 |
|---|---|---|---|
| D-384 | /home/ubuntu/Workspace/oh-my-moda/handoff/D-384-merge-platform.md | /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-1193/PR.diff | 374／20 |

**Steps:**（每步用真的 tool 呼叫；不載入其他 skill）
1. Read /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-1193/checks.md 與 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-1193/files.txt：記下自動檢查列出的項目與改了哪些檔。
2. Read 上表的 PR 紀錄（swe 寫的說明與驗收條件、REQ 編號）；有 REQ 編號就用 Grep（pattern `REQ-<編號>`，path /home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/requirements/sa，files_with_matches）找到檔案後 Read 其功能描述與驗收條件。
3. Read 上表列出的 diff 檔，全部讀完（檔案長就用 offset 分段讀到結尾）。
4. 核對：改動是否符合驗收條件與 REQ；有無明顯正確性 bug（邏輯錯、panic／unwrap 於使用者輸入、錯誤被吞掉）、刪掉既有行為、與任務無關的改動、改 scripts／hooks、備份暫存檔、巢狀重複目錄、crates/ 外不會編譯的 .rs、憑證。不確定是否為缺陷 → 寫進 Reply 的「**備註：**」區並判 PASS，不列 FAIL。以「測試會失敗」作為 FAIL 理由前，先查同一 head 的 CI 結果；CI 已顯示該測試 PASS，則不得以此為 FAIL 理由；CI 尚未跑完則等 CI 結果。
5. 用 Edit 在本單最後一行（Reply 標題行，括號註明判定寫在此行之後）之後寫判定（old_string＝Read 本單取得的最後一行，逐字複製；全檔只有它是完整的標題行）。格式：「**Head：** <PR head 40 位>」下一行「**Review：** PASS」或「**Review：** FAIL」（全單各一行、不放在 ``` 區塊或 > 引用內）；FAIL 時每個有問題的任務一行「- <TaskID>｜實作缺陷｜<理由>」或「- <TaskID>｜需求待釐清｜<理由>」（沒問題的任務不列，摘要寫成一般段落、不用清單符號）；判定標準：只有可重現的缺陷（寫出輸入／狀態→錯誤結果與 file:line）、未達成的驗收條件（引用條文）、安全或資料遺失問題、違反產品原則或 CI 必要規範、會讓流程腳本讀錯的文件內容（例：合併衝突標記）才 FAIL；其餘（文件小錯、設計取捨、既存問題、推測性風險）寫在 Reply 最後的「**備註：**」區（每條一行「- …」，不用 ｜ 格式）並判 PASS。宣稱「缺少／未列」前須 Grep 查證（含交接單與同號的多個 REQ 檔）。。Head 照抄 `2ff5d69563e1ae69db7bf297f3f4194133fe6ef5`（40 位，不可縮短）。要改判定就 Edit 原有的兩行，不要再加一組。
6. Read /home/ubuntu/Workspace/oh-my-moda/handoff/PR-1193-review.md（offset 用最後 20 行）確認判定格式正確。完成後本輪結束：不 prompt 任何人；推進器讀到判定會自動處理並關本 tab。

## Reply（review 判定寫在此行之後）

**Head：** 2ff5d69563e1ae69db7bf297f3f4194133fe6ef5
**Review：** PASS

判定摘要：PR #1193（head 2ff5d69563e1ae69db7bf297f3f4194133fe6ef5，13 檔 +374/-20，3 commit）依 REQ-203 FR-203-01／AC-203-01-c、e（PM 2027-01-01 裁決：互動 plan 模式下 Write/Edit 一律詢問使用者，`-p` 與遠端控制一律拒絕，`allow` 規則與 PreToolUse `allow` 不能略過，`deny` 規則優先；子代理寫主會話計畫檔要詢問；受保護路徑互動詢問、`-p` 拒絕）逐項符合。

程式碼審查：
- `loop_/plan_gate.rs` 新增 `plan_write()`／`can_ask()`：`-p`（headless）或 `local_approver`（遠端）→ `Refuse`；可詢問（非 headless、stdin TTY、非遠端、prompts ≠ Deny）→ `Ask`；其餘→`Other`。
- `loop_/tool_permission.rs`：`Ask` 不進入 plan 拒絕分支，落入 `decide_with_hook` 的 `HookAllow\|Allow if plan_write == Ask` 分支，經 `d009_manual_reason::on_prompt_permission` 轉為 `NeedsPrompt` 供 TUI 詢問；`Refuse` 直接 `Deny("Cannot write to <路徑> while in plan mode.")`；`Other` 維既有 `plan_guarded` 守則；主會話自有計畫檔豁免，並新增 `!self.is_subagent` 使子代理計畫檔寫入改為詢問。
- `plan_denial()` 訊息格式保留 `Cannot write to … while in plan mode.` / `Cannot call … while in plan mode.`。

測試與文件：
- 新增 `tests/it/d384_plan_write_asks.rs` 12 項（詢問／允許／拒絕、二次寫入、deny 規則不詢問、子代理詢問、主會話計畫檔免詢問、受保護路徑互動詢問、permission-prompts none/auto、遠端不詢問不寫入、-p 帶核准工具仍拒絕、-p 允許規則與 hook allow 不寫入、互動 hook allow 仍詢問）。
- `d313_`、`d314_`、`sa203_` 已依新語意調整（拒絕鍵參照 d314 的 Ctrl+D；`-p` 固定 headless 保持既往 sa203 退回行為）；`tests/it/main.rs` 字母序註冊 `d384_plan_write_asks`。
- `docs/usage.md`、`args/help.rs` 說明已同步更新；`tests/fixtures/sa305_mcp_server.py` 僅增選擇性 `STUB_REPLY`，預設行為不變，與 D-384 無直接關係。

自動檢查：無巢狀重複目錄、無備份／暫存檔、無衝突標記、無 scripts／hooks／.claude／.github／AGENTS.md 變更、無資源類／策略面路徑、無 crates/ 外的 .rs、無新增憑證（docs/usage.md:4845 旗標非本 diff 變更範圍，現檔亦無此字串）。併單所載 CI 記錄：d384_ 12 項、d313_ 7 項、d314_ 18 項、sa203_ 4 項、oh-my-moda-agent --lib 1736 項皆 PASS（build／test／lint 由腳本另判，不在此單裁決）。

無列入 FAIL 的缺陷：無可重現的正確性 bug（未找到輸入／狀態→錯誤結果的 file:line）、無未達成驗收條件、無安全或資料遺失問題、無產品原則違反、無會讓流程腳本讀錯的文件內容。

**備註：**
- docs/notes/swe/D-384.md 所言三項（互動核准、子代理寫主會話計畫檔、遠端 plan 寫受保護路徑）未在本機終端機實測，CI 僅以 `quick_test.py` stub 驗證，本單文件與測試未標「已實測」；如需補驗，另立實測任務。
- `-p` 一般檔案交核准工具（allow 則寫入）由 D-444 另立，不在本單；本單維持 `-p` 下 write/edit 全面拒絕，含 `--permission-prompt-tool` 回 allow。
- `sa305_mcp_server.py` 的 `STUB_REPLY` 改動與 D-384 無直接關係，屬測試夾帶的小改動，預設行為不變，不阻礙合入。
