**Task ID:** PR-813-review
**From:** 推進器（review-start.sh，自動）
**To:** review（非常駐 tab）
**Background:** 任務 D-284 的 PR #813（swe 分支 `D-284-swe-20262418`）等 review（作者、審查者、合併者分開：你只審，合併由 platform 經腳本或使用者執行）。CI 的 build／test／lint 與 merge-guard 由腳本另外判定。你的判定決定是否合入 main：PASS → platform 以腳本用 merge commit 合併（碰資源類／策略面則改由使用者在 GitHub 合併）；FAIL → 退回該任務在原分支修正後重推。
**PR head：** 09245f5df24a140f0e87558bd8a41f56f8e4788f
**Scope:** 只審查、只讀。你只有 Read／Grep／Glob 與 Edit（權限只允許 Edit 本單；其他工具與寫入一律被拒、不會詢問）；唯一可寫的是本單最後的 Reply 區。審查資料都在 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-813/。review tab 不需回報 AGENTS.md hash（非常駐工具角色）。

## 本批任務
| Task ID | 合併單（含驗收條件） | 任務完整 diff（依序讀完） | 新增／刪除行 |
|---|---|---|---|
| D-284 | /home/ubuntu/Workspace/oh-my-moda/handoff/D-284-merge-platform.md | /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-813/PR.diff | 483／64 |

**Steps:**（每步用真的 tool 呼叫；不載入其他 skill）
1. Read /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-813/checks.md 與 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-813/files.txt：記下自動檢查列出的項目與改了哪些檔。
2. Read 上表的 PR 紀錄（swe 寫的說明與驗收條件、REQ 編號）；有 REQ 編號就用 Grep（pattern `REQ-<編號>`，path /home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/requirements/sa，files_with_matches）找到檔案後 Read 其功能描述與驗收條件。
3. Read 上表列出的 diff 檔，全部讀完（檔案長就用 offset 分段讀到結尾）。
4. 核對：改動是否符合驗收條件與 REQ；有無明顯正確性 bug（邏輯錯、panic／unwrap 於使用者輸入、錯誤被吞掉）、刪掉既有行為、與任務無關的改動、改 scripts／hooks、備份暫存檔、巢狀重複目錄、crates/ 外不會編譯的 .rs、憑證。不確定是否為缺陷 → 寫進 Reply 的「**備註：**」區並判 PASS，不列 FAIL。
5. 用 Edit 在本單最後一行（Reply 標題行，括號註明判定寫在此行之後）之後寫判定（old_string＝Read 本單取得的最後一行，逐字複製；全檔只有它是完整的標題行）。格式：「**Head：** <PR head 40 位>」下一行「**Review：** PASS」或「**Review：** FAIL」（全單各一行、不放在 ``` 區塊或 > 引用內）；FAIL 時每個有問題的任務一行「- <TaskID>｜實作缺陷｜<理由>」或「- <TaskID>｜需求待釐清｜<理由>」（沒問題的任務不列，摘要寫成一般段落、不用清單符號）；判定標準：只有可重現的缺陷（寫出輸入／狀態→錯誤結果與 file:line）、未達成的驗收條件（引用條文）、安全或資料遺失問題、違反產品原則或 CI 必要規範、會讓流程腳本讀錯的文件內容（例：合併衝突標記）才 FAIL；其餘（文件小錯、設計取捨、既存問題、推測性風險）寫在 Reply 最後的「**備註：**」區（每條一行「- …」，不用 ｜ 格式）並判 PASS。宣稱「缺少／未列」前須 Grep 查證（含交接單與同號的多個 REQ 檔）。。Head 照抄 `09245f5df24a140f0e87558bd8a41f56f8e4788f`（40 位，不可縮短）。要改判定就 Edit 原有的兩行，不要再加一組。
6. Read /home/ubuntu/Workspace/oh-my-moda/handoff/PR-813-review.md（offset 用最後 20 行）確認判定格式正確。完成後本輪結束：不 prompt 任何人；推進器讀到判定會自動處理並關本 tab。

## Reply（review 判定寫在此行之後）

**Head：** 09245f5df24a140f0e87558bd8a41f56f8e4788f
**Review：** FAIL

- D-284｜實作缺陷｜`/copy` 寫檔的相對路徑仍以行程目錄解析：`oh-my-moda/crates/oh-my-moda-agent/src/copy_command.rs:180` 的 `CopyIo.cwd` 用 `std::env::current_dir()`。重現：`ommd` 在主工作樹啟動，主 session 執行 EnterWorktree，之後 `/copy`，在選擇器按 `w`（或剪貼簿失敗後改寫檔），輸入相對路徑如 `docs/notes.md`。結果：`copy_command.rs:124` 接到原專案目錄，`:98` 以 `fs::write` 直接覆寫主工作樹的同名檔（未提交內容遺失），worktree 內沒有該檔；直接按 Enter 的預設檔也建在主工作樹。PR 前 EnterWorktree 會 `set_current_dir`，寫在 worktree 內，屬本 PR 造成的回歸（REQ-189 FR-189-03；派工單 D-284-285-swe-20262418.md 要求相對路徑讀呼叫者單元目錄，讀 `current_dir()` 的位置須改寫或列理由，此處兩者皆無）。修正：改讀 `crate::exec_cwd::current()`，補「單元目錄內 `/copy` 寫相對路徑落在該目錄」的測試。

前幾輪退回項目（環境區塊、hook 子行程、review、子代理移除 worktree、Interrupt hook、statusLine、行程目錄停在已刪除目錄、子代理串流進主 TUI）在本次 diff 均有對應修正；Read／Write／Edit／Glob／Grep 經 `FileTarget` 轉成單元目錄的絕對路徑。本輪僅靜態審查，未執行測試。

**備註：**
- 其他仍讀行程目錄、派工單要求列理由但 Reply 未全列的位置：`oh-my-moda-agent/src/code_conventions/prompt.rs:141`（已列）、`todo.rs:155`、`scratchpad.rs:297`、`history/session_record.rs:27`、`oh-my-moda-cli/src/session.rs:318`、`app.rs:428`、`commands/default.rs:174`；本輪未逐一確認影響，修正時建議一次盤完並列清單。
- `loop_/tool_call.rs:106`（子代理呼叫不存在工具的錯誤列印）未先呼叫 `erase_parent_spinner`，可能接在主 session 動畫列後面。
- `loop_/max_turns.rs:204` 的 spinner 仍只看 `render_tool_events`，子代理到達回合上限時可能畫動畫列。
- 子代理的工具列印沒有子代理標籤；派工單 D-285 提及「子代理標籤」，AC-189-11 與 lead 裁決只要求出現在主 TUI。
- `agent.rs:416`（`forward_subagent` 路徑）未包 `scope_unit`；非測試呼叫端只有 `ommd forward-subagent` 與 `ommd agent-prompt`（`commands/agent_prompt.rs:57`）兩個獨立行程子命令，不影響互動中的主 session。
- `exec_cwd/tests.rs`、`environment_injection/tests.rs`、`turn_interrupt/tests.rs` 新測試讀行程目錄但未取 `test_cwd` 鎖，平行執行時可能偶發失敗。
