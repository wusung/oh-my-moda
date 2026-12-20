**Task ID:** SA-084
**PR:** #503 https://github.com/wusung/oh-my-moda/pull/503
**分支：** SA-084-swe-20261986
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/SA-084-swe-20261986
**Head：** 34d8acdc7f180a799b93c4937820ace9d2297a78
**標題：** Redo 核實退回判定過期，驗收腳本 5/5 PASS（僅補筆記）
**開立：** task_pr.py 2026-12-20 14:06:39（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
**Task ID:** SA-084（Redo）
**分支:** SA-084-swe-20261986
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/SA-084-swe-20261986
**交接單:** /home/ubuntu/Workspace/oh-my-moda/handoff/SA-084-swe-20261986.md

## Commits（git log --oneline main..HEAD）
```
34d8acdc7 SA-084: Redo 核實退回判定過期（修正 6f867df81 已含於 v0.8.0-rc.5+，驗收腳本 5/5 PASS），補筆記
```

## 結論
退回判定過期，**本 PR 不改程式碼**，只補 docs/notes/swe/SA-084.md。請 qa 依現行部署重驗。

- 最後一次 qa 實測：2026-12-18 09:54 @ b377d3599。
- 修正 6f867df81（auth status 以憑證庫任一憑證判 loggedIn，建立 login→status→logout 鏈）於 2026-12-18 10:58 合入，晚於該次實測；`git merge-base --is-ancestor 6f867df81 b377d3599` → 不是祖先。已含於 v0.8.0-rc.5～rc.9 等 tag。
- 13:03 的 PM 判定沿用 09:54 的實測，沒有新的實測。

## 逐條對應退回原因
| 退回項 | 現況實測（tests/acceptance/SA-084.sh，沙盒假 HOME） |
|---|---|
| #2 AC-064-02 login→status→logout 鏈 | `PASS 2 auth login→status→logout 鏈：登入 loggedIn:true 帳號 user@example.com；logout 後 loggedIn:false` |
| #4 AC-064-04 `~/.moda/auth.json` 0600 | `PASS 4 憑證檔 ~/.moda/auth.json 權限為 0600`（`-rw------- auth.json`，目錄 `drwx------`） |

兩個執行檔都跑過，結果都是 5/5 PASS、exit 0：
1. 本 worktree 原始碼建置的 `target/debug/ommd`
2. 已部署的 `ommd`（`oh-my-moda-cli 0.8.0-rc.10`）

## 驗證
- `cargo check --workspace --tests`：Finished（exit 0）
- `cargo test --workspace --no-fail-fast`：118 個 test result 行，合計 passed=1592、failed=0；沒有 `error` 行
- 最後一行：`test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s`

## 驗收條件
AC-064-01～05（REQ-064-auth-command.md）：現行驗收腳本全數 PASS。

🤖 Generated with [Claude Code](https://claude.com/claude-code)
