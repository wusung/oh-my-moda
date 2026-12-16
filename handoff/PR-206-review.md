**Task ID:** PR-206-review
**From:** 推進器（review-start.sh，自動）
**To:** review（非常駐 tab）
**Background:** 任務 SA-076 的 PR #206（swe 分支 `SA-076-swe-20261481`）等 review（作者、審查者、合併者分開：你只審，合併由 platform 經腳本或使用者執行）。CI 的 build／test／lint 與 merge-guard 由腳本另外判定。你的判定決定是否合入 main：PASS → platform 以腳本用 merge commit 合併（碰資源類／策略面則改由使用者在 GitHub 合併）；FAIL → 退回該任務在原分支修正後重推。
**PR head：** 7d939b73dc7698dd7f395eb89f5ffb6df0290d3c
**Scope:** 只審查、只讀。你只有 Read／Grep／Glob／Edit／Write；唯一可寫的是本單最後的 Reply 區。審查資料都在 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-206/。review tab 不需回報 AGENTS.md hash（非常駐工具角色）。

## 本批任務
| Task ID | 合併單（含驗收條件） | 任務完整 diff（依序讀完） | 新增／刪除行 |
|---|---|---|---|
| SA-076 | /home/ubuntu/Workspace/oh-my-moda/handoff/SA-076-merge-platform.md | /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-206/PR.diff | 144／0 |

**Steps:**（每步用真的 tool 呼叫；不載入其他 skill）
1. Read /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-206/checks.md 與 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-206/files.txt：記下自動檢查列出的項目與改了哪些檔。
2. Read 上表的 PR 紀錄（swe 寫的說明與驗收條件、REQ 編號）；有 REQ 編號就用 Grep（pattern `REQ-<編號>`，path /home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/requirements/sa，files_with_matches）找到檔案後 Read 其功能描述與驗收條件。
3. Read 上表列出的 diff 檔，全部讀完（檔案長就用 offset 分段讀到結尾）。
4. 核對：改動是否符合驗收條件與 REQ；有無明顯正確性 bug（邏輯錯、panic／unwrap 於使用者輸入、錯誤被吞掉）、刪掉既有行為、與任務無關的改動、改 scripts／hooks、備份暫存檔、巢狀重複目錄、crates/ 外不會編譯的 .rs、憑證。有疑義但不確定是缺陷 → 分類寫「需求待釐清」。
5. 用 Edit 在本單最後一行（Reply 標題行，括號註明判定寫在此行之後）之後寫判定（old_string＝Read 本單取得的最後一行，逐字複製；全檔只有它是完整的標題行）。格式：「**Head：** <PR head 40 位>」下一行「**Review：** PASS」或「**Review：** FAIL」（全單各一行、不放在 ``` 區塊或 > 引用內）；FAIL 時每個有問題的任務一行「- <TaskID>｜實作缺陷｜<理由>」或「- <TaskID>｜需求待釐清｜<理由>」（沒問題的任務不列，摘要寫成一般段落、不用清單符號）。Head 照抄 `7d939b73dc7698dd7f395eb89f5ffb6df0290d3c`（40 位，不可縮短）。要改判定就 Edit 原有的兩行，不要再加一組。
6. Read /home/ubuntu/Workspace/oh-my-moda/handoff/PR-206-review.md（offset 用最後 20 行）確認判定格式正確。完成後本輪結束：不 prompt 任何人；推進器讀到判定會自動處理並關本 tab。

## Reply（review 判定寫在此行之後）
**Head：** 7d939b73dc7698dd7f395eb89f5ffb6df0290d3c
**Review：** PASS

SA-076（PR #206）：實作 `--json-schema <path>`（REQ-019）。新增 `jsonschema = "0.66"` 依賴、`args.rs` 的 `json_schema` 欄位、`json_schema.rs` 的 schema 載入/編譯/驗證與失敗輸出（`{"error":"Error: input does not match JSON schema"}`，exit 1），並在 `commands/default.rs` `--print` 路徑中於執行前驗證輸入、輸出前驗證輸出；未提供 `--json-schema` 時不做驗證（FR-019-03）。與 main 的衝突已以 main 的 `args.print && !args.run` 條件解決，並保留 SA-076 的驗證區塊。`cargo check --workspace --tests` 與 `cargo test --workspace --no-fail-fast` 全通過（0 失敗）；`json_schema.rs` 內含 4 個單元測試。未發現與任務無關的改動、scripts/hooks/.claude/.github/AGENTS.md 變更、備份暫存檔、巢狀重複目錄或憑證；checks.md 列出的兩份 `docs/notes/swe/SA-076.md` 為任務相關的 swe 筆記。符合 AC-019-01／AC-019-02 與 FR-019-01／02／03，判定 PASS，可合入 main。
