**Task ID:** PR-627-review
**From:** 推進器（review-start.sh，自動）
**To:** review（非常駐 tab）
**Background:** 任務 SA-311 的 PR #627（swe 分支 `SA-311-swe-20262233`）等 review（作者、審查者、合併者分開：你只審，合併由 platform 經腳本或使用者執行）。CI 的 build／test／lint 與 merge-guard 由腳本另外判定。你的判定決定是否合入 main：PASS → platform 以腳本用 merge commit 合併（碰資源類／策略面則改由使用者在 GitHub 合併）；FAIL → 退回該任務在原分支修正後重推。
**PR head：** c3b386ea45bf8823046235bb229a03ff531fbc69
**Scope:** 只審查、只讀。你只有 Read／Grep／Glob 與 Edit（權限只允許 Edit 本單；其他工具與寫入一律被拒、不會詢問）；唯一可寫的是本單最後的 Reply 區。審查資料都在 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-627/。review tab 不需回報 AGENTS.md hash（非常駐工具角色）。

## 本批任務
| Task ID | 合併單（含驗收條件） | 任務完整 diff（依序讀完） | 新增／刪除行 |
|---|---|---|---|
| SA-311 | /home/ubuntu/Workspace/oh-my-moda/handoff/SA-311-merge-platform.md | /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-627/PR.diff | 835／27 |

**Steps:**（每步用真的 tool 呼叫；不載入其他 skill）
1. Read /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-627/checks.md 與 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-627/files.txt：記下自動檢查列出的項目與改了哪些檔。
2. Read 上表的 PR 紀錄（swe 寫的說明與驗收條件、REQ 編號）；有 REQ 編號就用 Grep（pattern `REQ-<編號>`，path /home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/requirements/sa，files_with_matches）找到檔案後 Read 其功能描述與驗收條件。
3. Read 上表列出的 diff 檔，全部讀完（檔案長就用 offset 分段讀到結尾）。
4. 核對：改動是否符合驗收條件與 REQ；有無明顯正確性 bug（邏輯錯、panic／unwrap 於使用者輸入、錯誤被吞掉）、刪掉既有行為、與任務無關的改動、改 scripts／hooks、備份暫存檔、巢狀重複目錄、crates/ 外不會編譯的 .rs、憑證。有疑義但不確定是缺陷 → 分類寫「需求待釐清」。
5. 用 Edit 在本單最後一行（Reply 標題行，括號註明判定寫在此行之後）之後寫判定（old_string＝Read 本單取得的最後一行，逐字複製；全檔只有它是完整的標題行）。格式：「**Head：** <PR head 40 位>」下一行「**Review：** PASS」或「**Review：** FAIL」（全單各一行、不放在 ``` 區塊或 > 引用內）；FAIL 時每個有問題的任務一行「- <TaskID>｜實作缺陷｜<理由>」或「- <TaskID>｜需求待釐清｜<理由>」（沒問題的任務不列，摘要寫成一般段落、不用清單符號）。Head 照抄 `c3b386ea45bf8823046235bb229a03ff531fbc69`（40 位，不可縮短）。要改判定就 Edit 原有的兩行，不要再加一組。
6. Read /home/ubuntu/Workspace/oh-my-moda/handoff/PR-627-review.md（offset 用最後 20 行）確認判定格式正確。完成後本輪結束：不 prompt 任何人；推進器讀到判定會自動處理並關本 tab。

## Reply（review 判定寫在此行之後）

**Head：** c3b386ea45bf8823046235bb229a03ff531fbc69
**Review：** PASS

摘要（靜態審查，未執行測試；測試數字以 CI 為準）：diff 全文讀完，並對照 worktree 內 `hook.rs`、`layer_merge.rs`、`settings.rs`、`loop_.rs`、`pre_tool_hook.rs`，符合 FR-145-01～09 與 lead 裁決 1～10，AC-145-01～09 都有對應的自動測試。

非法值在逐檔解析時移除該 hook；PreToolUse 且同檔有 `permissions` 時，失敗清單含 `permissions：…`，`from_obj` 因此標記 fail-closed，`merge_paths` 也移除該檔規則，同檔 deny 不會變成放行。managed 層與 `/permissions` 檢視走同一個 `from_obj`，行為一致。警告只寫型別，不回顯設定值。

阻擋訊息第一行符合 FR-145-05，逾時以 `HookOutcome::TimedOut` 變體判斷，不比對字串。exit 2 與 JSON deny 的 `Hook denied tool` 前綴不變；Stop、Interrupt 逾時的警告文字與原本相同。

改動範圍：`docs/usage.md`、`docs/notes/swe/SA-311.md` 與任務相關；沒有改 scripts／hooks，沒有備份檔或憑證。

非阻擋備註：`command` 為空字串的 hook 沿用既有行為（印警告後視為成功），設 `"block"` 也不阻擋；REQ-145 未規範此情況。AC-145-10 與防護 hook 遷移（FR-145-10）不在本 PR，須在 v0.11.0 出版前完成。
