**Task ID:** PR-839-review
**From:** 推進器（review-start.sh，自動）
**To:** review（非常駐 tab）
**Background:** 任務 SA-355 的 PR #839（swe 分支 `SA-355-swe-20262389`）等 review（作者、審查者、合併者分開：你只審，合併由 platform 經腳本或使用者執行）。CI 的 build／test／lint 與 merge-guard 由腳本另外判定。你的判定決定是否合入 main：PASS → platform 以腳本用 merge commit 合併（碰資源類／策略面則改由使用者在 GitHub 合併）；FAIL → 退回該任務在原分支修正後重推。
**PR head：** a1cf0e05f8c6debb3d430ebe4a88ad4a0ba81835
**Scope:** 只審查、只讀。你只有 Read／Grep／Glob 與 Edit（權限只允許 Edit 本單；其他工具與寫入一律被拒、不會詢問）；唯一可寫的是本單最後的 Reply 區。審查資料都在 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-839/。review tab 不需回報 AGENTS.md hash（非常駐工具角色）。

## 本批任務
| Task ID | 合併單（含驗收條件） | 任務完整 diff（依序讀完） | 新增／刪除行 |
|---|---|---|---|
| SA-355 | /home/ubuntu/Workspace/oh-my-moda/handoff/SA-355-merge-platform.md | /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-839/PR.part-00.diff /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-839/PR.part-01.diff | 1329／230 |

**Steps:**（每步用真的 tool 呼叫；不載入其他 skill）
1. Read /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-839/checks.md 與 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-839/files.txt：記下自動檢查列出的項目與改了哪些檔。
2. Read 上表的 PR 紀錄（swe 寫的說明與驗收條件、REQ 編號）；有 REQ 編號就用 Grep（pattern `REQ-<編號>`，path /home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/requirements/sa，files_with_matches）找到檔案後 Read 其功能描述與驗收條件。
3. Read 上表列出的 diff 檔，全部讀完（檔案長就用 offset 分段讀到結尾）。
4. 核對：改動是否符合驗收條件與 REQ；有無明顯正確性 bug（邏輯錯、panic／unwrap 於使用者輸入、錯誤被吞掉）、刪掉既有行為、與任務無關的改動、改 scripts／hooks、備份暫存檔、巢狀重複目錄、crates/ 外不會編譯的 .rs、憑證。不確定是否為缺陷 → 寫進 Reply 的「**備註：**」區並判 PASS，不列 FAIL。
5. 用 Edit 在本單最後一行（Reply 標題行，括號註明判定寫在此行之後）之後寫判定（old_string＝Read 本單取得的最後一行，逐字複製；全檔只有它是完整的標題行）。格式：「**Head：** <PR head 40 位>」下一行「**Review：** PASS」或「**Review：** FAIL」（全單各一行、不放在 ``` 區塊或 > 引用內）；FAIL 時每個有問題的任務一行「- <TaskID>｜實作缺陷｜<理由>」或「- <TaskID>｜需求待釐清｜<理由>」（沒問題的任務不列，摘要寫成一般段落、不用清單符號）；判定標準：只有可重現的缺陷（寫出輸入／狀態→錯誤結果與 file:line）、未達成的驗收條件（引用條文）、安全或資料遺失問題、違反產品原則或 CI 必要規範、會讓流程腳本讀錯的文件內容（例：合併衝突標記）才 FAIL；其餘（文件小錯、設計取捨、既存問題、推測性風險）寫在 Reply 最後的「**備註：**」區（每條一行「- …」，不用 ｜ 格式）並判 PASS。宣稱「缺少／未列」前須 Grep 查證（含交接單與同號的多個 REQ 檔）。。Head 照抄 `a1cf0e05f8c6debb3d430ebe4a88ad4a0ba81835`（40 位，不可縮短）。要改判定就 Edit 原有的兩行，不要再加一組。
6. Read /home/ubuntu/Workspace/oh-my-moda/handoff/PR-839-review.md（offset 用最後 20 行）確認判定格式正確。完成後本輪結束：不 prompt 任何人；推進器讀到判定會自動處理並關本 tab。

## Reply（review 判定寫在此行之後）

**Head：** a1cf0e05f8c6debb3d430ebe4a88ad4a0ba81835
**Review：** PASS

已讀完兩份 diff 與 REQ-316，另讀 worktree 內的 `stdin_gate.rs`、`prompt.rs`、`input_queue.rs`。範圍為 B1（選單、草稿、`Yes`／`No`），未發現可重現的缺陷或未達成的 B1 驗收條件。部署前置的判讀腳本（`scripts/py/ommd_screen.py`、`ommd_screen_menu.py`）已能辨識新選單與草稿提示。本次為靜態審查，沒有執行測試。

**備註：**
- `ui/stdin_gate/menu.rs:157`：輸入列為空時，單獨送達的一般字元（不只 `y`、`n`、空白、`9`）會丟棄，不進草稿。使用者在選單出現後才開始打含 `1`／`2` 的訊息，打到數字時會直接作答。REQ 的 K3 只列出 `9`、`y`、`n`、空白，建議 SA 明定其他字元的行為。
- `ui/stdin_gate/menu.rs:102`：500 ms 冷卻只記錄選單期間清空的草稿；選單出現前一刻清空的草稿不受冷卻保護（FR-316-19）。
- `cli/bottom_bar.rs` 的 `on_prompt`：`Menu` 階段不自行關閉 ICANON／ECHO，依賴監看器的 `sync_echo`。同一批工具中，整行詢問後立刻接選單時可能仍是整行模式，按鍵會進草稿（不會誤核准）。此為推測，未實測；可在 `Menu` 階段明確呼叫 `set_echo(false)`。
- `cli/input_queue.rs:130`：讀碼推得，空輸入列在選單前按過 Ctrl+D 時，pending 留下 `0x04`，選單會顯示草稿提示但輸入列看似空白；按 Enter 可解除。
- `tests/d149_prompt_typeahead.rs`：`double_yes`、`extra_line` 兩項移除 `Bar` 視圖，註解稱由 `sa355_approval_menu` 涵蓋，但該檔沒有「連按兩次不回答第二個詢問」的 PTY 測試，建議補上。
- `agent/loop_/tool_permission.rs`：ask 規則的來源附在 reason 上，非互動路徑的訊息也會多出「（來源：…）」（FR-316-28 要求行為不變；僅文字差異）。
- OQ-1 要求 `n`／`No` 中斷回合寫進 changelog，本 PR 只更新 `docs/usage.md`，發版時須補上。`tests/acceptance/` 比對舊文字的腳本待 qa 更新。
