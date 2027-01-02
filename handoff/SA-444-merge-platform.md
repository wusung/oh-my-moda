**Task ID:** SA-444
**PR:** #1224 https://github.com/wusung/oh-my-moda/pull/1224
**分支：** SA-444-swe-20262796
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/SA-444-swe-20262796
**Head：** f269d51c1c228d44137eee421465b24fe77a2487
**標題：** 子行程標記與提示行移除
**開立：** task_pr.py 2027-01-02 16:53:54（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
Task ID: SA-444
分支: SA-444-swe-20262796
Worktree: /home/ubuntu/Workspace/oh-my-moda-wt/SA-444-swe-20262796
派工單: handoff/SA-444-lead.md（原派工 SA-444-swe-20262987.md）

本次修正與原因:
- 與 main 合併並解決 PR–main 衝結（`git merge main`，不 rebase），唯一衝突檔 `oh-my-moda/crates/oh-my-moda-cli/tests/it/main.rs` 已依字母序保留 `mod sa418_subagent_output_scan;`（main 新增）與 `mod sa444_subprocess_marker;`（SA-444 新增），兩者共存；無遺留衝突標記。
- 確認 `git diff main -- handoff/` 為空、`git diff main -- DEPLOYMENTS.md` 為空：未帶入非本任務的 handoff/ 交接單與 DEPLOYMENTS.md。
- 僅保留 SA-444 本任務負載：Bash 前景、背景、command hook、`statusLine`、stdio MCP 呼叫的 `mark_agent_child`（CLAUDECODE=1 / CLAUDE_CODE_CHILD_SESSION=1）；`plugin_hint::strip` 移除 stderr 整行提示、保留行中內嵌標籤（涵蓋命令失敗、逾時、背景輸出檔、超限存檔）；`-p` 合格提示不進模型；`plugin_hint::is_hint` 增加 `line.len() <= LIMIT` 門檻，超過暫存上限的長行視為一般文字（sa444_long_lines_pass_through）。
- 不夾帶非本任務改動：D-391（bash.rs 前景預設逾時、per-call timeout、BASH_DEFAULT/MAX_TIMEOUT_MS）與 D-405（hook.rs withhold_approval）行為未退化；未新增 .sh 腳本（bash_lint main..HEAD = BASH-LINT OK）；crates/ 無淨刪除。

git log --oneline main..HEAD:
f6993cb2f3 SA-444: 與 main 合併並解決 PR–main 衝突；保留子行程標記（mark_agent_child／CLAUDECODE）與提示行移除（plugin_hint::strip）負載
b1336944d4 SA-444: 子行程標記與提示行移除

驗收條件 (AC):
- AC-412-01：Bash 前景、背景、command hook 印出 CLAUDECODE=1 / CLAUDE_CODE_CHILD_SESSION=1。
- AC-412-02：stderr 整行提示移除、行中內嵌標籤保留；涵蓋命令失敗、逾時、背景輸出檔、超限存檔。
- AC-412-04：-p 合格提示移除、不詢問、不安裝；hook stdout 的提示行不進模型。

本機驗收（GitHub quick_test，全部 QUICK PASS）:
- oh-my-moda-cli sa444_：QUICK PASS
- oh-my-moda-config --lib sa444_：QUICK PASS
- oh-my-moda-hooks check：QUICK PASS
- oh-my-moda-agent check：QUICK PASS
