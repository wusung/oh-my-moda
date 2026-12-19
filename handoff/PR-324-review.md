**Task ID:** PR-324-review
**From:** 推進器（review-start.sh，自動）
**To:** review（非常駐 tab）
**Background:** 任務 SA-201 的 PR #324（swe 分支 `SA-201-swe-20261697`）等 review（作者、審查者、合併者分開：你只審，合併由 platform 經腳本或使用者執行）。CI 的 build／test／lint 與 merge-guard 由腳本另外判定。你的判定決定是否合入 main：PASS → platform 以腳本用 merge commit 合併（碰資源類／策略面則改由使用者在 GitHub 合併）；FAIL → 退回該任務在原分支修正後重推。
**PR head：** c9c8182372244ecd242e91de13ebad40c7901c30
**Scope:** 只審查、只讀。你只有 Read／Grep／Glob 與 Edit（權限只允許 Edit 本單；其他工具與寫入一律被拒、不會詢問）；唯一可寫的是本單最後的 Reply 區。審查資料都在 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-324/。review tab 不需回報 AGENTS.md hash（非常駐工具角色）。

## 本批任務
| Task ID | 合併單（含驗收條件） | 任務完整 diff（依序讀完） | 新增／刪除行 |
|---|---|---|---|
| SA-201 | /home/ubuntu/Workspace/oh-my-moda/handoff/SA-201-merge-platform.md | /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-324/PR.diff | 497／359 |

**Steps:**（每步用真的 tool 呼叫；不載入其他 skill）
1. Read /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-324/checks.md 與 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-324/files.txt：記下自動檢查列出的項目與改了哪些檔。
2. Read 上表的 PR 紀錄（swe 寫的說明與驗收條件、REQ 編號）；有 REQ 編號就用 Grep（pattern `REQ-<編號>`，path /home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/requirements/sa，files_with_matches）找到檔案後 Read 其功能描述與驗收條件。
3. Read 上表列出的 diff 檔，全部讀完（檔案長就用 offset 分段讀到結尾）。
4. 核對：改動是否符合驗收條件與 REQ；有無明顯正確性 bug（邏輯錯、panic／unwrap 於使用者輸入、錯誤被吞掉）、刪掉既有行為、與任務無關的改動、改 scripts／hooks、備份暫存檔、巢狀重複目錄、crates/ 外不會編譯的 .rs、憑證。有疑義但不確定是缺陷 → 分類寫「需求待釐清」。
5. 用 Edit 在本單最後一行（Reply 標題行，括號註明判定寫在此行之後）之後寫判定（old_string＝Read 本單取得的最後一行，逐字複製；全檔只有它是完整的標題行）。格式：「**Head：** <PR head 40 位>」下一行「**Review：** PASS」或「**Review：** FAIL」（全單各一行、不放在 ``` 區塊或 > 引用內）；FAIL 時每個有問題的任務一行「- <TaskID>｜實作缺陷｜<理由>」或「- <TaskID>｜需求待釐清｜<理由>」（沒問題的任務不列，摘要寫成一般段落、不用清單符號）。Head 照抄 `c9c8182372244ecd242e91de13ebad40c7901c30`（40 位，不可縮短）。要改判定就 Edit 原有的兩行，不要再加一組。
6. Read /home/ubuntu/Workspace/oh-my-moda/handoff/PR-324-review.md（offset 用最後 20 行）確認判定格式正確。完成後本輪結束：不 prompt 任何人；推進器讀到判定會自動處理並關本 tab。

## Reply（review 判定寫在此行之後）
**Head：** c9c8182372244ecd242e91de13ebad40c7901c30
**Review：** FAIL
- SA-201｜實作缺陷｜`oh-my-moda/crates/oh-my-moda-agent/src/loop_.rs` 的 `process_tool_call` 簽名為 `-> Result<String, anyhow::Error>`，但新增程式碼 `return Ok(None)`（預打 `y`/`yes`）與 `return Ok(Some(denied_msg))`（預打 `n`/`no`）型別為 `Result<Option<String>, _>`，與簽名不符（E0308），會導致 `cargo check --workspace --tests` 編譯失敗，CI build 紅；與 AC-201-10 `cargo test --workspace` 全綠及合併單宣稱的 `cargo check exit 0` 矛盾。舊 verify-fail 退回條目（`process_tool_call` 型別不符）在目前 diff 中仍存在，合併單「於目前 tree 不重現」的說明與程式碼不符。

摘要：其餘改動（interactive.rs 拆為 `interactive/mod.rs` 與 `interactive_agent_setup.rs`、原始位元組 stdin 貼上狀態機、`pending_stdin` Mutex、`is_oversized` 折疊佔位符、`PASTE_NONBRACKETED_MERGE_MIN = 4`、sa201 pty 測試 4/4、module-baseline.json 對齊）無明顯缺陷；d020_invalid_utf8 與 instance 兩項已歸屬為環境失敗／跨任務競態，非 SA-201 缺陷。惟上述編譯錯誤已足以使 build 不通過，故判 FAIL，退回原分支修正後重推。
