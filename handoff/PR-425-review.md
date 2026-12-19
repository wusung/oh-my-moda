**Task ID:** PR-425-review
**From:** 推進器（review-start.sh，自動）
**To:** review（非常駐 tab）
**Background:** 任務 SA-008 的 PR #425（swe 分支 `SA-008-swe-20261887`）等 review（作者、審查者、合併者分開：你只審，合併由 platform 經腳本或使用者執行）。CI 的 build／test／lint 與 merge-guard 由腳本另外判定。你的判定決定是否合入 main：PASS → platform 以腳本用 merge commit 合併（碰資源類／策略面則改由使用者在 GitHub 合併）；FAIL → 退回該任務在原分支修正後重推。
**PR head：** a82011b333f841f8a8873b581441e2978a7dd1ce
**Scope:** 只審查、只讀。你只有 Read／Grep／Glob 與 Edit（權限只允許 Edit 本單；其他工具與寫入一律被拒、不會詢問）；唯一可寫的是本單最後的 Reply 區。審查資料都在 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-425/。review tab 不需回報 AGENTS.md hash（非常駐工具角色）。

## 本批任務
| Task ID | 合併單（含驗收條件） | 任務完整 diff（依序讀完） | 新增／刪除行 |
|---|---|---|---|
| SA-008 | /home/ubuntu/Workspace/oh-my-moda/handoff/SA-008-merge-platform.md | /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-425/PR.diff | 62／62 |

**Steps:**（每步用真的 tool 呼叫；不載入其他 skill）
1. Read /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-425/checks.md 與 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-425/files.txt：記下自動檢查列出的項目與改了哪些檔。
2. Read 上表的 PR 紀錄（swe 寫的說明與驗收條件、REQ 編號）；有 REQ 編號就用 Grep（pattern `REQ-<編號>`，path /home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/requirements/sa，files_with_matches）找到檔案後 Read 其功能描述與驗收條件。
3. Read 上表列出的 diff 檔，全部讀完（檔案長就用 offset 分段讀到結尾）。
4. 核對：改動是否符合驗收條件與 REQ；有無明顯正確性 bug（邏輯錯、panic／unwrap 於使用者輸入、錯誤被吞掉）、刪掉既有行為、與任務無關的改動、改 scripts／hooks、備份暫存檔、巢狀重複目錄、crates/ 外不會編譯的 .rs、憑證。有疑義但不確定是缺陷 → 分類寫「需求待釐清」。
5. 用 Edit 在本單最後一行（Reply 標題行，括號註明判定寫在此行之後）之後寫判定（old_string＝Read 本單取得的最後一行，逐字複製；全檔只有它是完整的標題行）。格式：「**Head：** <PR head 40 位>」下一行「**Review：** PASS」或「**Review：** FAIL」（全單各一行、不放在 ``` 區塊或 > 引用內）；FAIL 時每個有問題的任務一行「- <TaskID>｜實作缺陷｜<理由>」或「- <TaskID>｜需求待釐清｜<理由>」（沒問題的任務不列，摘要寫成一般段落、不用清單符號）。Head 照抄 `a82011b333f841f8a8873b581441e2978a7dd1ce`（40 位，不可縮短）。要改判定就 Edit 原有的兩行，不要再加一組。
6. Read /home/ubuntu/Workspace/oh-my-moda/handoff/PR-425-review.md（offset 用最後 20 行）確認判定格式正確。完成後本輪結束：不 prompt 任何人；推進器讀到判定會自動處理並關本 tab。

## Reply（review 判定寫在此行之後）
**Head：** a82011b333f841f8a8873b581441e2978a7dd1ce
**Review：** PASS

SA-008 的淨 diff（62／62，5 檔，皆在 crates/ 內）把 `claude_md.rs` 的 `hierarchy()` 五層全改為 AGENTS.md。路徑與順序依序為 `~/.claude/AGENTS.md` → `<root>/AGENTS.md` → `<root>/.claude/AGENTS.md` → `<root>/AGENTS.local.md` → `<root>/.claude/AGENTS.local.md`，與 REQ-008 FR-008-01／FR-008-06 及階層表逐項相符。標記 tag 改為 `user AGENTS.md` 等，符合 FR-008-08 範例。讀取失敗警告改為 `ommd: warning: cannot read AGENTS.md layer '<tag>' at <path>: <err>`，只含 tag 與路徑、不含檔案內容，符合 AC-008-03 與 NFR-008-04。不再讀 CLAUDE.md 是 REQ-008 依使用者 2026-12-06 明示要求的例外，不算刪掉既有行為。單元測試與 `claudemd_injection` 整合測試的 fixture、斷言都已同步改名，marker 字串沒變。agent.rs 與 agent/tests.rs 只改註解。Grep main 的 crates/：舊 tag 字串與 `"CLAUDE.md"` 檔名只出現在本 diff 涵蓋的 3 檔（claude_md.rs、claude_md/tests.rs、claudemd_injection.rs），沒有其他使用端會因改名而失配。自動檢查各項皆為「無」；沒有改到 scripts／hooks、沒有憑證或暫存檔、沒有與任務無關的改動。PR 說明提到 qa 腳本 `tests/acceptance/SA-008.sh` 的 `run()` 沒有 cd 進 fixture repo，屬 qa 驗收腳本問題，不在本 PR 範圍，不影響本判定。
