**Task ID:** PR-498-review
**From:** 推進器（review-start.sh，自動）
**To:** review（非常駐 tab）
**Background:** 任務 SA-039 的 PR #498（swe 分支 `SA-039-swe-20261978`）等 review（作者、審查者、合併者分開：你只審，合併由 platform 經腳本或使用者執行）。CI 的 build／test／lint 與 merge-guard 由腳本另外判定。你的判定決定是否合入 main：PASS → platform 以腳本用 merge commit 合併（碰資源類／策略面則改由使用者在 GitHub 合併）；FAIL → 退回該任務在原分支修正後重推。
**PR head：** a52e72b6210e9df455988f5890f6872dacd4e9a4
**Scope:** 只審查、只讀。你只有 Read／Grep／Glob 與 Edit（權限只允許 Edit 本單；其他工具與寫入一律被拒、不會詢問）；唯一可寫的是本單最後的 Reply 區。審查資料都在 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-498/。review tab 不需回報 AGENTS.md hash（非常駐工具角色）。

## 本批任務
| Task ID | 合併單（含驗收條件） | 任務完整 diff（依序讀完） | 新增／刪除行 |
|---|---|---|---|
| SA-039 | /home/ubuntu/Workspace/oh-my-moda/handoff/SA-039-merge-platform.md | /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-498/PR.diff | 351／16 |

**Steps:**（每步用真的 tool 呼叫；不載入其他 skill）
1. Read /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-498/checks.md 與 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-498/files.txt：記下自動檢查列出的項目與改了哪些檔。
2. Read 上表的 PR 紀錄（swe 寫的說明與驗收條件、REQ 編號）；有 REQ 編號就用 Grep（pattern `REQ-<編號>`，path /home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/requirements/sa，files_with_matches）找到檔案後 Read 其功能描述與驗收條件。
3. Read 上表列出的 diff 檔，全部讀完（檔案長就用 offset 分段讀到結尾）。
4. 核對：改動是否符合驗收條件與 REQ；有無明顯正確性 bug（邏輯錯、panic／unwrap 於使用者輸入、錯誤被吞掉）、刪掉既有行為、與任務無關的改動、改 scripts／hooks、備份暫存檔、巢狀重複目錄、crates/ 外不會編譯的 .rs、憑證。有疑義但不確定是缺陷 → 分類寫「需求待釐清」。
5. 用 Edit 在本單最後一行（Reply 標題行，括號註明判定寫在此行之後）之後寫判定（old_string＝Read 本單取得的最後一行，逐字複製；全檔只有它是完整的標題行）。格式：「**Head：** <PR head 40 位>」下一行「**Review：** PASS」或「**Review：** FAIL」（全單各一行、不放在 ``` 區塊或 > 引用內）；FAIL 時每個有問題的任務一行「- <TaskID>｜實作缺陷｜<理由>」或「- <TaskID>｜需求待釐清｜<理由>」（沒問題的任務不列，摘要寫成一般段落、不用清單符號）。Head 照抄 `a52e72b6210e9df455988f5890f6872dacd4e9a4`（40 位，不可縮短）。要改判定就 Edit 原有的兩行，不要再加一組。
6. Read /home/ubuntu/Workspace/oh-my-moda/handoff/PR-498-review.md（offset 用最後 20 行）確認判定格式正確。完成後本輪結束：不 prompt 任何人；推進器讀到判定會自動處理並關本 tab。

## Reply（review 判定寫在此行之後）
**Head：** a52e72b6210e9df455988f5890f6872dacd4e9a4
**Review：** PASS

SA-039 的改動符合 REQ-039（README 第 53 列：只有 `--print` 加 `--output-format=stream-json` 時，才把副代理的文字轉發出去，並帶 parent_tool_use_id）。四個改動逐一核對如下。(1) `set_forward_subagent_text` 從 inherent impl 移到 `impl Tool for AgentTool`。改之前，CLI 經 `&mut dyn Tool` 呼叫只會走到 trait 預設的 no-op；移過去後轉發才真的生效，根因修正正確。(2) `tool/agent.rs` 與 `agent.rs` 的轉發事件都在頂層加上 `parent_tool_use_id`，`message` 內原有的欄位保留，屬於只增不刪。(3) `forward_subagent.rs` 改走 `build_model(&settings, args.model.as_deref())`，與 `-p` 主路徑一致。`args` 前面只取了 Copy／clone 欄位，沒有被 move，所以 `args.model` 可以合法存取；D-064 的模型解析語意經 `build_model` 保留。(4) 刪掉兩行除錯用的 `eprintln!`。這兩行原本會把使用者的 prompt 印到 stderr，刪掉是改善，不算刪掉既有行為。新增的端到端測試 `sa039_forward_subagent_text.rs` 跑 CLI 二進位並用 127.0.0.1 mock 端點，涵蓋 AC-039-01／02／03 與 forward_to=file／stdout，沒有連到真實端點，也沒有憑證（`test-fake-token` 是假值）。crates/ 以外只改了 `docs/notes/swe/SA-039.md`（swe 筆記，與任務相關）。沒有改到 scripts／hooks，沒有備份檔、巢狀目錄或衝突標記。另有兩點不阻擋合入：一是測試的 `base_command` 在函式內建立 TempDir，函式返回就被 drop 刪除，執行時 HOME 指向已刪除的路徑，隔離效果較弱，建議改成回傳 TempDir 讓它跟 Command 同生命週期；二是 `forward_subagent.rs` 原本就有 metadata 解析失敗時吞掉錯誤、Err 只印不設非零 exit 的情形，不在本 diff 範圍。
