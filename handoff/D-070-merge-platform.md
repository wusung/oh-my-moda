**Task ID:** D-070
**PR:** #509 https://github.com/wusung/oh-my-moda/pull/509
**分支：** D-070-swe-20261997
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/D-070-swe-20261997
**Head：** b42e7ba57c9191aac586dd325180e40f4f70f995
**標題：** D-070: 明示 --permission-prompts auto 不走分類器、auto 模式警告與拒絕訊息如實
**開立：** task_pr.py 2026-12-20 16:21:27（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
**Task ID:** D-070　**分支：** D-070-swe-20261997　**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/D-070-swe-20261997

## 本次修正（swe-20262010，退回原因：與 main 衝突）
- `git merge main`（不 rebase）：衝突只在 `cli/src/setup.rs` 子模組宣告，`auto_mode_notice`（本任務）與 `model_unset`（D-064）兩行並存、依字母序。
- `tests/sa133_unchecked_action.rs` 補 `.env("OMMD_MODEL", "moda")`：D-064 起無預設模型，未設時 7/7 失敗（`no model configured`）；補上後 7/7 通過（含 d070_a／d070_b）。
- 筆記：`docs/notes/swe/D-070.md`。

```
b42e7ba57 D-070: 合入 main 解 setup.rs mod 宣告衝突；sa133 測試補 OMMD_MODEL（D-064 起無預設模型）
c4d756534 D-070: 明示 --permission-prompts auto 不走分類器、auto 模式警告與拒絕訊息如實
```

## 本機測試（合入 main 後）
- `cargo check --workspace --tests` OK；`MODULE-LINT OK 441`。
- `cargo test --workspace --no-fail-fast`：127 個 test result，1666 passed／11 failed。
  - 9 項是 main 既有問題，不在本任務範圍、未改：`cli/tests/d060_max_tokens.rs`（3）、`model/tests/d060_max_tokens.rs`（2）、`sa202.rs`（2）、`sa202_interactive_tools.rs`（1）、`sa104_background_flow.rs`（1）。這些測試檔與 main 逐字相同，失敗訊息都是 `no model configured`／未設模型不發請求：D-064 補 `OMMD_MODEL` 時，D-060／SA-202 的測試還沒進 main（語意衝突）。需另開單補 `OMMD_MODEL`，請 lead 裁決。
  - 2 項 `d018_input_echo`（PTY 20 秒逾時）只在全套並行時失敗，單獨重跑 4/4 ok，屬不穩定測試。

---

## 問題
- `loop_.rs` Auto 分支在 `decide()` 回 Allow 後一律呼叫分類器、不看 `prompts`：settings `defaultMode="auto"`（D-058 起生效）時，明示 `--permission-prompts auto` 仍被分類器拒絕（triage 實測 `classifier_request_deny`），與啟動警告「all tool calls are auto-approved」矛盾。
- 未明示時，分類器拒絕／不可用的 tool_result 沒寫原因與覆寫方式；啟動也沒有說明由分類器判定。

## 修法
- 新檔 `crates/oh-my-moda-agent/src/loop_/auto_gate.rs`：`prompts == Auto` → 直接放行（deny 規則、sandbox、安全閘、工作目錄圍欄都在 `decide()` 之前或之中，仍優先拒絕）；其餘走分類器，拒絕 → `auto mode: permission classifier denied this tool call (分類器拒絕): … To override: … --permission-mode bypassPermissions or --permission-mode acceptEdits (or --permission-prompts auto …)`；不可用（非 TTY）→ 同格式 `(分類器不可用)`；互動時不可用仍強制詢問，使用者拒絕的訊息同樣附覆寫方式。`loop_.rs` 只留呼叫。
- 新檔 `crates/oh-my-moda-cli/src/setup/auto_mode_notice.rs`：閘門套用後 mode=Auto 且 prompts≠Auto → stderr 一行 note（不含 auto-approved），每個行程最多一次；互動模式先套用 `--permission-mode` 再印。`--permission-prompts auto` 的既有警告不變（現在與行為一致）。
- 不改分類器 prompt（SA-180）、不改 `-p` 的 `--permission-mode`（D-057）、不 revert D-058。

## 測試
- 單元：`loop_::auto_gate::tests::d070_a_explicit_prompts_auto_skips_classifier`、`d070_b_classifier_deny_explains_reason_and_override`、`d070_b_classifier_unavailable_explains_reason_and_override`、`d070_c_deny_rule_still_wins_with_prompts_auto`；`setup::auto_mode_notice::tests::{d070_notice_only_for_auto_mode_without_explicit_prompts_auto, d070_notice_text_is_truthful, d070_cli_permission_mode_applied_before_notice}`。
- 整合（`tests/sa133_unchecked_action.rs`，共用 127.0.0.1 SSE mock）：`d070_a_explicit_prompts_auto_runs_tool_without_classifier`、`d070_b_classifier_deny_tool_result_explains_reason_and_override`。SA-133 既有測試改為不帶 `--permission-prompts auto`（明示旗標現在會跳過分類器），7/7 通過。
- 本機 `cargo check --workspace --tests` OK；`cargo test --workspace --no-fail-fast`：125 個 test result 全 ok，1659 passed／0 failed。
- `module_lint.py --repo <worktree>`：MODULE-LINT OK 436；基準只下修（loop_.rs 1266→1259、interactive_loop 241→239）。

## 實測（mktemp 假 HOME，settings `{"permissions":{"defaultMode":"auto"}}`，127.0.0.1 stub 回 Bash `echo hello`）
- A `ommd --permission-prompts auto -p "run echo hello"`：stderr 只有既有 auto-approved 警告；分類器請求 0 次；tool_result `is_error=False`、stdout `hello\n`；最終輸出 `done`。
- B `ommd -p "run echo hello"`：stderr `ommd: note: auto permission mode: tool calls that need approval … decided by the permission classifier …`；分類器回 deny；tool_result `is_error=True`，內容 `auto mode: permission classifier denied this tool call (分類器拒絕): permission denied by classifier (model moda): bash(echo hello). To override: rerun with --permission-mode bypassPermissions or --permission-mode acceptEdits (or --permission-prompts auto to skip the classifier).`

## 已知（不在本項）
- `-p` 預設的 `note: --print is non-interactive; tool calls denied by default` 在 auto 模式下會與分類器 note 同時出現，文字不夠精確；屬 D-006／D-057 範圍，未改。

🤖 Generated with [Claude Code](https://claude.com/claude-code)
