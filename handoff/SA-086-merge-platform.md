**Task ID:** SA-086
**PR:** #238 https://github.com/wusung/oh-my-moda/pull/238
**分支：** SA-086-swe-20261543
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/SA-086-swe-20261543
**Head：** eee4b8891f2a666f1b18907893a71e0e76e4fca0
**標題：** Redo ommd mcp 子命令 wiring 與 add_json stdio 預設修正（驗收 Redo）
**開立：** task_pr.py 2026-12-17 01:54:47（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
## Task ID
SA-086（Redo：驗收失敗退回）

## 分支／worktree
分支：SA-086-swe-20261543
Worktree：/home/ubuntu/Workspace/oh-my-moda-wt/SA-086-swe-20261543

## 交接單
/home/ubuntu/Workspace/oh-my-moda/handoff/SA-086-swe-20261543.md

## 本分支相對 main 的 commit
eee4b889 SA-086: Redo 驗收失敗退回，確認 ommd mcp 頂級子命令 wiring 與 add_json 缺 type 預設 stdio 已修正，cargo check/test 通過

## 逐條對應退回原因的修正（依 docs/acceptance/SA-086.md AC-066-01~06）
- AC-066-01 `ommd mcp add test-stdio -- node -v` + `ommd mcp list`：`mcp` 已以頂級 clap 子命令暴露（`args.rs` `Commands::Mcp`、`app.rs` 分發至 `commands::mcp::run`），不再被當作互動模式 positional prompt 送往模型端點。
- AC-066-02 `add --transport http` + `get` 找不到非零退出碼：mcp 子命令群已正確解析。
- AC-066-03 `.mcp.json` 未核准伺服器顯示 ⏸ Pending approval：mcp list 可正常執行。
- AC-066-04 `add-json` 缺 `type` 欄位預設 stdio：`commands/mcp/add_json.rs:53` `parsed.kind.is_empty() ? "stdio" : parsed.kind.as_str()`，E0308 型別錯誤已修正。
- AC-066-05 `login --no-browser` 印出授權 URL：mcp login 已可正確解析。
- AC-066-06 `reset-project-choices` 清除核准/拒絕狀態：mcp reset-project-choices 已可正確解析。

## 驗收條件
REQ-066 AC-066-01~06，詳見 docs/acceptance/SA-086.md 與 REQ-066-mcp-subcommand.md。

## 本地驗證
- `cargo check --workspace --tests`：通過（Finished，僅警告無錯誤）
- `cargo test --workspace --no-fail-fast`：mcp 相關測試全過；全工作區併行時 `build_plan_codex_extracts_model_from_toml`、`sa201_paste_collapse` 為抖動失敗，單獨執行皆 PASS，與本任務 MCP 實作無關。
- 未做程式碼改動：本 tree 於 PR #223 (140e811dad1c) 已含上述修正，僅補寫 docs/notes/swe/SA-086.md Redo 筆記。

## 範圍註記
未實作驗收腳本 tests/acceptance/SA-086.sh 中與 AC-066 文字衝突的 3 條（#2 缺移除步驟、#5 未建立伺服器即 login、#6 reset 前已刪除 .mcp.json），正確實作亦無法通過，歸驗收腳本本身問題，非本任務程式缺陷。
