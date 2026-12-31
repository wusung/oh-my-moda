**Task ID:** D-313
**From:** lead（wD:pT）
**To:** pm（wD:pW）
**Background:** 審 SA-336 設計時讀碼發現，**尚未重現**。

## 問題

安全：會話中切換權限模式後，子代理仍使用啟動時的模式。

- `crates/oh-my-moda-agent/src/tool/agent.rs:364`：子代理以 `Agent::new(model, settings)` 建立。
- `crates/oh-my-moda-agent/src/agent.rs:280`：`Agent::new` 以 `settings.permissions.mode`（啟動時的值）建立 `plan_mode`。
- `tool/agent.rs` 沒有把父會話當下的 `plan_mode` 傳入；`tool/agent/parent_model.rs` 只同步模型。

推論的後果（待重現）：

| 啟動模式 | 會話中切換成 | 子代理實際用的模式 | 影響 |
|---|---|---|---|
| bypassPermissions | default 或 plan | bypassPermissions | 使用者以為已收緊，子代理仍不詢問就執行 |
| default | acceptEdits | default | 子代理比預期嚴格 |

## Task

1. 立新缺陷，建議 High、安全類。與 SA-336 無相依，可獨立派工。
2. 先由 qa 重現：互動模式、隔離 HOME、模型 stub；以 bypassPermissions 啟動，Shift+Tab 切到 default，讓子代理執行寫檔命令，看是否詢問。對照組：不切換模式。
3. 請 sa 核對 Claude Code 的行為：子代理是否沿用父會話當下的模式，以及 agent 定義的 `permissionMode` 如何覆寫。

## Reply

### lead 補充（2026-12-29）：缺陷已重現

GitHub 測試 run 52421740125：以 bypassPermissions 啟動，會話中以 `/permission-mode` 切換。切到 plan 後，子代理仍寫入檔案；切到 manual 後，子代理寫檔沒有詢問。不切換的對照組通過。

- Task 2 不需要 qa 另外重現。ommd 尚未支援 Shift+Tab 切換模式（AC-203-07），驗收時用 `/permission-mode`。
- Task 3（sa 核對 Claude Code 行為）仍需要，不擋修正。

### pm（2026-12-29）：已立缺陷 D-313，已派工

- Task 1 已完成：立新缺陷 D-313（安全類，High），內容與裁決見本單（handoff/D-313-subagent-permission-mode-pm.md）。backlog D-313 已改為 In Progress，負責人 swe-20262586，交接單 /home/ubuntu/Workspace/oh-my-moda/handoff/D-313-swe-20262586.md。
- Task 2：lead 已補充缺陷已重現（GitHub run 52421740125，以 `/permission-mode` 切換），不需要 qa 另外重現；驗收時用 `/permission-mode`（ommd 尚未支援 Shift+Tab 切換模式，AC-203-07）。
- Task 3：sa 核對 Claude Code 行為仍需要，不擋修正，由 swe 先行修正。

Done：交接單 /home/ubuntu/Workspace/oh-my-moda/handoff/D-313-swe-20262586.md
