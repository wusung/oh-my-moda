**Task ID:** SA-113
**PR:** #363 https://github.com/wusung/oh-my-moda/pull/363
**分支：** SA-113-swe-20261787
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/SA-113-swe-20261787
**Head：** d33aed5b39c836b2cbd9844a7dbabbd8bb07d68c
**標題：** SA-113 autocompact command (REQ-094)
**開立：** task_pr.py 2026-12-19 08:37:47（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
Task ID: SA-113
分支：SA-113-swe-20261787
Worktree: /home/ubuntu/Workspace/oh-my-moda-wt/SA-113-swe-20261787/oh-my-moda
派工單：/home/ubuntu/Workspace/oh-my-moda/handoff/SA-113-swe-20261787.md
需求：REQ-094-autocompact.md，驗收條件 AC-094-01～AC-094-06（/autocompact 自動壓縮視窗）

背景：backlog 巡檢取最高優先且需寫 code 的 Pending 項目 SA-113 `/autocompact`，Medium 優先級，Status=Pending，建議里程碑 M2，本機可實作，無 Claude.ai 依賴。

本次修正（head 將由 commit 產生）：從最新 main 重開分支；實作 `/autocompact` 指令（`/autocompact [<tokens>|<N>%|0|auto]`），值接受 token 數或百分比（百分號必填）；`0` 關閉自動壓縮；`auto` 還原預設；`500k` 後綴；設定優先序：即時指令＞啟動 flag `--autocompact`＞環境變數 `CLAUDE_CODE_AUTOCOMPACT_WINDOW`＞settings `autoCompactWindow`＞預設 50%；新值套用於下一次 compaction 並回寫 settings；非法值（如 `101%`、`abc`、負數）報錯且不變更既有設定；`/help` 新增說明行。

改動檔：crates/oh-my-moda-cli/src/commands/autocompact.rs（新增）、crates/oh-my-moda-config/src/autocompact_window.rs（新增）、crates/oh-my-moda-agent/src/autocompact.rs（新增）、plus crates/oh-my-moda-agent/src/{slash_commands.rs,context_command.rs}，crates/oh-my-moda-cli/src/{args.rs,dispatch.rs,commands/mod.rs,interactive.rs,setup.rs}，crates/oh-my-moda-config/src/{lib.rs,settings/context.rs}。

驗收條件：AC-094-01～AC-094-06 依 handoff/SA-113-swe-20261787.md 逐條對照。

驗證：cargo check --workspace --tests 與 cargo test --workspace --no-fail-fast。
