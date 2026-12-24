**Task ID:** D-172
**PR:** #761 https://github.com/wusung/oh-my-moda/pull/761
**分支：** D-172-swe-20262374
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/D-172-swe-20262374
**Head：** 4ad37cb8f3b2c355146e8e0b13fe37de664e3c70
**標題：** D-172: 唯讀的 Bash 命令免詢問
**開立：** task_pr.py 2026-12-24 11:14:52（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
`ls`、`cat a.txt`、`grep -rn x .`、`ls | wc -l` 這類只讀取工作目錄的 Bash 命令不再詢問，`-p` 也能執行（REQ-304 A 階段）。`git` 命令不在本次範圍（SA-333），仍會詢問。

**行為**
- 判定採白名單：命令、選項、語法、路徑與命令的實際位置都確定唯讀才放行，其餘照原流程詢問。這項判定不是安全邊界。
- 順序：deny → ask → hook 的 ask → 唯讀放行 → 其他規則。`auto` 模式不送分類器；設定檔損毀時仍會詢問或拒絕。
- 設有 `Read(路徑)` 的 deny 或 ask 規則時，`grep -r`、`rg`、`cat *.txt` 等只要可能讀到規則涵蓋的檔案就會詢問（FR-304-19）。這是刻意比 Claude Code 嚴格。

**審查重點**
- `oh-my-moda-config/src/permission/readonly/`：判定本體。`commands.rs` 是命令與選項清單，`syntax.rs` 是接受的語法。
- `permission.rs` 的 `decide_with_hook`：優先序。
- `permission_rules/bash/allow.rs`：與 allow 規則混用時（`ls && touch z`）的逐段判定。

**測試**
- 合併 main 後的完整測試：3788 通過、1 失敗。失敗的是 `oh-my-moda-model` 的 `ac24_tls_certificate_failure_is_not_retried`，本 PR 沒有改這個 crate；單獨重跑 6 次都通過，原因未查。
- 隨機測試在 bwrap 沙箱內，以 dash 與 `bash --posix` 實際執行判定為唯讀的命令，沒有檔案變動；長時間執行涵蓋 12,000 個命令。故意放行 `sort -o` 時測試會失敗。預設的隨機測試在高負載機器上約需 95 秒。
- 六個既有測試檔原本依賴 `ls`、`echo` 會詢問，改用 `touch`、`mkdir`，斷言沒有放寬。

🤖 Generated with [Claude Code](https://claude.com/claude-code)
