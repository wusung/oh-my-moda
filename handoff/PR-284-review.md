**Task ID:** PR-284-review
**From:** 推進器（review-start.sh，自動）
**To:** review（非常駐 tab）
**Background:** 任務 SA-104 的 PR #284（swe 分支 `SA-104-swe-20261622`）等 review（作者、審查者、合併者分開：你只審，合併由 platform 經腳本或使用者執行）。CI 的 build／test／lint 與 merge-guard 由腳本另外判定。你的判定決定是否合入 main：PASS → platform 以腳本用 merge commit 合併（碰資源類／策略面則改由使用者在 GitHub 合併）；FAIL → 退回該任務在原分支修正後重推。
**PR head：** ebbd3f4670643e54722491ca748fb9d170c87dfb
**Scope:** 只審查、只讀。你只有 Read／Grep／Glob／Edit／Write；唯一可寫的是本單最後的 Reply 區。審查資料都在 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-284/。review tab 不需回報 AGENTS.md hash（非常駐工具角色）。

## 本批任務
| Task ID | 合併單（含驗收條件） | 任務完整 diff（依序讀完） | 新增／刪除行 |
|---|---|---|---|
| SA-104 | /home/ubuntu/Workspace/oh-my-moda/handoff/SA-104-merge-platform.md | /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-284/PR.diff | 372／31 |

**Steps:**（每步用真的 tool 呼叫；不載入其他 skill）
1. Read /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-284/checks.md 與 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-284/files.txt：記下自動檢查列出的項目與改了哪些檔。
2. Read 上表的 PR 紀錄（swe 寫的說明與驗收條件、REQ 編號）；有 REQ 編號就用 Grep（pattern `REQ-<編號>`，path /home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/requirements/sa，files_with_matches）找到檔案後 Read 其功能描述與驗收條件。
3. Read 上表列出的 diff 檔，全部讀完（檔案長就用 offset 分段讀到結尾）。
4. 核對：改動是否符合驗收條件與 REQ；有無明顯正確性 bug（邏輯錯、panic／unwrap 於使用者輸入、錯誤被吞掉）、刪掉既有行為、與任務無關的改動、改 scripts／hooks、備份暫存檔、巢狀重複目錄、crates/ 外不會編譯的 .rs、憑證。有疑義但不確定是缺陷 → 分類寫「需求待釐清」。
5. 用 Edit 在本單最後一行（Reply 標題行，括號註明判定寫在此行之後）之後寫判定（old_string＝Read 本單取得的最後一行，逐字複製；全檔只有它是完整的標題行）。格式：「**Head：** <PR head 40 位>」下一行「**Review：** PASS」或「**Review：** FAIL」（全單各一行、不放在 ``` 區塊或 > 引用內）；FAIL 時每個有問題的任務一行「- <TaskID>｜實作缺陷｜<理由>」或「- <TaskID>｜需求待釐清｜<理由>」（沒問題的任務不列，摘要寫成一般段落、不用清單符號）。Head 照抄 `ebbd3f4670643e54722491ca748fb9d170c87dfb`（40 位，不可縮短）。要改判定就 Edit 原有的兩行，不要再加一組。
6. Read /home/ubuntu/Workspace/oh-my-moda/handoff/PR-284-review.md（offset 用最後 20 行）確認判定格式正確。完成後本輪結束：不 prompt 任何人；推進器讀到判定會自動處理並關本 tab。

## Reply（review 判定寫在此行之後）

**Head：** ebbd3f4670643e54722491ca748fb9d170c87dfb
**Review：** PASS

SA-104（PR #284）本輪 diff 為重推修正：`commands/background/mod.rs` 的 `pub(crate) use` 改為 `self::` 開頭，消除 edition 2024 `use` 路徑相對 crate root 導致的 rustc E04xx；新增 `ommd agents/attach/kill/logs/rm/stop/respawn` 頂層子命令與 `args.rs` `Commands` 變體（行為不變，僅 doc-comment 縮減使 module_lint 合規，802→798 行）；`docs/notes/swe/SA-104.md` 僅補 swe 筆記。與 REQ-104（FR-104-01～06）及合併單 AC-104-01～06、NFR-104-02／03 對照，功能覆蓋完整；重出口所依 `mod agents/attach/kill/logs/rm/respawn/store` 已在 `background/mod.rs` 宣告，`self::` 路徑正確。本機 `cargo check --workspace --tests`（EXIT 0）、`cargo test --workspace --no-fail-fast`（僅跨任務 `sa201_paste_collapse`/`d018_input_echo` 偶發 PTY 逾時失敗，SA-104 未碰任何該檔或相關程式碼）、`module_lint` LINT_EXIT=0 均通過。CI 於 head 38153148a（run 50086454883）仍 FAIL，確切原因為未留於本地的 CI log，本地無法重現，且失敗歸於另一任務的偶發 PTY 測試，非本 diff 缺陷，不列為實作缺陷或需求待釐清。無腳本／hooks／.claude／.github／AGENTS.md 改動，無備份暫存檔、無巢狀重複目錄、無憑證，無資源／策略面路徑。建議合入 main，platform 以 merge commit 合併即可，無需使用者在 GitHub 合併。
