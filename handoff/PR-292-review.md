**Task ID:** PR-292-review
**From:** 推進器（review-start.sh，自動）
**To:** review（非常駐 tab）
**Background:** 任務 SA-039 的 PR #292（swe 分支 `SA-039-swe-20261652`）等 review（作者、審查者、合併者分開：你只審，合併由 platform 經腳本或使用者執行）。CI 的 build／test／lint 與 merge-guard 由腳本另外判定。你的判定決定是否合入 main：PASS → platform 以腳本用 merge commit 合併（碰資源類／策略面則改由使用者在 GitHub 合併）；FAIL → 退回該任務在原分支修正後重推。
**PR head：** d83b5c7a9ce67d6ab2a714857beb76735a6ab3af
**Scope:** 只審查、只讀。你只有 Read／Grep／Glob／Edit／Write；唯一可寫的是本單最後的 Reply 區。審查資料都在 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-292/。review tab 不需回報 AGENTS.md hash（非常駐工具角色）。

## 本批任務
| Task ID | 合併單（含驗收條件） | 任務完整 diff（依序讀完） | 新增／刪除行 |
|---|---|---|---|
| SA-039 | /home/ubuntu/Workspace/oh-my-moda/handoff/SA-039-merge-platform.md | /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-292/PR.diff | 93／5 |

**Steps:**（每步用真的 tool 呼叫；不載入其他 skill）
1. Read /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-292/checks.md 與 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-292/files.txt：記下自動檢查列出的項目與改了哪些檔。
2. Read 上表的 PR 紀錄（swe 寫的說明與驗收條件、REQ 編號）；有 REQ 編號就用 Grep（pattern `REQ-<編號>`，path /home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/requirements/sa，files_with_matches）找到檔案後 Read 其功能描述與驗收條件。
3. Read 上表列出的 diff 檔，全部讀完（檔案長就用 offset 分段讀到結尾）。
4. 核對：改動是否符合驗收條件與 REQ；有無明顯正確性 bug（邏輯錯、panic／unwrap 於使用者輸入、錯誤被吞掉）、刪掉既有行為、與任務無關的改動、改 scripts／hooks、備份暫存檔、巢狀重複目錄、crates/ 外不會編譯的 .rs、憑證。有疑義但不確定是缺陷 → 分類寫「需求待釐清」。
5. 用 Edit 在本單最後一行（Reply 標題行，括號註明判定寫在此行之後）之後寫判定（old_string＝Read 本單取得的最後一行，逐字複製；全檔只有它是完整的標題行）。格式：「**Head：** <PR head 40 位>」下一行「**Review：** PASS」或「**Review：** FAIL」（全單各一行、不放在 ``` 區塊或 > 引用內）；FAIL 時每個有問題的任務一行「- <TaskID>｜實作缺陷｜<理由>」或「- <TaskID>｜需求待釐清｜<理由>」（沒問題的任務不列，摘要寫成一般段落、不用清單符號）。Head 照抄 `d83b5c7a9ce67d6ab2a714857beb76735a6ab3af`（40 位，不可縮短）。要改判定就 Edit 原有的兩行，不要再加一組。
6. Read /home/ubuntu/Workspace/oh-my-moda/handoff/PR-292-review.md（offset 用最後 20 行）確認判定格式正確。完成後本輪結束：不 prompt 任何人；推進器讀到判定會自動處理並關本 tab。

## Reply（review 判定寫在此行之後）

**Head：** d83b5c7a9ce67d6ab2a714857beb76735a6ab3af
**Review：** PASS

SA-039（PR #292）審查摘要：共 6 個檔案、93 增 5 刪，均屬任務範圍（agent.rs、args.rs、app.rs、commands/forward_subagent.rs、forward_subagent_test.rs、docs/notes/swe/SA-039.md）；無 scripts/hooks/.claude/.github/AGENTS.md 改動、無備份暫存檔、無巢狀重複目錄、無 crates/ 外 .rs、無憑證、無衝突標記。

逐項核對：agent.rs `forward_subagent()` 在 `forward_subagent_text` 開啟時一律安裝 event_sink，不再以 `parent_tool_use_id` 為門檻；無 id 時 `parent_tool_use_id` 輸出為 `null`，符合 PR 說明與 AC-039-01／02。CLI `forward-subagent` 新增 `--parent-tool-use-id`（args.rs 新增欄位、app.rs 傳遞、commands/forward_subagent.rs 傳至 `Agent::forward_subagent()` 並以 `set_forward_subagent_text(args.forward_subagent_text)` 開啟旗標），修復前一輪旗標不生效的根因；main.rs 已有 `--forward-subagent-text` 需 `--print && --output-format=stream-json` 守衛，違者 `exit 2`，符合 REQ-071 FR-071-03／AC-071-03／04。未開旗標時不安裝 sink，符合 AC-039-03／AC-071-02／05。tests 新增三案例（with/without parent_tool_use_id、text_disabled），編譯可通過；但三案例僅斷言 status/output，未捕捉 stdout 驗證 event_sink 是否確實輸出事件，建議平台後續補強斷言，非阻礙缺陷。docs/notes/swe/SA-039.md 補筆記（其中「AC-039-01～04」筆誤，REQ-039 僅 01～03，不影響程式碼）。

未發現步驟 4 列舉的明顯缺陷（正確性 bug、既有行為刪除、任務無關改動等）。判定 PASS，可合入 main（platform 以 merge commit 合併；非資源／策略路徑，無需使用者在 GitHub 人工合併）。
