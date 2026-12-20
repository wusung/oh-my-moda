**Task ID:** D-070
**PR:** #509 https://github.com/wusung/oh-my-moda/pull/509
**分支：** D-070-swe-20261997
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/D-070-swe-20261997
**Head：** 99df6cde25d0cd45f549de8f3a8f3c60ae95490f
**標題：** D-070: 明示 --permission-prompts auto 不走分類器、auto 模式警告與拒絕訊息如實
**開立：** task_pr.py 2026-12-20 17:52:27（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
**Task ID:** D-070　**分支：** D-070-swe-20261997　**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/D-070-swe-20261997

## 本次修正（swe-20262028，退回原因：與 main 衝突，head fc2876e6c）
`git merge main`（272c639c1，不 rebase），合入 SA-117（accept-program 允許清單接上 Bash 權限閘門）等。
- **`agent/src/loop_.rs`**：唯一衝突在 `mod` 宣告（SA-117 `accepted_program_gate` vs 本任務 `auto_gate`）。兩者都保留，依字母序排列。
- 語意核對：SA-117 的 `accepted_program_gate::apply` 在 `decide()` 之前產生 `rule`；本任務的 `auto_gate::gate` 只在 `decide()` 回 Allow 且 mode=Auto 時介入。先後關係不變，deny 規則、圍欄、閘門仍優先。
- `scripts/module-baseline.json` 無衝突；`MODULE-LINT OK 456`（`loop_.rs` 1259 ≤ main 基準 1266）。
- 筆記：`docs/notes/swe/D-070.md`（新增 `## 2026-12-20 swe-20262028`）。

```
99df6cde2 D-070: 合入 main 解 loop_.rs mod 宣告衝突（保留 accepted_program_gate 與 auto_gate，依字母序）
fc2876e6c D-070: 合入 main 解衝突；auto 模式說明改用 D-057 閘門版 apply_permission_mode，-p 旗標套用後才決定說明
b42e7ba57 D-070: 合入 main 解 setup.rs mod 宣告衝突；sa133 測試補 OMMD_MODEL（D-064 起無預設模型）
c4d756534 D-070: 明示 --permission-prompts auto 不走分類器、auto 模式警告與拒絕訊息如實
```

## 本機測試（合入 main 272c639c1 後）
- `cargo check --workspace --tests` 通過。
- `cargo test --workspace --no-fail-fast`：130 個 test result，1717 passed／15 failed。
  - D-070 相關全部通過：`loop_::auto_gate` 4/4、`setup::auto_mode_notice` 4/4、`sa133_unchecked_action` 7/7（含 d070_a／d070_b）。
  - 13 項失敗是 `no model configured`，失敗的測試檔與 main 逐字相同（`git diff --quiet main` 已核對）：`cli/tests/d057_print_permission_mode.rs`（4）、`cli/tests/d060_max_tokens.rs`（3）、`model/tests/d060_max_tokens.rs`（2）、`sa202.rs`（2）、`sa202_interactive_tools.rs`（1）、`sa104_background_flow.rs`（1）。屬 main 既有問題（D-064 拿掉預設模型後這些測試未設 `OMMD_MODEL`），不在本任務範圍，未改。
  - 2 項 `sa201_paste_collapse`（PTY 逾時／prompt 未出現）屬全套併發負載下的時序問題；單獨重跑 `cargo test -p oh-my-moda-cli --test sa201_paste_collapse`：`ok. 4 passed; 0 failed`。測試檔與 main 相同。
  - 佐證合併未破壞 D-057：`OMMD_MODEL=moda cargo test -p oh-my-moda-cli --test d057_print_permission_mode` 4/4 ok。

---

## 問題
- `loop_.rs` 的 Auto 分支在 `decide()` 回 Allow 後一律呼叫分類器，不看 `prompts`。settings `defaultMode="auto"` 時，明示 `--permission-prompts auto` 仍被分類器拒絕（triage 實測 `classifier_request_deny`），與啟動警告「all tool calls are auto-approved」矛盾。
- 未明示時，分類器拒絕或不可用的 tool_result 沒寫原因與覆寫方式；啟動時也沒說明由分類器判定。

## 修法
- 新檔 `crates/oh-my-moda-agent/src/loop_/auto_gate.rs`：`prompts == Auto` 時直接放行（deny 規則、sandbox、安全閘、工作目錄圍欄仍優先拒絕）；其餘走分類器。拒絕／不可用時，tool_result 寫明原因與覆寫方式（`--permission-mode bypassPermissions`／`acceptEdits`，或 `--permission-prompts auto`）。
- 新檔 `crates/oh-my-moda-cli/src/setup/auto_mode_notice.rs`：閘門套用後 mode=Auto 且 prompts≠Auto 時，stderr 印一行 note（不含 auto-approved），每個行程最多一次。`-p`／app 入口在 `--permission-mode` 套用後（經 D-057 閘門版 `apply_permission_mode`）才決定說明。
- 不改分類器 prompt（SA-180），不 revert D-058。

## 驗收條件
- A：settings `defaultMode=auto` ＋ `--permission-prompts auto -p`：不呼叫分類器，工具執行成功（`d070_a_*`）。
- B：settings `defaultMode=auto` ＋ `-p`、未明示：stderr 有分類器說明；拒絕時 tool_result 含原因與覆寫方式（`d070_b_*`）。
- C：deny 規則在 `--permission-prompts auto` 下仍優先（`d070_c_*`）。

## 已知（不在本項）
- `-p` 預設的 `note: --print is non-interactive; tool calls denied by default` 在 auto 模式下會與分類器 note 同時出現，文字不夠精確；屬 D-006／D-057 範圍，未改。
- main 既有 13 項 `no model configured` 測試失敗需另開單補 `OMMD_MODEL`，請 lead 裁決。

🤖 Generated with [Claude Code](https://claude.com/claude-code)
