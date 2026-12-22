**Task ID:** SA-089
**PR:** #352 https://github.com/wusung/oh-my-moda/pull/352
**分支：** SA-089-swe-20261768
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/SA-089-swe-20261768
**Head：** 1dce2f2473fed823afbeadd9d43cda2dad38a88b
**標題：** Redo purge 驗收：AC-069-01/02 已通過（程式碼修正已併入 main via PR #346）
**開立：** task_pr.py 2026-12-19 02:43:25（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
Task ID: SA-089（Redo：驗收失敗退回）
分支: SA-089-swe-20261768
Worktree: /home/ubuntu/Workspace/oh-my-moda-wt/SA-089-swe-20261768
交接單: /home/ubuntu/Workspace/oh-my-moda/handoff/SA-089-swe-20261768.md
主倉庫 HEAD (AGENTS.md): cd87f0d29（AGENTS.md 45 行）

git log --oneline main..HEAD:
1dce2f247 SA-089: Redo purge 驗收 AC-069-01/02 已通過（專案根目錄資料發現修正已併入 main via PR #346；本 worktree 僅新增 swe 筆記）

改了哪些檔與原因：
- docs/notes/swe/SA-089.md（新增）：2026-12-19 swe-20261768 Redo 筆記（結果／根因／教訓，事實僅引用退回檔與 REQ-069）。

程式碼：無新增程式碼修改。退回原因 QA 重驗 AC-069-01／02 ❌（舊部署 ommd @ 236be0e5b 的 run_purge_path 僅掃描 ~/.claude/projects/<key>，不掃專案根目錄，故 --dry-run／-y 全回 "No purgeable data found"）的程式碼修正（同時掃描專案根目錄與 ~/.claude/projects/<key>）已併入 main via PR #346，本 worktree 已包含；本次 Redo 僅確認並補交筆記。

本地驗證（worktree target/debug/ommd，tests/acceptance/SA-089.sh）：
- AC-069-01 --dry-run 列出 transcripts/tasks/file-history，.claude.json 位元組不變：PASS
- AC-069-02 -y 刪除資料並移除該專案 ~/.claude.json 條目：PASS
- AC-069-03 --all --dry-run 列全部；--all -y 清空條目：PASS
- AC-069-04 非互動無 -y/--dry-run 拒絕並不刪除：PASS
- AC-069-05 不存在路徑與 --all 互斥回明確錯誤並非零：PASS
5/5 PASS。
cargo test -p oh-my-moda-cli --test purge：5 passed, 0 failed。
cargo check --workspace --tests：通過。
cargo test --workspace --no-fail-fast：僅 d018_input_echo／sa201_paste_collapse 兩個與 purge 無關的 TTY 回 display 測試失敗（環境預先存在，未動過程式碼；CI 為最終判定）。

**純文件：** 是

🤖 Generated with [Claude Code](https://claude.com/claude-code)

**已合入：** PR #352 eeaa75ff2b46c08a815a07071a5fee06e0f7561b（pr_merge.py）
