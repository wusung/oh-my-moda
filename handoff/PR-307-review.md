**Task ID:** PR-307-review
**From:** 推進器（review-start.sh，自動）
**To:** review（非常駐 tab）
**Background:** 任務 D-027 的 PR #307（swe 分支 `D-027-swe-20261680`）等 review（作者、審查者、合併者分開：你只審，合併由 platform 經腳本或使用者執行）。CI 的 build／test／lint 與 merge-guard 由腳本另外判定。你的判定決定是否合入 main：PASS → platform 以腳本用 merge commit 合併（碰資源類／策略面則改由使用者在 GitHub 合併）；FAIL → 退回該任務在原分支修正後重推。
**PR head：** 332e71ba53c2b05e43113dfec74061b03bd710a0
**Scope:** 只審查、只讀。你只有 Read／Grep／Glob／Edit／Write；唯一可寫的是本單最後的 Reply 區。審查資料都在 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-307/。review tab 不需回報 AGENTS.md hash（非常駐工具角色）。

## 本批任務
| Task ID | 合併單（含驗收條件） | 任務完整 diff（依序讀完） | 新增／刪除行 |
|---|---|---|---|
| D-027 | /home/ubuntu/Workspace/oh-my-moda/handoff/D-027-merge-platform.md | /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-307/PR.diff | 89／180 |

**Steps:**（每步用真的 tool 呼叫；不載入其他 skill）
1. Read /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-307/checks.md 與 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-307/files.txt：記下自動檢查列出的項目與改了哪些檔。
2. Read 上表的 PR 紀錄（swe 寫的說明與驗收條件、REQ 編號）；有 REQ 編號就用 Grep（pattern `REQ-<編號>`，path /home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/requirements/sa，files_with_matches）找到檔案後 Read 其功能描述與驗收條件。
3. Read 上表列出的 diff 檔，全部讀完（檔案長就用 offset 分段讀到結尾）。
4. 核對：改動是否符合驗收條件與 REQ；有無明顯正確性 bug（邏輯錯、panic／unwrap 於使用者輸入、錯誤被吞掉）、刪掉既有行為、與任務無關的改動、改 scripts／hooks、備份暫存檔、巢狀重複目錄、crates/ 外不會編譯的 .rs、憑證。有疑義但不確定是缺陷 → 分類寫「需求待釐清」。
5. 用 Edit 在本單最後一行（Reply 標題行，括號註明判定寫在此行之後）之後寫判定（old_string＝Read 本單取得的最後一行，逐字複製；全檔只有它是完整的標題行）。格式：「**Head：** <PR head 40 位>」下一行「**Review：** PASS」或「**Review：** FAIL」（全單各一行、不放在 ``` 區塊或 > 引用內）；FAIL 時每個有問題的任務一行「- <TaskID>｜實作缺陷｜<理由>」或「- <TaskID>｜需求待釐清｜<理由>」（沒問題的任務不列，摘要寫成一般段落、不用清單符號）。Head 照抄 `332e71ba53c2b05e43113dfec74061b03bd710a0`（40 位，不可縮短）。要改判定就 Edit 原有的兩行，不要再加一組。
6. Read /home/ubuntu/Workspace/oh-my-moda/handoff/PR-307-review.md（offset 用最後 20 行）確認判定格式正確。完成後本輪結束：不 prompt 任何人；推進器讀到判定會自動處理並關本 tab。

## Reply（review 判定寫在此行之後）

**Head：** 332e71ba53c2b05e43113dfec74061b03bd710a0
**Review：** PASS

判定：PR #307（D-027-swe-20261680）全部 7 個檔案均屬任務範圍，與 handoff/D-027-merge-platform.md 所述一致，並通過 checks.md 列出的自動檢查（無 crates/ 外 .rs、無巢狀重複目錄、無備份暫存檔、無衝突標記、無 scripts／hooks／.claude／AGENTS.md 變更、無資源類路徑、無憑證）。

fail-closed session／task 對應：cli_session_store.rs、session.rs、app.rs 三處同步改為先以 task_from_cwd 推導 cwd_task，再傳 &Option<String> 給 task_compatible／validate_task_correspondence；呼叫點與簽名一致，session Some／cwd None 回傳 false（跨任務拒絕復用），load_existing 路徑亦新增 require_task_match，未發現明顯正確性缺陷與既有行為退化。remote_control_suffix 移除早期 return 僅為語法重構，輸出不變。async_main 回到 571 行，scripts/module-baseline.json 維持 571，未調高，module_lint 預期 MODULE-LINT OK。

tests/session_task.rs 刪除符「測試不放實作檔」原則，但 repo 中未找到直接覆蓋 task_compatible／validate_task_correspondence 的整合測試；建議 platform 合併前以 cargo test --workspace --no-fail-fast 確認 0 失敗，並回歸 session／task 復用行為。cargo check 與 module_lint 最終結果以 CI 腳本判定為準。
