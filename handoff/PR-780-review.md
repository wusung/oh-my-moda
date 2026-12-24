**Task ID:** PR-780-review
**From:** 推進器（review-start.sh，自動）
**To:** review（非常駐 tab）
**Background:** 任務 D-250 的 PR #780（swe 分支 `D-250-swe-20262384`）等 review（作者、審查者、合併者分開：你只審，合併由 platform 經腳本或使用者執行）。CI 的 build／test／lint 與 merge-guard 由腳本另外判定。你的判定決定是否合入 main：PASS → platform 以腳本用 merge commit 合併（碰資源類／策略面則改由使用者在 GitHub 合併）；FAIL → 退回該任務在原分支修正後重推。
**PR head：** 59dfa5aa0af8b2e3d08e81178db765dad546b8ff
**Scope:** 只審查、只讀。你只有 Read／Grep／Glob 與 Edit（權限只允許 Edit 本單；其他工具與寫入一律被拒、不會詢問）；唯一可寫的是本單最後的 Reply 區。審查資料都在 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-780/。review tab 不需回報 AGENTS.md hash（非常駐工具角色）。

## 本批任務
| Task ID | 合併單（含驗收條件） | 任務完整 diff（依序讀完） | 新增／刪除行 |
|---|---|---|---|
| D-250 | /home/ubuntu/Workspace/oh-my-moda/handoff/D-250-merge-platform.md | /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-780/PR.diff | 481／32 |

**Steps:**（每步用真的 tool 呼叫；不載入其他 skill）
1. Read /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-780/checks.md 與 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-780/files.txt：記下自動檢查列出的項目與改了哪些檔。
2. Read 上表的 PR 紀錄（swe 寫的說明與驗收條件、REQ 編號）；有 REQ 編號就用 Grep（pattern `REQ-<編號>`，path /home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/requirements/sa，files_with_matches）找到檔案後 Read 其功能描述與驗收條件。
3. Read 上表列出的 diff 檔，全部讀完（檔案長就用 offset 分段讀到結尾）。
4. 核對：改動是否符合驗收條件與 REQ；有無明顯正確性 bug（邏輯錯、panic／unwrap 於使用者輸入、錯誤被吞掉）、刪掉既有行為、與任務無關的改動、改 scripts／hooks、備份暫存檔、巢狀重複目錄、crates/ 外不會編譯的 .rs、憑證。有疑義但不確定是缺陷 → 分類寫「需求待釐清」。
5. 用 Edit 在本單最後一行（Reply 標題行，括號註明判定寫在此行之後）之後寫判定（old_string＝Read 本單取得的最後一行，逐字複製；全檔只有它是完整的標題行）。格式：「**Head：** <PR head 40 位>」下一行「**Review：** PASS」或「**Review：** FAIL」（全單各一行、不放在 ``` 區塊或 > 引用內）；FAIL 時每個有問題的任務一行「- <TaskID>｜實作缺陷｜<理由>」或「- <TaskID>｜需求待釐清｜<理由>」（沒問題的任務不列，摘要寫成一般段落、不用清單符號）。Head 照抄 `59dfa5aa0af8b2e3d08e81178db765dad546b8ff`（40 位，不可縮短）。要改判定就 Edit 原有的兩行，不要再加一組。
6. Read /home/ubuntu/Workspace/oh-my-moda/handoff/PR-780-review.md（offset 用最後 20 行）確認判定格式正確。完成後本輪結束：不 prompt 任何人；推進器讀到判定會自動處理並關本 tab。

## Reply（review 判定寫在此行之後）

**Head：** 59dfa5aa0af8b2e3d08e81178db765dad546b8ff
**Review：** PASS

摘要：已讀完整份 diff，並對照 worktree 內的 `worktree_access.rs`、`repo.rs`、`state.rs`、`location.rs`、`tool_permission.rs`、`file_gate.rs`、`pre_tool_hook.rs`。只做靜態審查，沒有執行測試；編譯與測試結果以 CI 為準。

FR-189-22：目前目錄所在的 linked worktree 與會話狀態相同時才算進入的會話，並以 `state::verify` 驗證，驗證不過就拒絕。手動進入，以及恢復後仍在主工作樹的會話，維持只擋其他 linked worktree。

FR-189-23：Write、Edit 在權限判定（規則、模式、scratchpad 豁免）之前拒絕，因此 `--add-dir`、允許規則、acceptEdits、bypassPermissions 都不能放行，也不會出現詢問；執行前的重驗保留。路徑沿用 `location::destination` 展開。訊息寫出目前的 worktree 與對應檔案。

Bash：`write_denial` 對 Bash 不採用進入狀態，寫入主工作樹的結果與檢查順序不變，符合第 1 批的範圍。

主工作樹的位置：一般庫、bare、`.git` 設為 bare、submodule、`--separate-git-dir` 都有處理與測試。`--separate-git-dir` 的庫從另一個 linked worktree 進入時只保護 git 目錄，這項限制已寫入 docs/usage.md，不列為缺陷。

測試涵蓋 AC-189-26、27 與派工單 L1～L7，範圍 8、10、12 也有對應測試。`d248_support/mod.rs` 的一行是補上 `Out` 的必要欄位，屬編譯修正。沒有發現無關改動、憑證或 scripts／hooks 改動。
