**Task ID:** D-079
**PR:** #550 https://github.com/wusung/oh-my-moda/pull/550
**分支：** D-079-swe-20262095
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/D-079-swe-20262095
**Head：** 128790c2fb021955f27484289cf106cb95b8754d
**標題：** D-079: MCP user scope 儲存位置對齊 Claude Code
**開立：** task_pr.py 2026-12-21 05:46:58（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
D-079 MCP user scope 儲存位置對齊 Claude Code

Task ID: D-079
分支: D-079-swe-20262095
worktree: /home/ubuntu/Workspace/oh-my-moda-wt/D-079-swe-20262095/oh-my-moda
派工單: handoff/D-079-swe-20262095.md

git log main..HEAD:
128790c2f D-079: MCP user scope 讀寫改為 ~/.claude.json 頂層 mcpServers，對齊 Claude Code

改了哪些檔與原因:
- crates/oh-my-moda-cli/src/commands/mcp/config.rs: user scope 路徑由 ~/.claude/mcp.json 改為 ~/.claude.json 頂層 mcpServers；load_user_scope 做新位置為主＋舊檔相容讀取（同名新位置優先，舊檔有項目時每行程 stderr deprecation 僅一次）；save_config 改為讀→改 mcpServers→同目錄暫存檔＋rename 原子寫回，保留其他鍵與原檔權限，不存在則僅建立 mcpServers 物件；新增 load_user_new_only（寫入不碰舊檔，不自動遷移）、prepare_add（重複檢查用可見集合）、remove_from_old_user_config（remove 時一併清舊檔同名）。
- crates/oh-my-moda-cli/src/commands/mcp/add.rs: 寫入只碰新位置，重複檢查以含舊檔可見集合為準。
- crates/oh-my-moda-cli/src/commands/mcp/remove.rs: -s user 時同名亦從舊檔 ~/.claude/mcp.json 移除。
- crates/oh-my-moda-cli/src/commands/mcp/mod.rs: --Scope 增加 -s 短旗標（讓 deprecation 提示的 ommd mcp add -s user 可執行）。
- crates/oh-my-moda-cli/src/commands/mcp/session_load.rs: D-052 session 載入文件說明同步（實作經 load_scope 自動讀新位置）。

驗收條件:
- user scope 寫入（add/remove -s user）只寫 ~/.claude.json 頂層 mcpServers，保留檔內其他所有鍵與未知欄位；檔不存在時建立只含 mcpServers 的物件；暫存檔＋rename 原子寫回，權限沿用原檔。
- 讀取以 ~/.claude.json 為主，舊檔 ~/.claude/mcp.json 保留 v0.10.x 一版讀取，同名新位置優先，舊檔有項目時每行程 stderr 印一次 deprecation（指出舊檔路徑與 ommd mcp add -s user 重新加入），mcp list 以 scope 欄位標示來源。
- 不自動遷移；remove -s user 同名同時存在舊檔時一併移除。
- 以假 HOME 驗證：保留其他鍵、同名優先、deprecation 只印一次、D-052 session 載入讀新位置。
- cargo check --workspace --tests 與 cargo test --workspace --no-fail-fast 通過（非 D-079 相關既有紅燈除外：oh-my-moda-config auth 與 cli auth_status/d018 為預先存在失敗，與 D-079 無關）。

Co-Authored-By: Claude Code <noreply@anthropic.com>

**已合入：** PR #550 4a3562b60f7aa466f1a7b89dd08d1051d11e99ca（pr_merge.py）
