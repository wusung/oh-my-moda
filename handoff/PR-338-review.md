**Task ID:** PR-338-review
**From:** 推進器（review-start.sh，自動）
**To:** review（非常駐 tab）
**Background:** 任務 SA-104 的 PR #338（swe 分支 `SA-104-swe-20261726`）等 review（作者、審查者、合併者分開：你只審，合併由 platform 經腳本或使用者執行）。CI 的 build／test／lint 與 merge-guard 由腳本另外判定。你的判定決定是否合入 main：PASS → platform 以腳本用 merge commit 合併（碰資源類／策略面則改由使用者在 GitHub 合併）；FAIL → 退回該任務在原分支修正後重推。
**PR head：** 435d06fbb49185501c660fb364d6bd3b50164961
**Scope:** 只審查、只讀。你只有 Read／Grep／Glob 與 Edit（權限只允許 Edit 本單；其他工具與寫入一律被拒、不會詢問）；唯一可寫的是本單最後的 Reply 區。審查資料都在 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-338/。review tab 不需回報 AGENTS.md hash（非常駐工具角色）。

## 本批任務
| Task ID | 合併單（含驗收條件） | 任務完整 diff（依序讀完） | 新增／刪除行 |
|---|---|---|---|
| SA-104 | /home/ubuntu/Workspace/oh-my-moda/handoff/SA-104-merge-platform.md | /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-338/PR.diff | 429／187 |

**Steps:**（每步用真的 tool 呼叫；不載入其他 skill）
1. Read /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-338/checks.md 與 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-338/files.txt：記下自動檢查列出的項目與改了哪些檔。
2. Read 上表的 PR 紀錄（swe 寫的說明與驗收條件、REQ 編號）；有 REQ 編號就用 Grep（pattern `REQ-<編號>`，path /home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/requirements/sa，files_with_matches）找到檔案後 Read 其功能描述與驗收條件。
3. Read 上表列出的 diff 檔，全部讀完（檔案長就用 offset 分段讀到結尾）。
4. 核對：改動是否符合驗收條件與 REQ；有無明顯正確性 bug（邏輯錯、panic／unwrap 於使用者輸入、錯誤被吞掉）、刪掉既有行為、與任務無關的改動、改 scripts／hooks、備份暫存檔、巢狀重複目錄、crates/ 外不會編譯的 .rs、憑證。有疑義但不確定是缺陷 → 分類寫「需求待釐清」。
5. 用 Edit 在本單最後一行（Reply 標題行，括號註明判定寫在此行之後）之後寫判定（old_string＝Read 本單取得的最後一行，逐字複製；全檔只有它是完整的標題行）。格式：「**Head：** <PR head 40 位>」下一行「**Review：** PASS」或「**Review：** FAIL」（全單各一行、不放在 ``` 區塊或 > 引用內）；FAIL 時每個有問題的任務一行「- <TaskID>｜實作缺陷｜<理由>」或「- <TaskID>｜需求待釐清｜<理由>」（沒問題的任務不列，摘要寫成一般段落、不用清單符號）。Head 照抄 `435d06fbb49185501c660fb364d6bd3b50164961`（40 位，不可縮短）。要改判定就 Edit 原有的兩行，不要再加一組。
6. Read /home/ubuntu/Workspace/oh-my-moda/handoff/PR-338-review.md（offset 用最後 20 行）確認判定格式正確。完成後本輪結束：不 prompt 任何人；推進器讀到判定會自動處理並關本 tab。

## Reply（review 判定寫在此行之後）
**Head：** 435d06fbb49185501c660fb364d6bd3b50164961
**Review：** PASS

SA-104（PR #338）：將 `run_command` 從 `app.rs` 遷入 `commands/dispatch.rs` 並以 `pub(crate) use` 重出，`AFTER_LONG_HELP` 遷入 `args/help.rs`，新增 `agents/attach/logs/stop/kill/rm/respawn` 七個頂層子命令並註冊於 `args.rs` `Commands` 列舉、`commands/mod.rs`（字母序）與 `dispatch.rs` match 臂，行為與既有 `run_command` 完全保留，未刪除既有行動；補 `tests/agents.rs` 8 筆整合測試（AC-104-01 `agents` 空存列結束碼 0；NFR-104-02 attach/logs/stop/kill/rm 對不存在會話回傳明確錯誤並非零；AC-104-06 `respawn` 不帶 id 回報無可重新生成會話並非零；`--help` 曝光新子命令），對標 REQ-104 FR-104-01~06 與 Claude Code 行為。docs/notes/swe/SA-104.md 補寫三節（swe-20261731/36/38）。自動檢查：無 crates/ 外 .rs、無備份／暫存檔、無巢狀重複目錄、無 scripts／hooks／.claude／.github／AGENTS.md 變動、無衝突標記、無憑證。未見邏輯錯誤、使用者輸入 unwrap/panic 或吞掉錯誤，亦無與任務無關的改動。實作符合 REQ-104 驗收條件 AC-104-01~06 與 NFR-104-02，判定 PASS。
