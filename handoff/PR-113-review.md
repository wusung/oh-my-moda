**Task ID:** PR-113-review
**From:** 推進器（review-start.sh，自動）
**To:** review（非常駐 tab）
**Background:** 任務 SA-213 的 PR #113（swe 分支 `SA-213-swe-20261307`）等 review（作者、審查者、合併者分開：你只審，合併由 platform 經腳本或使用者執行）。CI 的 build／test／lint 與 merge-guard 由腳本另外判定。你的判定決定是否合入 main：PASS → platform 以腳本用 merge commit 合併（碰資源類／策略面則改由使用者在 GitHub 合併）；FAIL → 退回該任務在原分支修正後重推。
**PR head：** dcd7011ae7116558749f212b15180d372f12b0d3
**Scope:** 只審查、只讀。你只有 Read／Grep／Glob／Edit／Write；唯一可寫的是本單最後的 Reply 區。審查資料都在 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-113/。review tab 不需回報 AGENTS.md hash（非常駐工具角色）。

## 本批任務
| Task ID | 合併單（含驗收條件） | 任務完整 diff（依序讀完） | 新增／刪除行 |
|---|---|---|---|
| SA-213 | /home/ubuntu/Workspace/oh-my-moda/handoff/SA-213-merge-platform.md | /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-113/PR.diff | 349／1 |

**Steps:**（每步用真的 tool 呼叫；不載入其他 skill）
1. Read /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-113/checks.md 與 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-113/files.txt：記下自動檢查列出的項目與改了哪些檔。
2. Read 上表的 PR 紀錄（swe 寫的說明與驗收條件、REQ 編號）；有 REQ 編號就用 Grep（pattern `REQ-<編號>`，path /home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/requirements/sa，files_with_matches）找到檔案後 Read 其功能描述與驗收條件。
3. Read 上表列出的 diff 檔，全部讀完（檔案長就用 offset 分段讀到結尾）。
4. 核對：改動是否符合驗收條件與 REQ；有無明顯正確性 bug（邏輯錯、panic／unwrap 於使用者輸入、錯誤被吞掉）、刪掉既有行為、與任務無關的改動、改 scripts／hooks、備份暫存檔、巢狀重複目錄、crates/ 外不會編譯的 .rs、憑證。有疑義但不確定是缺陷 → 分類寫「需求待釐清」。
5. 用 Edit 在本單最後一行（Reply 標題行，括號註明判定寫在此行之後）之後寫判定（old_string＝Read 本單取得的最後一行，逐字複製；全檔只有它是完整的標題行）。格式：「**Head：** <PR head 40 位>」下一行「**Review：** PASS」或「**Review：** FAIL」（全單各一行、不放在 ``` 區塊或 > 引用內）；FAIL 時每個有問題的任務一行「- <TaskID>｜實作缺陷｜<理由>」或「- <TaskID>｜需求待釐清｜<理由>」（沒問題的任務不列，摘要寫成一般段落、不用清單符號）。Head 照抄 `dcd7011ae7116558749f212b15180d372f12b0d3`（40 位，不可縮短）。要改判定就 Edit 原有的兩行，不要再加一組。
6. Read /home/ubuntu/Workspace/oh-my-moda/handoff/PR-113-review.md（offset 用最後 20 行）確認判定格式正確。完成後本輪結束：不 prompt 任何人；推進器讀到判定會自動處理並關本 tab。

## Reply（review 判定寫在此行之後）

**Head：** dcd7011ae7116558749f212b15180d372f12b0d3
**Review：** FAIL

- SA-213｜實作缺陷｜ExitWorktreeTool 移除 worktree 前未檢查未提交的變更，也未詢問使用者是否繼續，直接執行 `git worktree remove`（髒樹會失敗、無確認提示）；違反 FR-189-05 與 AC-189-05（應先提示「工作樹內有未提交變更，是否仍要移除？[y/N]」，使用者輸入 y 才移除，n 則保持不變）。
- SA-213｜實作缺陷｜`worktree.baseRef` 設定未讀取：`resolve_base_ref()` 永遠使用 `git branch --show-current`（失敗則退回 main），未從設定讀取 fresh/head；違反 FR-189-07 與 AC-189-06。
- SA-213｜實作缺陷｜`EnterWorktreeTool` 的 `path` 指向 `.claude/worktrees/` 外部時，未實作額外權限批准機制，僅驗證是否為有效 worktree；違反 FR-189-03 與 AC-189-04（外部有效 worktree 應被擋下，除非顯式允許）。
- SA-213｜實作缺陷｜TUI 呈現（● EnterWorktreeTool(<name|path>) / ● ExitWorktreeTool，⎿ 縮排結果＋… +N lines）未實作，diff 未觸及 TUI；違反 FR-189-11 與 AC-189-01／AC-189-02。
- SA-213｜實作缺陷｜worktree 內部存取隔離、`.worktreeinclude` 安全名單、`permissions.blockWritesOutsideWorkingDirectories`、風險 worktree 移除額外權限均未實作（僅將 enterworktree/exitreeworktree 加入 KNOWN_TOOLS）；違反 FR-189-04/06/08/09/10 與 AC-189-03/07/08。

代碼品質方面未發現明顯正確性缺陷：無使用者輸入觸發的 panic/unwrap、無靜默吞錯、無刪除既有行為、無與任務無關的改動、未碰觸 scripts／hooks／.claude／.github／AGENTS.md、無備份暫存檔、無巢狀重複目錄、無 crates/ 外的 .rs、無憑證（與自動檢查 checks.md 一致）；KNOWN_TOOLS 已正確註冊 enterworktree、exitreeworktree，工具亦已註冊於 get_ommd_default_tools 與 get_tools_by_names。不過 PR 摘要與 commit 訊息宣稱「依 REQ-189 FR-189-01~15 實作」，實際上多項驗收條件（移除前確認、baseRef 設定、TUI 渲染、權限強制、.worktreeinclude）在本 diff 中缺項；建議 Lead 裁決：縮減本 PR 為「EnterWorktree／ExitWorktree 工具註冊基礎」（並修正摘要，將缺項排入後續里程碑），或補齊上列缺項後重提。判定 FAIL，退回 SA-213-swe-20261307 分支修正後重推。
