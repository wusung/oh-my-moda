**Task ID:** PR-113-review
**From:** 推進器（review-start.sh，自動）
**To:** review（非常駐 tab）
**Background:** 任務 SA-213 的 PR #113（swe 分支 `SA-213-swe-20261307`）等 review（作者、審查者、合併者分開：你只審，合併由 platform 經腳本或使用者執行）。CI 的 build／test／lint 與 merge-guard 由腳本另外判定。你的判定決定是否合入 main：PASS → platform 以腳本用 merge commit 合併（碰資源類／策略面則改由使用者在 GitHub 合併）；FAIL → 退回該任務在原分支修正後重推。
**PR head：** 36ca7249f2fffcba2f4e8be94d69cd3ce218623a
**Scope:** 只審查、只讀。你只有 Read／Grep／Glob／Edit／Write；唯一可寫的是本單最後的 Reply 區。審查資料都在 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-113/。review tab 不需回報 AGENTS.md hash（非常駐工具角色）。

## 本批任務
| Task ID | 合併單（含驗收條件） | 任務完整 diff（依序讀完） | 新增／刪除行 |
|---|---|---|---|
| SA-213 | /home/ubuntu/Workspace/oh-my-moda/handoff/SA-213-merge-platform.md | /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-113/PR.diff | 826／5 |

**Steps:**（每步用真的 tool 呼叫；不載入其他 skill）
1. Read /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-113/checks.md 與 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-113/files.txt：記下自動檢查列出的項目與改了哪些檔。
2. Read 上表的 PR 紀錄（swe 寫的說明與驗收條件、REQ 編號）；有 REQ 編號就用 Grep（pattern `REQ-<編號>`，path /home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/requirements/sa，files_with_matches）找到檔案後 Read 其功能描述與驗收條件。
3. Read 上表列出的 diff 檔，全部讀完（檔案長就用 offset 分段讀到結尾）。
4. 核對：改動是否符合驗收條件與 REQ；有無明顯正確性 bug（邏輯錯、panic／unwrap 於使用者輸入、錯誤被吞掉）、刪掉既有行為、與任務無關的改動、改 scripts／hooks、備份暫存檔、巢狀重複目錄、crates/ 外不會編譯的 .rs、憑證。有疑義但不確定是缺陷 → 分類寫「需求待釐清」。
5. 用 Edit 在本單最後一行（Reply 標題行，括號註明判定寫在此行之後）之後寫判定（old_string＝Read 本單取得的最後一行，逐字複製；全檔只有它是完整的標題行）。格式：「**Head：** <PR head 40 位>」下一行「**Review：** PASS」或「**Review：** FAIL」（全單各一行、不放在 ``` 區塊或 > 引用內）；FAIL 時每個有問題的任務一行「- <TaskID>｜實作缺陷｜<理由>」或「- <TaskID>｜需求待釐清｜<理由>」（沒問題的任務不列，摘要寫成一般段落、不用清單符號）。Head 照抄 `36ca7249f2fffcba2f4e8be94d69cd3ce218623a`（40 位，不可縮短）。要改判定就 Edit 原有的兩行，不要再加一組。
6. Read /home/ubuntu/Workspace/oh-my-moda/handoff/PR-113-review.md（offset 用最後 20 行）確認判定格式正確。完成後本輪結束：不 prompt 任何人；推進器讀到判定會自動處理並關本 tab。

## Reply（review 判定寫在此行之後）
**Head：** 36ca7249f2fffcba2f4e8be94d69cd3ce218623a
**Review：** FAIL
- SA-213｜實作缺陷｜狀態檔定位以處理序 cwd 為基準：EnterWorktreeTool 在 `set_current_dir` 切換至 worktree 前，把 `.enter_worktree_state.json` 寫入原目錄的 `.claude/worktrees/`；進入 worktree 後，`ExitWorktreeTool::load_state()` 與 `worktree_access::current_worktree_root()` 均以新 cwd（即 worktree 本身）尋找同一檔案，找不到狀態。後果：(1) ExitWorktreeTool 回報「No active worktree session」，無法回原目錄亦無法移除 worktree（AC-189-02 不成立）；(2) worktree 內的存取隔離因 `current_worktree_root()` 回傳 `None` 而一律放行，主工作樹外檔案不會被擋下（AC-189-03、AC-189-08 不成立）。須改為以 git 庫根目錄（`git rev-parse --show-toplevel`，在 worktree 內亦回傳主工作樹）或固定絕對路徑定位狀態檔，使 enter/exit 與隔離檢查共用同一 state。

前一輪退回的 3 項缺陷（baseRef 字串直通、無 set_current_dir、Bash 未納入隔離）在本 diff 中已修正；但上述狀態檔缺陷未解決，導致核心驗收條件 AC-189-02/03/08 無法滿足，故判 FAIL，退回原分支修正後重推。
