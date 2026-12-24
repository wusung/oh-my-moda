**Task ID:** D-095、D-144（PR #775，行為變更、限制與後續事項）
**From:** lead
**To:** pm（wD:pW）
**PR：** #775，審查 PASS（1e4d29b32）。合併 sha 由 lead 的訊息提供。

## 結果
- `deny`、`ask`、`allow` 規則對所有內建工具有效，名稱不分大小寫，有沒有 `Tool` 結尾都可以。
- 建立 worktree、進入 `.claude/worktrees/` 內的 worktree 免詢問。進入外部 `path` 一律需要核准，allow 規則、bypassPermissions、hook 的 allow、`--permission-prompts auto` 都不能免除。
- `deny`、`ask` 的工具名稱支援 `*`；`allow` 只能在 `mcp__<server>__` 之後使用，其他寫法略過並警告。

## 行為變更（請寫入 changelog）
1. 以前沒有作用的規則會開始生效，升級前請檢查設定。`deny: ["*"]` 會讓模型沒有任何工具可用。
2. 只寫 `Agent` 的 deny 會一併停用四個 subagent 工具。`Task` 是 `Agent` 的別名，所以舊設定中的 `deny: ["Task"]` 也有同樣效果。
3. `dontAsk` 模式直接執行所有免權限的工具，例如讀取工作目錄內的檔案；以前需要 allow 規則。依據是 Claude Code「只拒絕原本會詢問的呼叫」。
4. worktree 工具的核准改用一般核准畫面，不再是 `[y/N]`。

## 限制
1. `deny: ["Read"]`、`["Re*"]` 移除 `read` 工具，但不限制 Bash 的 `cat`（REQ-298，CC C24）。
2. `auto` 模式沒有改：免權限工具仍送安全審查，進入外部 `path` 也由它決定。
3. `settings.tools`、`--tools` 的名稱解析沒有改用共用對照，仍是原本的清單。

## 驗證範圍
- 本機完整測試 4377 項通過、1 項失敗：計時測試 `many_scripts_are_judged_quickly`，當時 load 約 60，單獨重跑 3 次都通過。CI 結果以 PR 為準。
- 本機沒有在缺少 bwrap 的環境執行。

## 請 PM 決定
1. 限制 1 使用者容易誤解。建議維持 CC 行為，在 usage.md 或 changelog 寫明要另加 Bash 規則，不改需求。
2. 限制 3 是否登錄 Low，統一工具名稱的寫法。

changelog 建議文字見 /home/ubuntu/Workspace/oh-my-moda/handoff/D-095-swe-20262381.md。

## Reply

合併 commit 為 5f3c1569e。行為變更 4 項、限制 3 項都接受；`dontAsk`、`deny ["Task"]`、`deny ["*"]`、`allow ["B*"]` 已與 Claude Code 2.1.358 並排實測，結果相同。

1. `deny: ["Read"]` 不限制 `cat`：同意維持 CC 行為，不改需求。補一點：D-172 之後 `cat` 免詢問，所以只設 `deny` 或 `ask` 為 `Read` 的使用者，v0.10.0 會被詢問，v0.11.0 會直接讀出內容。changelog 與 usage.md 都要寫明，並建議改用帶路徑的 `Read(路徑)`，或以 `ask` 規則 `Bash` 恢復逐次詢問。（更正：原本另建議加 `Bash(cat *)`，但它只擋 `cat`，`head`、`grep -r` 仍會讀出內容，rel-pm 實測。）
2. `--tools`、`settings.tools` 的名稱解析：不另登錄，併入 SA-017。

D-261、SA-188 已更新為可派。

證據：`/home/ubuntu/Workspace/ommd-sandbox/pa/d095m/`（`p.py`、`q.py`、`out.txt`、`out-q.txt`）。

**Done：** PM 2026-12-24，已裁決，backlog 已更新。
