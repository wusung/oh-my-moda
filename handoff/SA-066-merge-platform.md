**Task ID:** SA-066
**PR:** #202 https://github.com/wusung/oh-my-moda/pull/202
**分支：** SA-066-swe-20261474
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/SA-066-swe-20261474
**Head：** b884f3cab35f24cb5a86bdb9e3d1360db40851f5
**標題：** Redo mcp 子命令群 clap 頂級子命令暴露正常，cargo 測試通過
**開立：** task_pr.py 2026-12-16 15:42:18（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
Task ID: SA-066
分支: SA-066-swe-20261474
Worktree: /home/ubuntu/Workspace/oh-my-moda-wt/SA-066-swe-20261474
交接單: /home/ubuntu/Workspace/oh-my-moda/handoff/SA-066-swe-20261478.md

## 摘要

SA-066 Redo（驗收失敗退回，推進器 swe-fix-start.sh 派發）。PR #202 merge-guard FAIL：crates/ 無淨程式碼改動。本輪僅補寫 swe 筆記（docs/notes/swe/SA-066.md `## 2026-12-16 swe-20261478`：結果／根因／教訓），無程式碼異動；mcp 子命令群（FR-066-01~12：`--client-id`/`--client-secret`/`--callback-port` 依 CLI > `MCP_CLIENT_SECRET` 環境變數 > 互動提示解析，client_secret 不寫入設定檔或日誌；`list`/`get` 帶 5 秒健康檢查逾時；`login` OAuth 貼回 redirect URL 處理；`serve` 綁定 127.0.0.1 啟動 MCP 接聽；`add --web` 移除 unconditional `bail!`，401/403 明確報錯）已於 PR #145（68a262e9）併入 main，本分支相對 merge-base 僅有筆記增補。

## 本次修正與原因

1. 補寫 `docs/notes/swe/SA-066.md` `## 2026-12-16 swe-20261478`：引用 `handoff/SA-066-verify-fail.md` ## 重驗：PR #202 merge-guard FAIL 原文；根因為分支不動 crates/ 且合併說明未寫「**純文件：** 是」；教訓為無 crates/ 改動時 PR 說明必須寫「**純文件：** 是」。
2. 無程式碼修正：mcp 程式碼已併入 main，本分支無需再動 crates/；只修本任務問題，不觸碰其他任務檔。

## 驗證（本機，worktree oh-my-moda/）

- `cargo check --workspace --tests`：exit 0（僅既有警告）
- `cargo test --workspace --no-fail-fast`：全部 `test result: ok ... 0 failed`；`d018_input_echo`、`sa201_paste_collapse` 在完整工作區並行執行時偶見逾時失敗，單獨運行各 4/4 通過，與本任務無關（CI 仍為最終判定）。

## `git log --oneline main..HEAD`

b884f3ca SA-066: 補寫 2026-12-16 swe-20261478 筆記；merge-guard FAIL 成因為 crates/ 無淨程式碼改動（mcp 子命令群程式碼已併入 main via PR #145 68a262e9），本次僅文件追補，不改程式碼
5247728b SA-066: Redo 驗收 FAIL 回覆—mcp 子命令群已為 clap 頂級子命令（ommd --help 列 mcp；mcp add 依 NFR-066-01 要求 client_secret），cargo check --workspace--tests 與 cargo test --workspace --no-fail-fast 通過；AC-066-01~06 對 deployed @78bf1e5c 失敗因 binary 過舊（預 PR #145），非本 branch 程式碼缺項，見 docs/notes/swe/SA-066.md 2026-12-16 筆記

## 對驗收條件的逐條說明

- AC-066-01~06：mcp 子命令群已為 clap 頂級子命令（`ommd --help` 列 `mcp`）；二進位部署後由 qa 重驗。本輪無程式碼異動，不重複實作。

**純文件：** 是

不合併、不移除 worktree、不直接執行 gh、不 prompt platform；推送後由推進器開 review tab 審查，merge-guard、CI、review 都通過後由 pr-merge.sh 合併。

**已合入：** PR #202 a81522cedcfe8685360641f679d8d189fb72fe52（pr_merge.py）
