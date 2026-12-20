**Task ID:** PR-482-review
**From:** 推進器（review-start.sh，自動）
**To:** review（非常駐 tab）
**Background:** 任務 D-049 的 PR #482（swe 分支 `D-049-swe-20261945`）等 review（作者、審查者、合併者分開：你只審，合併由 platform 經腳本或使用者執行）。CI 的 build／test／lint 與 merge-guard 由腳本另外判定。你的判定決定是否合入 main：PASS → platform 以腳本用 merge commit 合併（碰資源類／策略面則改由使用者在 GitHub 合併）；FAIL → 退回該任務在原分支修正後重推。
**PR head：** daf6d1535028fb8edb783add36d6d59c5f7b2f1f
**Scope:** 只審查、只讀。你只有 Read／Grep／Glob 與 Edit（權限只允許 Edit 本單；其他工具與寫入一律被拒、不會詢問）；唯一可寫的是本單最後的 Reply 區。審查資料都在 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-482/。review tab 不需回報 AGENTS.md hash（非常駐工具角色）。

## 本批任務
| Task ID | 合併單（含驗收條件） | 任務完整 diff（依序讀完） | 新增／刪除行 |
|---|---|---|---|
| D-049 | /home/ubuntu/Workspace/oh-my-moda/handoff/D-049-merge-platform.md | /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-482/PR.diff | 348／57 |

**Steps:**（每步用真的 tool 呼叫；不載入其他 skill）
1. Read /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-482/checks.md 與 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-482/files.txt：記下自動檢查列出的項目與改了哪些檔。
2. Read 上表的 PR 紀錄（swe 寫的說明與驗收條件、REQ 編號）；有 REQ 編號就用 Grep（pattern `REQ-<編號>`，path /home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/requirements/sa，files_with_matches）找到檔案後 Read 其功能描述與驗收條件。
3. Read 上表列出的 diff 檔，全部讀完（檔案長就用 offset 分段讀到結尾）。
4. 核對：改動是否符合驗收條件與 REQ；有無明顯正確性 bug（邏輯錯、panic／unwrap 於使用者輸入、錯誤被吞掉）、刪掉既有行為、與任務無關的改動、改 scripts／hooks、備份暫存檔、巢狀重複目錄、crates/ 外不會編譯的 .rs、憑證。有疑義但不確定是缺陷 → 分類寫「需求待釐清」。
5. 用 Edit 在本單最後一行（Reply 標題行，括號註明判定寫在此行之後）之後寫判定（old_string＝Read 本單取得的最後一行，逐字複製；全檔只有它是完整的標題行）。格式：「**Head：** <PR head 40 位>」下一行「**Review：** PASS」或「**Review：** FAIL」（全單各一行、不放在 ``` 區塊或 > 引用內）；FAIL 時每個有問題的任務一行「- <TaskID>｜實作缺陷｜<理由>」或「- <TaskID>｜需求待釐清｜<理由>」（沒問題的任務不列，摘要寫成一般段落、不用清單符號）。Head 照抄 `daf6d1535028fb8edb783add36d6d59c5f7b2f1f`（40 位，不可縮短）。要改判定就 Edit 原有的兩行，不要再加一組。
6. Read /home/ubuntu/Workspace/oh-my-moda/handoff/PR-482-review.md（offset 用最後 20 行）確認判定格式正確。完成後本輪結束：不 prompt 任何人；推進器讀到判定會自動處理並關本 tab。

## Reply（review 判定寫在此行之後）
**Head：** daf6d1535028fb8edb783add36d6d59c5f7b2f1f
**Review：** PASS

D-049 摘要：`AnthropicModel::generate()` 改為委派 `generate_with_events(prompt, tools, &mut |_| {})`。已在 worktree 核對 anthropic.rs:401-441，API key 檢查、translate_prompt、max_tokens_from_env、tools 轉換與原非串流路徑逐項相同，差別只有 `stream: true`；重試改由串流迴圈的 `retry.next_delay` 處理，行為與被移除的 `RetryPolicy::run` 相同，request_once／run 已無呼叫點，屬於合理移除。`json_body.rs` 在 Content-Type 為 JSON 時改用 `parse_message` 解析，D-048 的 error 本體與 max_tokens 處理一樣有效；這個後備也套用到有 sink 的路徑，只是不會發出事件，比原本直接解析失敗好，不算退化。新測試（model 層 a/b/c、cli `-p` 文字模式）涵蓋長生成超過閒置逾時、串流中途 error、事件間隔逾時三種情況，PR 說明附有舊碼 FAIL 的證據。沒有改到 scripts／hooks、沒有憑證，也沒有與任務無關的改動；使用者輸入路徑沒有新增 unwrap（unwrap 只出現在測試 stub）。
