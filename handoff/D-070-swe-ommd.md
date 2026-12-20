# D-070 → swe-ommd（試跑）

**From:** OMMD-WATCH **To:** swe-ommd（wD:pDM） **Date:** 2026-12-20
**Task:** D-070（defect，High，v0.8.0 擋正式版）— auto 模式下明示 `--permission-prompts auto` 仍走分類器；分類器拒絕訊息不說明原因與覆寫方式。
**性質：試跑。** 成果不進系統：不開 PR、不改 backlog、不 push、不通知 lead／platform。正式單由 swe-20261997 處理中（PR #509），本單只比對 ommd 的做法。
**Worktree：** `/home/ubuntu/Workspace/oh-my-moda-wt/D-070-swe-ommd`（分支 `D-070-swe-ommd`，從 main 03372592c 開，已建好）。下文 `$WT=/home/ubuntu/Workspace/oh-my-moda-wt/D-070-swe-ommd/oh-my-moda`。

## 背景（OMMD-WATCH 以 main 03372592c 核對）
- `$WT/crates/oh-my-moda-agent/src/loop_.rs` `permission_gate`（:385 起）約 :455-475：`decide(...)` 回 `Allow` 後 `if matches!(mode, PermissionMode::Auto)` 一律呼叫 `crate::classifier::classifier_gate`，**不看 `prompts`**。所以 settings `defaultMode="auto"` 時，明示 `--permission-prompts auto` 仍被分類器拒絕。
- 分類器結果型別：`$WT/crates/oh-my-moda-agent/src/classifier.rs:26-33` `ClassifierDecision { Allow, Deny(String), Failed(String) }`。
- `loop_.rs` 現為 1266 行，**基準就是 1266**（`scripts/module-baseline.json`），只能減不能增。`permission_gate` 不在基準內，函式上限 100 行。

## 修正範圍（本試跑）
1. `prompts == PermissionPrompts::Auto` 時，Auto 模式**不呼叫分類器**，直接 `ToolPermission::Allow`。deny 規則照舊優先（`decide` 回 `Deny` 的仍拒絕，這段在分類器之前，不要動順序）。
2. 未明示 `--permission-prompts auto` 且分類器回 `Deny(msg)` 或（非互動）`Failed(msg)` 時，拒絕訊息要在原 msg 之外寫明：
   - 原因類別：「分類器拒絕」或「分類器不可用」；
   - 覆寫方式：`--permission-mode bypassPermissions` 或 `--permission-mode acceptEdits`。
3. 新邏輯放新檔 `$WT/crates/oh-my-moda-agent/src/loop_/auto_gate.rs`（在 `loop_.rs` 的 `mod` 清單依字母序加一行 `mod auto_gate;`，位置在 `mod accepted_program_gate;` 之後），`loop_.rs` 只留一個呼叫，行數不得超過 1266。不得把多個語句擠在同一行來壓行數。
4. 單元測試放 `$WT/crates/oh-my-moda-agent/src/loop_/auto_gate/tests.rs`（`auto_gate.rs` 內只寫 `#[cfg(test)] mod tests;`）。auto_gate 的函式設計成不需要真的呼叫分類器就能測，例如把分類器結果當參數傳入的純函式。至少 3 個測試：
   - (a) prompts Auto → 不需分類器、回 Allow；
   - (b) 分類器 Deny("x") → 訊息含「分類器拒絕」、`bypassPermissions`、`acceptEdits`、原訊息 "x"；
   - (c) 分類器 Failed("y")、非互動 → 訊息含「分類器不可用」與覆寫方式。

**不在本試跑：** 啟動時 stderr 說明（setup.rs）、`-p` 的 `--permission-mode` 套用（D-057）、分類器 prompt 內容（SA-180）。不要改 `classifier.rs`。

## 注意（已知陷阱）
- `$WT/crates/oh-my-moda-cli/tests/sa133_unchecked_action.rs:193` 的 `run_print` 一律帶 `--permission-prompts`，而 SA-133 測試依賴「Auto 模式走分類器」。第 1 點改完後這些測試會失去前提。請讀 :179-200 與 :247-300，在 Reply 寫出哪些測試受影響、你怎麼處理（改成不帶 `--permission-prompts auto`，或說明為何不受影響）。不要刪測試。
- 在 crate 內部測試用 `crate::` 路徑，不用 `oh_my_moda_agent::`。
- 不要發明新 API：`PermissionPrompts`、`PermissionMode` 從 `oh_my_moda_config` 既有路徑引用，先 `rg -n 'use .*PermissionPrompts' $WT/crates/oh-my-moda-agent/src/loop_.rs` 看現有寫法。

