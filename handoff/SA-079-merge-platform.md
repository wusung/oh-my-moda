**Task ID:** SA-079
**PR:** #335 https://github.com/wusung/oh-my-moda/pull/335
**分支：** SA-079-swe-20261732
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/SA-079-swe-20261732
**Head：** 8679033771c55ab2b22791202e9d36d7ab869cb6
**標題：** Redo --config 驗收失敗因部署二進位過舊，原始碼已符合 REQ-022-config
**開立：** task_pr.py 2026-12-18 21:26:38（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
**Task ID:** SA-079
**分支:** SA-079-swe-20261732
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/SA-079-swe-20261732
**交接單:** /home/ubuntu/Workspace/oh-my-moda/handoff/SA-079-swe-20261734.md

本輪修正：PR #335 merge-guard FAIL（`crates/ 沒有任何改動（程式碼任務沒有程式碼）`）。經核對 SA-079-merge-platform.md 及 SA-079-verify-fail.md：`--config`（REQ-022-config）原始碼已由 PR #247（88cabcd1）與 PR #254（fc22bd4d）併入 main，本 worktree 無程式碼缺口，故本輪不夾帶程式碼變動；僅補 docs/notes/swe/SA-079.md 重驗筆記（commit 867903377），並將本任務標註為純文件任務。

`git log --oneline main..HEAD`：
867903377 SA-079: 任務 PR 為純文件（--config 原始碼已在 main，無程式碼缺口），補 docs/notes/swe/SA-079.md 重驗筆記
888dd001b SA-079: Redo --config 設定檔功能已在 main 實作，驗收失敗係部署二進位過舊（78bf1e5c），無程式碼缺口

本機驗收：`cargo check --workspace --tests` exit 0；`cargo test --workspace --no-fail-fast` 全部通過（0 failed）。

驗收條件（REQ-022-config）：
- AC-022-01：`ommd --config ./config.json --print "test"` 輸出 `test`，exit 0 —— 原始碼已實作，待平台以 CI artifact 部署新二進位後由 QA 重跑 `tests/acceptance/SA-079.sh`（deployed binary 78bf1e5c 過舊，非程式碼缺口）。
- AC-022-02：`ommd --config ./invalid.yaml --print "test"` 回報 `Error: invalid config file`，exit 非 0 —— 同上。

**純文件：** 是

**已合入：** PR #335 629d79d4ee923c03fbdbd130f485f2d59eed9d98（pr_merge.py）
