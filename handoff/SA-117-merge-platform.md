**Task ID:** SA-117
**PR:** #475 https://github.com/wusung/oh-my-moda/pull/475
**分支：** SA-117-swe-20261935
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/SA-117-swe-20261935
**Head：** 7d6f99b8e9b47b2612dccef0340b2097d221e683
**標題：** Redo accept-program 允許清單接上 Bash 權限閘門
**開立：** task_pr.py 2026-12-20 11:57:35（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
**Task ID:** SA-117（PR 檢查沒過，修正：review agent FAIL）
**Branch:** SA-117-swe-20261935
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/SA-117-swe-20261935
**Handoff:** /home/ubuntu/Workspace/oh-my-moda/handoff/SA-117-swe-20261960.md
**REQ:** docs/requirements/sa/REQ-108-accept-program.md

## Commits
```
7d6f99b8e SA-117: 環境變數前綴命令不自動放行（堵 PATH=／LD_PRELOAD= 繞過核對）
85d2bc3da SA-117: Redo accept-program 允許清單接上 Bash 權限閘門（AC-108-01）
```

## 本次修正（PR #475 review agent FAIL）
| 退回原因 | 修正 |
|---|---|
| `command_programs` 略過 `VAR=value` 後以 ommd 自身 PATH 解析，`PATH=./evil git status` 被判成已受理 /usr/bin/git 而 Allow，實際執行 ./evil/git；`LD_PRELOAD=./x.so git …` 同理可注入程式碼 | `check_command`：任一段以 `VAR=value` 開頭 → 不回 `Accepted`（照一般權限流程）。涵蓋 PATH、LD_*、DYLD_* 及任何變數；也涵蓋只有設定、沒有程式的段（`PATH=./evil; git status`，原實作被 `filter_map` 略過）。Changed 檢查保留：帶前綴呼叫已變更的受理程式仍回 `Changed`（拒絕），前綴不能繞過 |
| 補測試證明 `PATH=<dir> mytool` 不放行 | `accepted_programs/tests.rs::env_assignment_prefix_is_not_accepted_but_change_still_denied`：`PATH=<evil dir> mytool`、`LD_PRELOAD=./x.so mytool`、`DYLD_INSERT_LIBRARIES=… mytool`、`FOO=1 mytool`、`PATH=<dir>; mytool`、`true && PATH=./evil mytool` 皆 NotAccepted；程式變更後 `FOO=1 mytool` → Changed |

## 前一輪內容（保留）
- 資料模型與讀取在 `oh_my_moda_config::accepted_programs`；`loop_::permission_gate` 經 `loop_/accepted_program_gate.rs::apply` 讀 `accepted-programs.json`，核對大小與 SHA-256。全部受理且相符、未命中規則 → 視同 allow；受理後變更 → Deny（任何模式）。
- 保守設計：含 `$(`、反引號、`<(`、`>(`、環境變數前綴，或任一段程式未受理 → 不自動放行。

## 驗收條件（qa 重驗 AC-108-01）
- stub 端點或真實模型，`ommd -p`（預設 Manual、非互動），模型呼叫 Bash `git status`：受理前被拒。
- `ommd accept-program /usr/bin/git` 後重跑：同一呼叫放行並執行。
- `PATH=./evil git status`、`LD_PRELOAD=./x.so git status`：即使 git 已受理也不自動放行（照原權限流程，非互動 Manual 拒絕）。
- 改動受理程式 → 拒絕，訊息含 `ommd accept-program`。
- AC-108-02／03 行為不變。

## 驗證
- `cargo check --workspace --tests`：通過。
- `cargo test --workspace --no-fail-fast`：全部 test result 加總 1467 passed、0 failed。
- `module_lint.py`：MODULE-LINT OK。

## 未做
- 無：退回檔沒有標示屬其他任務的條件。

🤖 Generated with [Claude Code](https://claude.com/claude-code)