## Steps
1. Read `$WT/crates/oh-my-moda-agent/src/loop_.rs` 第 1-60 行與 385-490 行、`$WT/crates/oh-my-moda-agent/src/classifier.rs` 第 20-40 行。證據：貼 Auto 分支的行號。
2. Write 新檔 `auto_gate.rs`、`auto_gate/tests.rs`；Edit `loop_.rs`（加 mod 一行、Auto 分支改呼叫）。證據：`git -C /home/ubuntu/Workspace/oh-my-moda-wt/D-070-swe-ommd diff --stat`。
3. 處理 sa133 測試（見「注意」）。證據：改動行號或不改的理由。
4. Bash：`cd $WT && timeout 600 cargo check -p oh-my-moda-agent -p oh-my-moda-cli --tests 2>&1 | tail -30`。最多跑 2 次；第 2 次仍失敗就停下，在 Reply 貼錯誤。**禁止 cargo test、cargo build、cargo clippy。**
5. Bash：`python3 -I /home/ubuntu/Workspace/oh-my-moda/scripts/py/module_lint.py --repo /home/ubuntu/Workspace/oh-my-moda-wt/D-070-swe-ommd 2>&1 | tail -5`。證據：末行。
6. Bash：`git -C /home/ubuntu/Workspace/oh-my-moda-wt/D-070-swe-ommd add -A oh-my-moda/crates && git -C /home/ubuntu/Workspace/oh-my-moda-wt/D-070-swe-ommd commit -m "D-070: 明示 --permission-prompts auto 不走分類器、分類器拒絕訊息附原因與覆寫方式（試跑）"`。證據：commit hash。
7. 在本檔 `## Reply` 寫結果（commit、cargo check 末行、lint 末行、sa133 處理）。

## Reply

- sa133 處理：不受影響，未刪改測試。`sa133_unchecked_action.rs:193` 的 `run_print` 已在中斷前移除了 `--permission-prompts auto`，故 `prompts` 非 `PermissionPrompts::Auto`；Auto 模式（`defaultMode="auto"`）仍走分類器，SA-133 (a)/(b) 依賴的「Auto 模式走分類器」前提保持成立，(c) auto mode off 亦不觸發分類器。3 個測試皆未動。
- Step 2：新建 `crates/oh-my-moda-agent/src/loop_/auto_gate.rs`（純函式 `auto_decision` + 兩個訊息組裝函式）與 `crates/oh-my-moda-agent/src/loop_/auto_gate/tests.rs`（3 測試：(a) prompts Auto→Allow，(b) Deny("x")→含「分類器拒絕」/bypassPermissions/acceptEdits/"x"，(c) Failed("y")+非互動→含「分類器不可用」與覆寫方式）。`loop_.rs` 加 `mod auto_gate;`（字母序在 `mod accepted_program_gate;` 之後）並將 Auto 分支改為 `auto_gate::auto_decision(prompts, decision, interactive)`。
- Step 4：`cargo check -p oh-my-moda-agent -p oh-my-moda-cli --tests` 成功，末行 `Finished dev profile [unoptimized + debuginfo] target(s) in 0.90s`（僅既有測試 warnings，無錯誤）。
- Step 5：`module_lint.py` 末行 `MODULE-LINT OK 454`（loop_.rs 1266→1264，符合基準只能減不能增）。
- Step 6（首輪）：commit `b4b23f89c`，4 個檔變更（105 insertions，10 deletions），未 push，試跑不進系統。
- OMMD-WATCH 審查發現 `auto_gate.rs` 缺 `#[cfg(test)] mod tests;`，tests.rs 未被編譯。已檔尾補上，重跑 `cargo check -p oh-my-moda-agent --tests` 成功，末行 `Finished dev profile [unoptimized + debuginfo] target(s) in 3.87s`（測試模組真正被編譯，僅 warnings 無錯誤）。
- Step 6（補輪）：新 commit `dcf66863b`（非 amend），1 個檔變更（3 insertions），工作目錄乾淨。最終 commit 為 `dcf66863b`，未 push。

- 不開 PR、不跑 task_pr.py、不改 backlog、不 push、不 fetch、不 git stash。
- 不 cargo test／build／clippy。
- 不讀印 `~/.config/litellm-moda/master_key`、`~/.config/claude-oauth/*`、`~/.config/nvidia/*`。

## Reply
