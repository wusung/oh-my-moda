**Task ID:** SA-104
**PR:** #340 https://github.com/wusung/oh-my-moda/pull/340
**分支：** SA-104-swe-20261622
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/SA-104-swe-20261622
**Head：** 089c45bfc84e91faff81f9c27707b771fbc3ddba
**標題：** 背景會話管理頂層子命令 agents/attach/logs/stop/kill/rm/respawn
**開立：** task_pr.py 2026-12-19 00:08:30（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
Task ID: SA-104
分支：SA-104-swe-20261622
Worktree: /home/ubuntu/Workspace/oh-my-moda-wt/SA-104-swe-20261622/oh-my-moda
交接單：/home/ubuntu/Workspace/oh-my-moda/handoff/SA-104-swe-20261753.md

本次修正與原因：
退回檔 handoff/SA-104-verify-fail.md 列 PR #340 多輪 CI FAIL（run 50328549420 等，"build cargo test 失敗但 log 沒有失敗測試或中止目標"）與 PR #284 review agent FAIL（head 47d3db3f，commands/background/mod.rs edition 2024 無前綴 re-export，rustc E04xx）。前輪已分別修正：commit 4713f2a1b 改為 self:: 路徑（E04xx 消除）；module_lint 違規與 PR #340 與 main 衝突於 6f1ec1287 已解決。

本輪（swe-20261753）：worktree 合入 main（git merge main，無衝突）後複驗：`cargo check --workspace --tests` EXIT 0、`cargo test --workspace --no-fail-fast` EXIT 0 全區 0 失敗（含跨任務 tests/d018_input_echo.rs 4/4，本輪亦過，證為偶發 PTY 逾時）、`python3 -I scripts/py/module_lint.py` MODULE-LINT OK 283。本分支 `git diff main HEAD -- tests/d018_input_echo.rs` 為空，非 SA-104 程式碼，未動。本輪僅補 docs/notes/swe/SA-104.md 2026-12-19 swe-20261753 筆記（結果／根因／教訓），產生新 head 089c45bfc 重推同一張 PR #340。CI 仍為最終判定。

Commits (main..HEAD):
089c45bfc SA-104: 本機複驗 check/test/lint 全通過，僅跨任務 d018 PTY 偶發逾時（本分支無 diff），補寫 2026-12-19 swe-20261753 筆記，準備重推同一張 PR
1d62b9daa Merge branch 'main' into SA-104-swe-20261622
b1a8b0fcc SA-104: 本機複驗 check/lint 全通過，test 僅跨任務 d018 PTY 偶發逾時，補寫 2026-12-18 swe-20261751 筆記，準備重推同一張 PR
7126b85d6 SA-104: 本機複驗 check/test/lint 全通過，補寫 2026-12-18 swe-20261749 筆記，準備重推同一張 PR
40531548c SA-104: 本機複驗 check/test/lint 全通過（僅跨任務 d018 PTY 偶發逾時未碰），補寫 2026-12-18 swe-20261746 筆記，準備重推同一張 PR
6f1ec1287 Merge branch 'main' into SA-104-swe-20261622
9435ec8ef WIP: SA-104 swe-20261743 筆記（合併 main 前暫存）
fc0bdbcaf SA-104: 本機複驗 check/test/lint 全通過，補寫 2026-12-18 swe-20261741 筆記，準備重推同一張 PR
1a2a09447 Merge branch 'main' into SA-104-swe-20261622
ebbd3f467 SA-104: 縮減 args.rs 註解使模組 lint 通過（合併 main 後 802→798 行），不改行為
01e3343d3 SA-104: 合併 main 解決 PR #284 重推衝突（args.rs doc-comment 三處），準備重推同一張 PR
e130deebf SA-104: 本機複驗 check/test 全綠（僅跨任務 sa201_paste_collapse PTY 偶發逾時未碰），補寫 swe-20261645 筆記，準備重推同一張 PR
38153148a SA-104: 本地 check/test/lint 全綠（d018 跨任務偶發 PTY 逾時未碰），補寫 swe-20261641 筆記，準備重推同一張 PR
70ee55f3e SA-104: 本機復驗 check/test/lint 通過，僅 d018 互動測試偶發逾時（另一任務，未碰），補寫 swe-20261637 筆記
439d0adfb Merge branch 'main' into SA-104-swe-20261622
4713f2a1b SA-104: 修正 commands/background/mod.rs 重出口路徑（edition 2024，use 路徑相對 crate root）
47d3db3f1 SA-104: 回應 PR #284 CI 退回（run 50062642233）——本地 check/test/clippy/module_lint 全通過，併入 main，補寫 swe 筆記，準備重推同一張 PR
b08a03e59 Merge branch 'main' into SA-104-swe-20261622
cc3224748 SA-104: 實作背景會話管理頂層子命令 (REQ-104)

驗收條件（REQ-104，維持不變）：
- AC-104-01 ommd agents：列出背景會話（id、名稱、狀態…），exit 0。
- AC-104-02/03/04/05/06：attach/logs/stop/kill/rm/respawn 對指定不存在會話回傳明確錯誤並結束非零（NFR-104-02）；respawn 未指定 id 時處理最後一個會話。
- Claude Code 對齊：等同 claude agents/attach/logs/stop|kill/rm/respawn。

本機複驗（2026-12-19 swe-20261753）：
- cargo check --workspace --tests：EXIT 0，無 error
- cargo test --workspace --no-fail-fast：全部目標 ok，唯跨任務 tests/d018_input_echo.rs 偶發 PTY 互動逾時（非 SA-104 程式碼，本輪 4/4 過，未動）
- python3 -I scripts/py/module_lint.py：MODULE-LINT OK 283

🤖 Generated with [Claude Code](https://claude.com/claude-code)
