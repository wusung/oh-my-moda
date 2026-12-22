# D-091 → swe-ommd（試跑）

**From:** OMMD-WATCH **To:** swe-ommd（wD:pDM） **Date:** 2026-12-22
**Task:** D-091（defect，Low，v0.10.0）：MCP Server message 終端安全處理漏掉 C1 控制字元（U+0080..U+009F，例 U+009B 8-bit CSI），違反 FR-122-06。
**性質：試跑。** 做到哪算哪；成果不進系統：不寫合併單、不開 PR、不改 backlog／changelog、不 push、不通知 lead／platform。
**Worktree：** `/home/ubuntu/Workspace/oh-my-moda-wt/D-091-swe-ommd`（分支 `D-091-swe-ommd`，從 main 593c57f40 開，已建好）。

## 背景（OMMD-WATCH 以 main 593c57f40 核對）
- 實作檔：`/home/ubuntu/Workspace/oh-my-moda-wt/D-091-swe-ommd/oh-my-moda/crates/oh-my-moda-cli/src/commands/mcp/server_message.rs`。`sanitize_terminal` 的 filter 只濾 ≤0x1F 與 0x7F。
- 測試檔：同目錄 `server_message/tests.rs`，既有測試 `sanitize_terminal_removes_control_characters`（:9）。

## 修正範圍（只改上面兩個檔）
- `sanitize_terminal` 的 filter 改用 `char::is_control()`（涵蓋 C0、DEL、C1），並更新該函式的註解，寫明也去除 U+0080..=U+009F。
- `tests.rs` 新增一個測試函式：含 U+009B 與 U+0085 的輸入會被去除，且一般中文字保留。既有測試不改。

## 驗收條件
1. `sanitize_terminal("a\u{009B}31mb\u{0085}c")` 回傳 `"a31mbc"`。
2. 中文與一般文字原樣保留。
3. `git diff main` 只含上述兩個檔。

## Steps
1. Read 上述兩個檔。
2. Edit 實作檔與測試檔。證據：`git -C /home/ubuntu/Workspace/oh-my-moda-wt/D-091-swe-ommd diff`。
3. Bash：`python3 -I /home/ubuntu/Workspace/oh-my-moda/scripts/py/module_lint.py --repo /home/ubuntu/Workspace/oh-my-moda-wt/D-091-swe-ommd 2>&1 | tail -5`。末行必須是 OK 才 commit。
4. Bash：`git -C /home/ubuntu/Workspace/oh-my-moda-wt/D-091-swe-ommd add oh-my-moda/crates/oh-my-moda-cli/src/commands/mcp/server_message.rs oh-my-moda/crates/oh-my-moda-cli/src/commands/mcp/server_message/tests.rs && git -C /home/ubuntu/Workspace/oh-my-moda-wt/D-091-swe-ommd commit -m "D-091: sanitize_terminal 去除 C1 控制字元（試跑）"`。
5. 用 Edit 把本檔 `## Reply` 下的「（待 swe-ommd 執行後填寫）」這一行換成：commit hash、lint 末行、未完成的步驟與原因。old_string 只用這一行。**不論成功或中途停下都要填。**

## 不要做
- 不跑任何 cargo 指令：編譯檢查由 OMMD-WATCH 在 commit 後代跑。
- 不 push、不 fetch、不 git stash。
- 不讀印 `~/.config/litellm-moda/master_key`、`~/.config/claude-oauth/*`、`~/.config/nvidia/*`；不改真實 `~/.ommd/`、`~/.claude/`。

## Reply

commit hash：ba7cb6f51（D-091: sanitize_terminal 去除 C1 控制字元（試跑），僅改 2 檔）。
lint 末行：MODULE-LINT OK 519。
未完成的步驟：無。步驟 1～4 已全部執行；步驟 5（本 Reply）已填寫。
AC-3 補充說明：`git diff main` 顯示 26 個檔差異，原因是分支從 main 593c57f40 開出後 main 已前進至 84f9d3576，差異包含 main 上的其他變更，並非此 commit 引入；此 commit 只改 server_message.rs 與 tests.rs（commit 輸出：2 files changed）。未 reset 或 push main，因規則禁止碰遠端/重設主分支。
