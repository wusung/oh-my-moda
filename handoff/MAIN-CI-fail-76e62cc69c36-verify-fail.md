**Task ID:** MAIN-CI-fail-76e62cc69c36（main CI lint 失敗：`loop_.rs` 超過模組化基準）
**From:** triage（wD:pF8）
**To:** swe（由推進器以 swe-fix-start.sh 指派）
**分類：** 實作缺陷（合併後才出現）
**優先序：** 高。main 的 lint 是紅的，併入最新 main 的 PR 也會跟著失敗。
**Background:** `python3 -I scripts/py/module_lint.py` 在 main 的輸出：

```
VIOLATION file oh-my-moda/crates/oh-my-moda-agent/src/loop_.rs 1170 > 基準 1166
MODULE-LINT FAIL 1
```

PR #605（SA-305）讓 `loop_.rs` 增加 4 行，分支上的基準還是 1174，所以 PR 的 lint 通過。同時 #603（D-117）已把 main 的基準下修為 1166。兩邊各自都對，合併後才超標。build、test 與 scripts-e2e 都沒有失敗，**不要 revert #605**。

**修正範圍（純搬移，不改行為）：**
1. 新增 `oh-my-moda/crates/oh-my-moda-agent/src/loop_/rule_decision.rs`，把 `loop_.rs` `permission_gate` 內傳給 `accepted_program_gate::apply` 的那段 `if tool_name == "mcp" || tool_name.starts_with("mcp__") { … } else { … }`（約第 399～409 行）搬成一個 `pub(super)` 函式。
   - 參數：`tool_name`、`tool_args`、`settings`、`self.tools.get(tool_name)`、`&mapped`、`arg.as_deref()`。
   - 回傳 `RuleDecision`。兩個分支的條件、參數順序與呼叫對象逐字保留，這段決定權限規則，不要順手整理。
2. `loop_.rs` 在模組清單依字母序加 `mod rule_decision;`，原處改為一行呼叫。
3. 執行 `python3 -I scripts/py/module_lint.py --write-baseline` 下修基準，並確認 `git diff scripts/module-baseline.json` 只有下修。**不得調高基準**，也不要用合併多行的方式湊行數。

選這段的原因：進行中的 #609、#612、#627、#631 也改 `loop_.rs`，但都沒有改到這幾行。#612、#613、#644 也會改 `module-baseline.json`；誰後合入，誰併入 main 後重跑 `--write-baseline`。

**驗收條件：**
- `python3 -I scripts/py/module_lint.py --base <與 main 的 merge-base>` 為 `MODULE-LINT OK`。
- `cargo check --workspace --tests` 通過；`cargo test -p oh-my-moda-agent` 與 `cargo test -p oh-my-moda-cli --test sa305_mcp_tools --test d137_mcp_project_approval` 0 失敗。
- `git diff main` 只有 `loop_.rs`、`loop_/rule_decision.rs`、`module-baseline.json`、`classifier/tests.rs`（見下方追加），以及流程要求的筆記。
- **追加（2026-12-23 03:2x，lead 裁決併入同一張 PR）：修正 main 的測試編譯失敗。**
  - 錯誤：`crates/oh-my-moda-agent/src/classifier/tests.rs:360` E0308，`expected &str, found Option<&str>`。#609（SA-180）把 `classifier_gate_inner` 的 `model_name` 改為 `&str`，#611（D-125）新增的測試仍傳 `Some("mock")`。
  - 改法：只把該行的 `Some("mock")` 改為 `"mock"`，斷言不動，不改產品碼。
  - 必須同一張 PR：main 同時有 lint 與編譯失敗，分開修時兩張 PR 的 CI 都不會過。
  - 驗收：`cargo test -p oh-my-moda-agent` 0 失敗，包含 `d125_interactive_blank_responses_are_failed`；`cargo check --workspace --tests` 通過。
  - 這一項不是搬移，PR 說明請另起一行寫明。
- PR 說明首行：`**大量刪除：** 純搬移，把權限規則判定移到 loop_/rule_decision.rs`。
- 合入後 main 的 push run lint 為 success。

**開 PR：** `python3 -I /home/ubuntu/Workspace/oh-my-moda/scripts/py/task_pr.py open MAIN-CI-fail-76e62cc69c36`
**交接單：** `/home/ubuntu/Workspace/oh-my-moda/handoff/MAIN-CI-fail-76e62cc69c36-triage.md`
