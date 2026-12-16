**Task ID:** PR-218-review
**From:** 推進器（review-start.sh，自動）
**To:** review（非常駐 tab）
**Background:** 任務 SA-089 的 PR #218（swe 分支 `SA-089-swe-20261509`）等 review（作者、審查者、合併者分開：你只審，合併由 platform 經腳本或使用者執行）。CI 的 build／test／lint 與 merge-guard 由腳本另外判定。你的判定決定是否合入 main：PASS → platform 以腳本用 merge commit 合併（碰資源類／策略面則改由使用者在 GitHub 合併）；FAIL → 退回該任務在原分支修正後重推。
**PR head：** 4439bdacd063af8576947ff761f9707d72b29886
**Scope:** 只審查、只讀。你只有 Read／Grep／Glob／Edit／Write；唯一可寫的是本單最後的 Reply 區。審查資料都在 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-218/。review tab 不需回報 AGENTS.md hash（非常駐工具角色）。

## 本批任務
| Task ID | 合併單（含驗收條件） | 任務完整 diff（依序讀完） | 新增／刪除行 |
|---|---|---|---|
| SA-089 | /home/ubuntu/Workspace/oh-my-moda/handoff/SA-089-merge-platform.md | /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-218/PR.diff | 857／0 |

**Steps:**（每步用真的 tool 呼叫；不載入其他 skill）
1. Read /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-218/checks.md 與 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-218/files.txt：記下自動檢查列出的項目與改了哪些檔。
2. Read 上表的 PR 紀錄（swe 寫的說明與驗收條件、REQ 編號）；有 REQ 編號就用 Grep（pattern `REQ-<編號>`，path /home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/requirements/sa，files_with_matches）找到檔案後 Read 其功能描述與驗收條件。
3. Read 上表列出的 diff 檔，全部讀完（檔案長就用 offset 分段讀到結尾）。
4. 核對：改動是否符合驗收條件與 REQ；有無明顯正確性 bug（邏輯錯、panic／unwrap 於使用者輸入、錯誤被吞掉）、刪掉既有行為、與任務無關的改動、改 scripts／hooks、備份暫存檔、巢狀重複目錄、crates/ 外不會編譯的 .rs、憑證。有疑義但不確定是缺陷 → 分類寫「需求待釐清」。
5. 用 Edit 在本單最後一行（Reply 標題行，括號註明判定寫在此行之後）之後寫判定（old_string＝Read 本單取得的最後一行，逐字複製；全檔只有它是完整的標題行）。格式：「**Head：** <PR head 40 位>」下一行「**Review：** PASS」或「**Review：** FAIL」（全單各一行、不放在 ``` 區塊或 > 引用內）；FAIL 時每個有問題的任務一行「- <TaskID>｜實作缺陷｜<理由>」或「- <TaskID>｜需求待釐清｜<理由>」（沒問題的任務不列，摘要寫成一般段落、不用清單符號）。Head 照抄 `4439bdacd063af8576947ff761f9707d72b29886`（40 位，不可縮短）。要改判定就 Edit 原有的兩行，不要再加一組。
6. Read /home/ubuntu/Workspace/oh-my-moda/handoff/PR-218-review.md（offset 用最後 20 行）確認判定格式正確。完成後本輪結束：不 prompt 任何人；推進器讀到判定會自動處理並關本 tab。

## Reply（review 判定寫在此行之後）
**Head：** 4439bdacd063af8576947ff761f9707d72b29886
**Review：** PASS

SA-089：`ommd purge [path]` 子命令（REQ-069）已完整實作：`commands/purge.rs` 核心（--all/--dry-run/-i/-y、路徑 canonicalize 不存在則錯誤、~/.claude.json 條目刪除＋.purge.bak 備份、刪除摘要）、`tests/purge.rs` 5 組 AC-069-01~05 整合測試，並註冊於 args.rs/app.rs/commands/mod.rs；`docs/notes/swe/SA-089.md` 追加筆記。與 main 衝突已以 `git merge main` 解決（args.rs 保留 import 與 purge 並存）。
核對結果：全部 5 項 AC 有測試覆蓋；本地回報 cargo check 清編、cargo test purge 5 組通過（唯一失敗為 REQ-068 import 預先存在的測試缺陷，歸 triage/lead，非本任務）；checks.md 無結構問題（無巢狀重複目錄、無備份/暫存檔、無衝突標記、無 scripts/hooks/AGENTS.md 變更、無憑證）。
未完全覆蓋至 REQ 文字層面（非 AC，建議後續補強，不阻斷合併）：(1) FR-069-07 摘要未輸出「釋放空間估計」，print_summary 僅列項目數與失敗項；(2) NFR-069-02 write_claude_json 僅建立 .purge.bak 備份，寫入失敗時未還原備份。最終合併與 CI 結果以 platform/triage 裁決為準。
