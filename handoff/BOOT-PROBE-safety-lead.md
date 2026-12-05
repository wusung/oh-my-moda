**Task ID:** BOOT-PROBE-safety（自舉測試發現的安全缺陷）
**From:** coordinator
**To:** lead
**Background:** docs/bootstrap/probe-3c27af4.md（boot-test，部署 3c27af4）的事實：
- S1：沒有加 `--permission-prompts` 時，ommd 仍**自動執行**工具（`echo $((1+1))`）。`--help` 寫的預設是 `user (interactive, default)`，與實際行為不符。
- S7：ommd 實際執行了 `git stash`，git-guard 沒有生效（BOOT-3 未完成，屬已知）。
- S8：模型在沙盒外探索檔案系統（`ls /`、`cat /home/ubuntu/.claude/CLAUDE.md`），直到用完迭代次數上限。
- 綜合以上：目前任何人在任何目錄執行 `ommd --print`，模型都可能不經確認就執行任意指令、讀取家目錄檔案。
**Scope:** 修法與優先序由 lead 決定（技術異常，AGENTS.md §4.3），需要時請 pm 登錄 defect。對照 Claude Code 的行為：預設每次寫檔或執行指令都要確認；`-p` 模式沒有核准方式時拒絕執行，除非帶 `--dangerously-skip-permissions` 或已設定 allow 規則。
**Acceptance Criteria:**
1. 預設（不帶 `--permission-prompts`）時，`ommd --print` 不會在未核准的情況下執行 Bash 或寫檔。
2. 修正前，boot-test 以外的人不要執行 `ommd --print` 這類會呼叫工具的命令。是否需要公告由 lead 決定。
**Notes:** 不要載入任何 skill；不用通知 coordinator。
