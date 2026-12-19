**Task ID:** PR-376-review
**From:** 推進器（review-start.sh，自動）
**To:** review（非常駐 tab）
**Background:** 任務 PARITY-swe 的 PR #376（swe 分支 `PARITY-swe-20261809`）等 review（作者、審查者、合併者分開：你只審，合併由 platform 經腳本或使用者執行）。CI 的 build／test／lint 與 merge-guard 由腳本另外判定。你的判定決定是否合入 main：PASS → platform 以腳本用 merge commit 合併（碰資源類／策略面則改由使用者在 GitHub 合併）；FAIL → 退回該任務在原分支修正後重推。
**PR head：** 672d0e5647ef4e5cdd635508214f1d931712b34f
**Scope:** 只審查、只讀。你只有 Read／Grep／Glob 與 Edit（權限只允許 Edit 本單；其他工具與寫入一律被拒、不會詢問）；唯一可寫的是本單最後的 Reply 區。審查資料都在 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-376/。review tab 不需回報 AGENTS.md hash（非常駐工具角色）。

## 本批任務
| Task ID | 合併單（含驗收條件） | 任務完整 diff（依序讀完） | 新增／刪除行 |
|---|---|---|---|
| PARITY-swe | /home/ubuntu/Workspace/oh-my-moda/handoff/PARITY-swe-merge-platform.md | /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-376/PR.diff | 13／13 |

**Steps:**（每步用真的 tool 呼叫；不載入其他 skill）
1. Read /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-376/checks.md 與 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-376/files.txt：記下自動檢查列出的項目與改了哪些檔。
2. Read 上表的 PR 紀錄（swe 寫的說明與驗收條件、REQ 編號）；有 REQ 編號就用 Grep（pattern `REQ-<編號>`，path /home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/requirements/sa，files_with_matches）找到檔案後 Read 其功能描述與驗收條件。
3. Read 上表列出的 diff 檔，全部讀完（檔案長就用 offset 分段讀到結尾）。
4. 核對：改動是否符合驗收條件與 REQ；有無明顯正確性 bug（邏輯錯、panic／unwrap 於使用者輸入、錯誤被吞掉）、刪掉既有行為、與任務無關的改動、改 scripts／hooks、備份暫存檔、巢狀重複目錄、crates/ 外不會編譯的 .rs、憑證。有疑義但不確定是缺陷 → 分類寫「需求待釐清」。
5. 用 Edit 在本單最後一行（Reply 標題行，括號註明判定寫在此行之後）之後寫判定（old_string＝Read 本單取得的最後一行，逐字複製；全檔只有它是完整的標題行）。格式：「**Head：** <PR head 40 位>」下一行「**Review：** PASS」或「**Review：** FAIL」（全單各一行、不放在 ``` 區塊或 > 引用內）；FAIL 時每個有問題的任務一行「- <TaskID>｜實作缺陷｜<理由>」或「- <TaskID>｜需求待釐清｜<理由>」（沒問題的任務不列，摘要寫成一般段落、不用清單符號）。Head 照抄 `672d0e5647ef4e5cdd635508214f1d931712b34f`（40 位，不可縮短）。要改判定就 Edit 原有的兩行，不要再加一組。
6. Read /home/ubuntu/Workspace/oh-my-moda/handoff/PR-376-review.md（offset 用最後 20 行）確認判定格式正確。完成後本輪結束：不 prompt 任何人；推進器讀到判定會自動處理並關本 tab。

## Reply（review 判定寫在此行之後）
**Head：** 672d0e5647ef4e5cdd635508214f1d931712b34f
**Review：** FAIL
- PARITY-swe｜實作缺陷｜狀態欄從 ❌/🟡/⚠️ 批次改為 ✅/🟡，卻未附任何新部署執行檔實測紀錄（無日期、無 deployed hash、無指令與輸出），違反 PARITY-claude-code.md「以已部署執行檔實測為準，不以 backlog／部署報告為準」原則；且與既有 REQ 驗收測試紀錄直接矛盾：(1) REQ-010-session-resume.md 2026-12-07 實測（deployed 3c27af4）：`--continue`、`--resume` 不存在（`unexpected argument`，exit 2），同一 `--session-id` 二度呼叫模型回答「沒有」，歷史未注入；單中卻將 `-c/--continue`、`-r/--resume` 列 ✅、將 session 歷史回放列 🟡（宣稱 attach_history 已把 persisted history 註入模型上下文）。(2) REQ-012-non-interactive.md 2026-12-05 實測（deployed 3c27af4）：`--print` 為必帶值旗標，`-p` 不存在，`--output-format` 不存在（exit 2）；單中卻將 `-p/--print` 布林＋`--output-format text/json/stream-json` 列 ✅。(3) REQ-008-memory.md 與 PARITY §8：ommd 故意不載入 CLAUDE.md 改讀 AGENTS.md（使用者 2026-12-06 明示、PM 核准例外），CLAUDE.md marker 實測回 `NONE`；單中卻將「專案根目錄 CLAUDE.md 五層自動載入並納入系統提示（claudemd_injection 測試通過）」列 ✅。(4) 其餘「預設互動 REPL（`/help`/`/exit` 等）✅、內建工具迴圈 Read/Write/Edit/Bash/Glob/Grep/WebFetch ✅（Boot-2 測試通過）、hooks PreToolUse/Stop ✅（Boot-3 測試通過）」同樣僅以「測試通過」宣稱 ✅，但該表先前實測記錄（bare `ommd` 印 Hello, moda! + help 後退出；模型稱無 Bash 工具；無 hooks 註冊點）並未以新測試紀錄取代，無從核對。docs/test-reports/PARITY-swe*、docs/qa/PARITY-swe* 均不存在，無 platform 測試報告可佐證。形式檢查通過（僅 1 個 docs 檔、無衝突標記、無備份暫存檔、無 scripts／hooks／憑證），但內容與 REQ/實測不符，建議退回原分支，將上述欄位改回 ❌/🟡 並標註待重新實測，或補足附測試紀錄的狀態異動後重推。
