**Task ID:** D-219
**PR:** #727 https://github.com/wusung/oh-my-moda/pull/727
**分支：** D-219-swe-20262336
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/D-219-swe-20262336
**Head：** 61f6c6f5a466b670b5c8c14727a015719bc7445e
**標題：** D-219: Bash 權限規則改為逐段比對
**開立：** task_pr.py 2026-12-23 19:55:24（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
allow 規則 `Bash(git status *)` 以前會放行 `git status -s && <任何命令>`，deny `Bash(touch *)` 也擋不住 `echo x && touch f`。本 PR 改為把命令拆成一段一段比對（REQ-153 FR-153-27～32）。

**行為**
- `allow`：每一段都要有規則才放行；看不懂的寫法、命令替換、子 shell、變數一律不放行。寫入的重新導向另需 `Edit` 規則，acceptEdits 的工作目錄內除外。
- `deny`、`ask`：任一段符合就生效，所有模式都一樣；整串命令仍另外比對，原本擋得住的不會變鬆。
- 無法解析而設定中有帶範圍的 Bash deny、ask 時詢問，`-p` 拒絕。
- 超過 10,000 字元只影響 allow，deny、ask 照常比對。
- PreToolUse hook 改寫命令後，以改寫後的命令判定。核准工具（`--permission-prompt-tool`）以 `updatedInput` 改寫的 Bash 命令照它的決定執行，不重驗 deny（照 CC 2.1.357，PM 裁決 D-222）；第一版加入的重驗已移除。檔案工具仍重驗。

**行為變更：** 以前 allow 規則只看命令開頭；現在任何一段沒有規則就會詢問，`-p` 會拒絕。含 `*` 與分隔符號的 allow 規則不再生效，啟動時警告並列出建議寫法。改寫方式見 `docs/usage.md`。

**審查重點**
- `permission_rules/bash/allow.rs`（白名單）與 `restrict.rs`（盡量多比對）是兩個獨立的函式，前綴清單也各自列出。
- `sh` 可能是 dash 或 bash；兩者解讀不同的寫法，allow 不放行，deny、ask 兩種都比對。
- `rule_decision.rs`：先逐段判定，再套用 #721 的檔案規則。

**測試**
- 併入 #721 後 `cargo test --workspace`：3591 passed、0 failed。之後只補了測試環境變數，重跑受影響的 11 個測試檔，128 passed、0 failed。
- 移除重驗後重跑 `cargo check --workspace --tests`、agent crate（844 passed）與 d219、d196、d183、sa043、sa321 測試（100 passed），0 failed。
- 修正前的端對端測試 17 項中 16 項失敗。
- 固定種子 8,000 個隨機命令：deny、ask 沒有變鬆；allow 放行的每個程式都有規則或屬免規則內建。
- release 建置判定 10,000 字元 0.2～4.0 ms。

不含第二階段（D-220：`bash -c`、`eval`、`find -exec` 的內層命令）。

🤖 Generated with [Claude Code](https://claude.com/claude-code)

**已合入：** PR #727 b685de3b26d02e86428f7daf4ea2d3d409d57270（pr_merge.py）
