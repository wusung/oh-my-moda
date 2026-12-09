**Task ID:** PR-23-review
**From:** 推進器（review-start.sh，自動）
**To:** review（非常駐 tab）
**Background:** 批次 `batch-20261209-2151` 已在批次 worktree 通過 build＋test＋驗收，開了 GitHub PR #23 等 review。你的判定決定是否合入 main：PASS → 腳本以 merge commit 合併（碰敏感路徑則改由使用者在 GitHub 合併）；FAIL → 你列出的任務退回原分支修正，本批撤下。
**PR head：** 1fae6ca39d11428413a6db0647202a6f879f67c6
**Scope:** 只審查、只讀。你只有 Read／Grep／Glob／Edit／Write；唯一可寫的是本單最後的 Reply 區。審查資料都在 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-23/。review tab 不需回報 AGENTS.md hash（非常駐工具角色）。

## 本批任務
| Task ID | 合併單（含驗收條件） | 任務完整 diff（依序讀完） | 新增／刪除行 |
|---|---|---|---|
| SA-200 | /home/ubuntu/Workspace/oh-my-moda/handoff/SA-200-merge-platform.md | /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-23/SA-200.part-00.diff /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-23/SA-200.part-01.diff | 36／2258 |

**Steps:**（每步用真的 tool 呼叫；不載入其他 skill）
1. Read /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-23/checks.md 與 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-23/files.txt：記下自動檢查列出的項目與改了哪些檔。
2. 對上表每個任務：Read 它的合併單，記下驗收條件與 REQ 編號；有 REQ 編號就用 Grep（pattern `REQ-<編號>`，path /home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/requirements/sa，files_with_matches）找到檔案後 Read 其功能描述與驗收條件。
3. Read 上表列出的 diff 檔，全部讀完（檔案長就用 offset 分段讀到結尾）。
4. 逐任務核對：自動檢查的項目是否屬於該任務；改動是否符合驗收條件與 REQ；有無明顯正確性 bug（邏輯錯、panic／unwrap 於使用者輸入、錯誤被吞掉）、刪掉既有行為、與任務無關的改動、任務分支改 scripts／hooks、備份暫存檔、巢狀重複目錄、crates/ 外不會編譯的 .rs、憑證。有疑義但不確定是缺陷 → 分類寫「需求待釐清」。
5. 用 Edit 在本單最後一行（Reply 標題行，括號註明判定寫在此行之後）之後寫判定（old_string＝Read 本單取得的最後一行，逐字複製；全檔只有它是完整的標題行）。格式：「**Head：** <PR head 40 位>」下一行「**Review：** PASS」或「**Review：** FAIL」（全單各一行、不放在 ``` 區塊或 > 引用內）；FAIL 時每個有問題的任務一行「- <TaskID>｜實作缺陷｜<理由>」或「- <TaskID>｜需求待釐清｜<理由>」（沒問題的任務不列，摘要寫成一般段落、不用清單符號）。Head 照抄 `1fae6ca39d11428413a6db0647202a6f879f67c6`（40 位，不可縮短）。要改判定就 Edit 原有的兩行，不要再加一組。
6. Read /home/ubuntu/Workspace/oh-my-moda/handoff/PR-23-review.md（offset 用最後 20 行）確認判定格式正確。完成後本輪結束：不 prompt 任何人；推進器讀到判定會自動處理並關本 tab。

## Reply（review 判定寫在此行之後）
**Head：** 1fae6ca39d11428413a6db0647202a6f879f67c6
**Review：** PASS
