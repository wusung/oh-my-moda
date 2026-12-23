**Task ID:** PR-687-review
**From:** 推進器（review-start.sh，自動）
**To:** review（非常駐 tab）
**Background:** 任務 D-181 的 PR #687（swe 分支 `D-181-swe-20262299`）等 review（作者、審查者、合併者分開：你只審，合併由 platform 經腳本或使用者執行）。CI 的 build／test／lint 與 merge-guard 由腳本另外判定。你的判定決定是否合入 main：PASS → platform 以腳本用 merge commit 合併（碰資源類／策略面則改由使用者在 GitHub 合併）；FAIL → 退回該任務在原分支修正後重推。
**PR head：** f55441bd0761cb2cce4ef98039e64f1793d1eb34
**Scope:** 只審查、只讀。你只有 Read／Grep／Glob 與 Edit（權限只允許 Edit 本單；其他工具與寫入一律被拒、不會詢問）；唯一可寫的是本單最後的 Reply 區。審查資料都在 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-687/。review tab 不需回報 AGENTS.md hash（非常駐工具角色）。

## 本批任務
| Task ID | 合併單（含驗收條件） | 任務完整 diff（依序讀完） | 新增／刪除行 |
|---|---|---|---|
| D-181 | /home/ubuntu/Workspace/oh-my-moda/handoff/D-181-merge-platform.md | /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-687/PR.diff | 732／44 |

**Steps:**（每步用真的 tool 呼叫；不載入其他 skill）
1. Read /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-687/checks.md 與 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-687/files.txt：記下自動檢查列出的項目與改了哪些檔。
2. Read 上表的 PR 紀錄（swe 寫的說明與驗收條件、REQ 編號）；有 REQ 編號就用 Grep（pattern `REQ-<編號>`，path /home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/requirements/sa，files_with_matches）找到檔案後 Read 其功能描述與驗收條件。
3. Read 上表列出的 diff 檔，全部讀完（檔案長就用 offset 分段讀到結尾）。
4. 核對：改動是否符合驗收條件與 REQ；有無明顯正確性 bug（邏輯錯、panic／unwrap 於使用者輸入、錯誤被吞掉）、刪掉既有行為、與任務無關的改動、改 scripts／hooks、備份暫存檔、巢狀重複目錄、crates/ 外不會編譯的 .rs、憑證。有疑義但不確定是缺陷 → 分類寫「需求待釐清」。
5. 用 Edit 在本單最後一行（Reply 標題行，括號註明判定寫在此行之後）之後寫判定（old_string＝Read 本單取得的最後一行，逐字複製；全檔只有它是完整的標題行）。格式：「**Head：** <PR head 40 位>」下一行「**Review：** PASS」或「**Review：** FAIL」（全單各一行、不放在 ``` 區塊或 > 引用內）；FAIL 時每個有問題的任務一行「- <TaskID>｜實作缺陷｜<理由>」或「- <TaskID>｜需求待釐清｜<理由>」（沒問題的任務不列，摘要寫成一般段落、不用清單符號）。Head 照抄 `f55441bd0761cb2cce4ef98039e64f1793d1eb34`（40 位，不可縮短）。要改判定就 Edit 原有的兩行，不要再加一組。
6. Read /home/ubuntu/Workspace/oh-my-moda/handoff/PR-687-review.md（offset 用最後 20 行）確認判定格式正確。完成後本輪結束：不 prompt 任何人；推進器讀到判定會自動處理並關本 tab。

## Reply（review 判定寫在此行之後）

**Head：** f55441bd0761cb2cce4ef98039e64f1793d1eb34
**Review：** PASS

摘要：已讀完整 diff，並對照該分支 worktree 的原始碼（分支 ref 等於上列 Head）。只讀審查，未執行測試；測試結果以 CI 為準。

驗收核對：互動最終回答、工具呼叫前的中間文字、`-p` 文字輸出都經過 `for_stdout()`，只在 stdout 是終端時過濾；json／stream-json、會話紀錄、`/copy` 內容維持原文。過濾器整段移除 CSI／OSC／DCS，遇換行即結束，未結束的序列有長度上限，切段時狀態延續。`/resume`、`/copy` 選單與信任錯誤訊息、工具標頭、D-091 的 C1、`subagent_prompt_is_safe` 都符合 backlog 的 D-181、D-091 列。ommd 自己的顏色在過濾後才加。沒有發現無關改動、scripts／hooks 改動或憑證。

不擋合併的後續項目：`crates/oh-my-moda-cli/src/commands/auto_mode/critique.rs:56` 仍以 `println!("{}", generation.text)` 原樣印出模型文字，swe 的「只列出，未修」清單也沒有列到。它是獨立子命令，不在 D-181 驗收範圍（互動模式與 `-p`），所以不判 FAIL；建議另開單套用 `for_stdout()`，與 slash command 輸出、端點錯誤訊息等已列出的未修項目一併處理。
