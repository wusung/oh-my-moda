**Task ID:** SA-117
**PR:** #475 https://github.com/wusung/oh-my-moda/pull/475
**分支：** SA-117-swe-20261935
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/SA-117-swe-20261935
**Head：** 85d2bc3daeb6600d54b9da42d4aab41626a8bdbf
**標題：** Redo accept-program 允許清單接上 Bash 權限閘門
**開立：** task_pr.py 2026-12-20 10:04:03（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
**Task ID:** SA-117（Redo：驗收失敗退回）
**Branch:** SA-117-swe-20261935
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/SA-117-swe-20261935
**Handoff:** /home/ubuntu/Workspace/oh-my-moda/handoff/SA-117-swe-20261935.md
**REQ:** docs/requirements/sa/REQ-108-accept-program.md

## Commits
```
85d2bc3da SA-117: Redo accept-program 允許清單接上 Bash 權限閘門（AC-108-01）
```

## 退回原因 → 修正
| 退回原因（docs/acceptance/SA-117.md PM 更正判定） | 修正 |
|---|---|
| `accepted-programs` 只在 CLI 寫入；agent／config／hooks 都不讀，Bash 執行路徑完全不看清單 | 資料模型與讀取移到 `oh_my_moda_config::accepted_programs`；`loop_::permission_gate` 在規則評估後呼叫 `loop_/accepted_program_gate.rs::apply` 讀 `accepted-programs.json` |
| Redo 範圍：核對 SHA-256／大小，符合時才放行 | `check_command`：命令依 `&&`/`\|\|`/`;`/`\|`/`&`/換行切段→取各段程式（略過 `VAR=x`）→ PATH／cwd 解析成正規化路徑→比對 `canonical_path`→先比大小再比 SHA-256。全部受理且相符、且未命中任何規則 → 視同 allow 規則（`decide()` 照 allow 處理，fail-closed 仍鉗制）。已受理程式變更 → Deny（任何模式，含 bypass），訊息提示 `ommd accept-program <path>` 重新受理 |
| 補測試 | config `accepted_programs/tests.rs` 4 筆；agent `loop_/accepted_program_gate/tests.rs` 3 筆（受理前非互動 Manual 不放行、受理後放行、變更後即使有 allow 規則也拒絕、deny／ask 規則與非 Bash 不變）；CLI 1 筆（CLI 寫入的清單被判定函式讀到） |

保守設計：含 `$(`、反引號、`<(`、`>(` 的命令，或任一段程式未受理，不自動放行（照原權限流程）；切段不理會引號，只會切得更細、更難放行。

## 驗收條件（qa 重驗 AC-108-01）
- stub 端點或真實模型，`ommd -p`（預設 Manual、非互動），模型呼叫 Bash `git commit …` 或 `git status`：受理前被拒（Manual mode: per-call approval required → 非互動拒絕）。
- `ommd accept-program /usr/bin/git` 後重跑：同一呼叫放行並執行。
- 改動受理程式（例：複製一個 script 受理後改內容）→ 拒絕，訊息含 `ommd accept-program`。
- AC-108-02／03 行為不變（CLI 輸出相同）。

## 驗證
- `cargo check --workspace --tests`：通過。
- `cargo test --workspace --no-fail-fast`：1464 passed、2 failed；失敗為 `d018_backspace_edits_line`、`d018_per_key_echo_visible_before_enter`（PTY 時序，全量並行時逾時），單獨重跑 `cargo test -p oh-my-moda-cli --test d018_input_echo` → `test result: ok. 4 passed; 0 failed`，與本改動無關。
- `module_lint.py`：MODULE-LINT OK；`loop_.rs` 行數維持 1278，`process_tool_call` 120→119（基準下修）。

## 未做
- 無：退回檔沒有標示屬其他任務的條件。

🤖 Generated with [Claude Code](https://claude.com/claude-code)
