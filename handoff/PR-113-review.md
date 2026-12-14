**Task ID:** PR-113-review
**From:** 推進器（review-start.sh，自動）
**To:** review（非常駐 tab）
**Background:** 任務 SA-213 的 PR #113（swe 分支 `SA-213-swe-20261307`）等 review（作者、審查者、合併者分開：你只審，合併由 platform 經腳本或使用者執行）。CI 的 build／test／lint 與 merge-guard 由腳本另外判定。你的判定決定是否合入 main：PASS → platform 以腳本用 merge commit 合併（碰資源類／策略面則改由使用者在 GitHub 合併）；FAIL → 退回該任務在原分支修正後重推。
**PR head：** 6ab5ab58140e81724bb5cf0fea57904b131c547f
**Scope:** 只審查、只讀。你只有 Read／Grep／Glob／Edit／Write；唯一可寫的是本單最後的 Reply 區。審查資料都在 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-113/。review tab 不需回報 AGENTS.md hash（非常駐工具角色）。

## 本批任務
| Task ID | 合併單（含驗收條件） | 任務完整 diff（依序讀完） | 新增／刪除行 |
|---|---|---|---|
| SA-213 | /home/ubuntu/Workspace/oh-my-moda/handoff/SA-213-merge-platform.md | /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-113/PR.diff | 724／5 |

**Steps:**（每步用真的 tool 呼叫；不載入其他 skill）
1. Read /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-113/checks.md 與 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-113/files.txt：記下自動檢查列出的項目與改了哪些檔。
2. Read 上表的 PR 紀錄（swe 寫的說明與驗收條件、REQ 編號）；有 REQ 編號就用 Grep（pattern `REQ-<編號>`，path /home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/requirements/sa，files_with_matches）找到檔案後 Read 其功能描述與驗收條件。
3. Read 上表列出的 diff 檔，全部讀完（檔案長就用 offset 分段讀到結尾）。
4. 核對：改動是否符合驗收條件與 REQ；有無明顯正確性 bug（邏輯錯、panic／unwrap 於使用者輸入、錯誤被吞掉）、刪掉既有行為、與任務無關的改動、改 scripts／hooks、備份暫存檔、巢狀重複目錄、crates/ 外不會編譯的 .rs、憑證。有疑義但不確定是缺陷 → 分類寫「需求待釐清」。
5. 用 Edit 在本單最後一行（Reply 標題行，括號註明判定寫在此行之後）之後寫判定（old_string＝Read 本單取得的最後一行，逐字複製；全檔只有它是完整的標題行）。格式：「**Head：** <PR head 40 位>」下一行「**Review：** PASS」或「**Review：** FAIL」（全單各一行、不放在 ``` 區塊或 > 引用內）；FAIL 時每個有問題的任務一行「- <TaskID>｜實作缺陷｜<理由>」或「- <TaskID>｜需求待釐清｜<理由>」（沒問題的任務不列，摘要寫成一般段落、不用清單符號）。Head 照抄 `6ab5ab58140e81724bb5cf0fea57904b131c547f`（40 位，不可縮短）。要改判定就 Edit 原有的兩行，不要再加一組。
6. Read /home/ubuntu/Workspace/oh-my-moda/handoff/PR-113-review.md（offset 用最後 20 行）確認判定格式正確。完成後本輪結束：不 prompt 任何人；推進器讀到判定會自動處理並關本 tab。

## Reply（review 判定寫在此行之後）

**Head：** 6ab5ab58140e81724bb5cf0fea57904b131c547f
**Review：** FAIL
- SA-213｜實作缺陷｜`resolve_base_ref()` 將 `worktree.baseRef`（"fresh"/"head"）原樣當作 `git worktree add -b <branch> <path> <base>` 的修訂本引數，未解析為主分支最新提交或目前 HEAD；預設值即為 "fresh"，`git` 會將其視為無效修訂本而失敗，EnterWorktreeTool({name}) 在預設設定下無法建立 worktree，AC-189-06 與 FR-189-02 無法滿足。
- SA-213｜實作缺陷｜`EnterWorktreeTool` 從不將處理序工作目錄切換至目標工作樹，`ExitWorktreeTool` 亦不還原原始目錄（兩者皆無 `set_current_dir`）；進入/退出後後續 Read/Write/Edit/Bash 仍在原目錄執行，違反 FR-189-03 與 AC-189-02，且 loop_.rs 隔離檢查以 state 內的 worktree 根為唯一允許根，導致進入工作樹後反而無法存取原目錄檔案。
- SA-213｜實作缺陷｜`worktree_access::tool_main_path` 不包含 "bash"，`is_write_tool` 不將 bash 列為寫入操作；FR-189-04/09 明確將 Bash 列入 worktree 隔離對象，且 `blockWritesOutsideWorkingDirectories=true` 對 bash 寫入不生效，與規格不符。

其餘驗收項目已依 REQ-189 實作：KNOWN_TOOLS 註冊 enterworktree/exitreeworktree、`worktree.baseRef` 與 `permissions.block_writes_outside_working_directories` 設定欄位、兩工具註冊與 TUI 呈現（display_name/tool_summary）、移除前未提交變更確認（非互動預設拒絕）、`.worktreeinclude` 讀取與安全名單、loop_.rs 存取隔離中介層，並補上單元測試。另一處建議：`ExitWorktreeTool` 以 `git worktree remove`（未加 `--force`）移除，使用者確認移除含未追蹤檔案的 worktree 時，git 仍可能拒絕，建議併入修正。上述缺陷屬實作層級，修正後重推即可重審。
