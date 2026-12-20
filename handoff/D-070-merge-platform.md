**Task ID:** D-070
**PR:** #509 https://github.com/wusung/oh-my-moda/pull/509
**分支：** D-070-swe-20261997
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/D-070-swe-20261997
**Head：** fc2876e6cd19a2beaa1319a4607d472677d19419
**標題：** D-070: 明示 --permission-prompts auto 不走分類器、auto 模式警告與拒絕訊息如實
**開立：** task_pr.py 2026-12-20 17:00:13（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
**Task ID:** D-070　**分支：** D-070-swe-20261997　**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/D-070-swe-20261997

## 本次修正（swe-20262018，退回原因：與 main 衝突，head b42e7ba57）
`git merge main`（不 rebase），合入 D-057（#476）等。
- **`cli/src/interactive.rs`**：D-057 與本任務都在同處加了「套用 `--permission-mode`」。D-057 版有 REQ-173 閘門（disableBypass／disableAuto），本任務版沒有。兩個都留會套用兩次；只留本任務版則旗標能繞過閘門。改為只留一次呼叫：`auto_mode_notice::apply_mode_with_notice` 先呼叫 D-057 的 `setup::apply_permission_mode`（閘門版），再依最終模式決定說明。
- **`cli/src/setup.rs`**：auto 模式說明移出 `collect_startup_warnings`。`load_settings`（子命令）照舊印出；`load_cli_settings`（D-057，`-p`／app 入口）改在 `--permission-mode` 套用後才決定說明。`-p --permission-mode auto` 會印說明；settings `defaultMode=auto` 加 `--permission-mode bypassPermissions` 時不會誤印。
- 新增單元測試 `setup::auto_mode_notice::tests::d070_cli_bypass_overrides_settings_auto_no_notice`。
- **`scripts/module-baseline.json`**：`interactive_loop` 實測 238（與 main 相同，註解併入呼叫行）；`loop_.rs` 1259（從 1266 下修）。`MODULE-LINT OK 446`。
- 筆記：`docs/notes/swe/D-070.md`（新增 `## 2026-12-20 swe-20262018`）。

```
fc2876e6c D-070: 合入 main 解衝突；auto 模式說明改用 D-057 閘門版 apply_permission_mode，-p 旗標套用後才決定說明
b42e7ba57 D-070: 合入 main 解 setup.rs mod 宣告衝突；sa133 測試補 OMMD_MODEL（D-064 起無預設模型）
c4d756534 D-070: 明示 --permission-prompts auto 不走分類器、auto 模式警告與拒絕訊息如實
```

## 本機測試（合入 main 45c9f6fa6 後）
- `cargo check --workspace --tests` 通過。
- `cargo test --workspace --no-fail-fast`：128 個 test result，1683 passed／13 failed。
  - D-070 相關全部通過：`loop_::auto_gate` 4 項、`setup::auto_mode_notice` 4 項、`sa133_unchecked_action` 7/7（含 d070_a／d070_b）。
  - 13 項失敗都是 `no model configured`，失敗的測試檔與 main 逐字相同（`git diff --quiet main` 已核對）：`cli/tests/d057_print_permission_mode.rs`（4）、`cli/tests/d060_max_tokens.rs`（3）、`model/tests/d060_max_tokens.rs`（2）、`sa202.rs`（2）、`sa202_interactive_tools.rs`（1）、`sa104_background_flow.rs`（1）。原因：D-064 拿掉預設模型，這些後進 main 的測試沒設 `OMMD_MODEL`，屬 main 既有問題，不在本任務範圍，未改。需另開單補 `OMMD_MODEL`，請 lead 裁決。
  - 用來佐證本次合併沒破壞 D-057：`OMMD_MODEL=moda cargo test -p oh-my-moda-cli --test d057_print_permission_mode` 4/4 ok（含 `d057_print_auto_mode_goes_through_classifier`）。

---

## 問題
- `loop_.rs` 的 Auto 分支在 `decide()` 回 Allow 後一律呼叫分類器，不看 `prompts`。settings `defaultMode="auto"` 時，明示 `--permission-prompts auto` 仍被分類器拒絕（triage 實測 `classifier_request_deny`），與啟動警告「all tool calls are auto-approved」矛盾。
- 未明示時，分類器拒絕或不可用的 tool_result 沒寫原因與覆寫方式；啟動時也沒說明由分類器判定。

## 修法
- 新檔 `crates/oh-my-moda-agent/src/loop_/auto_gate.rs`：`prompts == Auto` 時直接放行（deny 規則、sandbox、安全閘、工作目錄圍欄仍優先拒絕）；其餘走分類器。拒絕／不可用時，tool_result 寫明原因與覆寫方式（`--permission-mode bypassPermissions`／`acceptEdits`，或 `--permission-prompts auto`）。
- 新檔 `crates/oh-my-moda-cli/src/setup/auto_mode_notice.rs`：閘門套用後 mode=Auto 且 prompts≠Auto 時，stderr 印一行 note（不含 auto-approved），每個行程最多一次。
- 不改分類器 prompt（SA-180），不 revert D-058。

## 驗收條件
- A：settings `defaultMode=auto` ＋ `--permission-prompts auto -p`：不呼叫分類器，工具執行成功（`d070_a_*`）。
- B：settings `defaultMode=auto` ＋ `-p`、未明示：stderr 有分類器說明；拒絕時 tool_result 含原因與覆寫方式（`d070_b_*`）。
- C：deny 規則在 `--permission-prompts auto` 下仍優先（`d070_c_*`）。

## 已知（不在本項）
- `-p` 預設的 `note: --print is non-interactive; tool calls denied by default` 在 auto 模式下會與分類器 note 同時出現，文字不夠精確；屬 D-006／D-057 範圍，未改。

🤖 Generated with [Claude Code](https://claude.com/claude-code)
