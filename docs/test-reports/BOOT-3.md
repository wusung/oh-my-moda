# BOOT-3 測試報告 — Claude Code hooks 相容（PreToolUse / Stop）＋ permissions.deny 執行

- Task ID: BOOT-3
- 實作分支：`BOOT-3-hooks-swe-1063`（worktree：/home/ubuntu/Workspace/oh-my-moda-wt/BOOT-3-hooks-swe-1063）
- 執行環境：Linux 7.0.0-44-generic，cargo test --workspace（debug profile）
- 執行日期：2026-12-05
- 執行者：swe-1063
- 對照：`handoff/BOOT-3-swe-1063.md`（含 2026-12-05 PM 追加 Scope 8 / A7）

## 實際執行的指令

```
cd /home/ubuntu/Workspace/oh-my-moda-wt/BOOT-3-hooks-swe-1063/oh-my-moda
cargo test --workspace            # 45 suites / 298 passed / 0 failed
cargo test -p oh-my-moda-cli --test boot3_hooks   # 10 passed
rg -i 'master_key|OMMD_AUTH_TOKEN|OMMD_API_KEY' crates --no-heading
```

## Workspace 測試總覽（真實輸出節錄）

- `cargo test --workspace`：45 個 `test result: ok` 行，合計 **298 passed / 0 failed**（僅既有 ignored）。
- 新增 e2e suite：`running 10 tests ... test result: ok. 10 passed; 0 failed`（約 0.08s）。
- 新增/修改的單元測試（agent crate）：`tool_pre_tool_use_hook_allow_executes_tool`、`test_pre_tool_use_hook_deny_blocks_tool_execution`、`test_pre_tool_use_hook_unexpected_failure_fails_closed`、`test_pre_tool_use_hook_stdout_deny_json_blocks_tool`、`test_settings_deny_rule_blocks_tool`、`test_settings_deny_rule_wins_over_auto_prompts`、`test_tool_invoke_failure_continues_loop`、`test_unknown_tool_continues_loop` 全數通過（agent crate suite 45 passed）。

## 環境與 fixtures（無真實金鑰）

- 所有 e2e 測試使用暫存 HOME（`/tmp/ommd-boot3-<tag>-<pid>-<ns>/home`）與暫存 work dir；`OMMD_MEMORY_DIR` 指向暫存目錄；`OMMD_SETTINGS_FILE` 被移除。
- settings.json fixture 全部為測試自建 JSON，**未複製真實 settings.json**。fixture 內的 `env`（僅 A1 用）只有 `{"UNRELATED_FLAG": "fixture-value"}` 占位符，無任何憑證、無 `OMMD_*` 值；其餘 fixture **完全沒有 env 段**。`permissions.deny` 僅在 A7 fixture 出現；A1 fixture 刻意**不含 permissions 鍵**（驗證缺 deny 仍可解析）。
- 模型端點一律為 127.0.0.1 mock（`start_scripted_mock`，ephemeral port）；`OMMD_AUTH_TOKEN=test-fake-token`（假值）。
- **例外（依 handoff A4 明文要求）**：A4 的 hook 指令內含 `OMMD_BASE_URL=http://127.0.0.1:4000`（真實 moda proxy），這是 hook 子行程繼承的環境；ommd 本體仍連 mock。port 4000 僅出現於該 hook 指令字串，測試不向 4000 發送任何 API 請求（ommd 的 model 流量全走 mock）。
- A4／A7 以臨時 git repo 驗證「指令未被執行」：`git init` + 一次 commit + 一個未提交改動；`git stash` 若被執行，工作區會變乾淨且 `git stash list` 非空；阻擋時兩者皆不成立。

## 驗收條件逐項對照

### Scope 1 / AC 前段：缺 `permissions.deny` 可解析
- 單元測試 `settings::tests::parses_claude_code_hooks_and_missing_permissions_deny`（既有，本次未更動語意）：settings JSON 缺 `deny`、含 top-level `hooks`/`model`/`env` 未知鍵 → 解析成功且 `permissions.deny` 預設空。PASS。
- e2e：A1 fixture 即無 `permissions` 區段，ommd 正常啟動並執行完整 tool loop。PASS。

### Scope 2 / 3：HooksSettings Claude Code 格式＋matcher 語意
- `HooksSettings` 現為 `#[serde(transparent)] { hooks: HashMap<String, Vec<HookMatcher>> }`；`HookMatcher{ matcher: String（預設 `*`）, hooks: Vec<HookCommand{ type（預設 `command`）, command }> }`。舊 `HashMap<String, Vec<String>>` 已移除（破壞性變更，見 commit 訊息）。
- Matcher：對（經 `claude_tool_name` 映射的）工具名做**正則 search**；`Write|Edit` 命中 `Edit`；`*`／缺省 matcher 全命中；無效 regex → stderr 警告且不匹配（不 panic）。單元測試涵蓋（`hook.rs`：`matcher_regex_search_semantics`、`invalid_matcher_matches_nothing`、`missing_matcher_defaults_to_star` 等）。

### A1 — PreToolUse exit 2 攔截＋缺 deny 可解析
- 實測（`a1_pretooluse_exit2_denies_bash_and_skips_execution`）：fixture 含 PreToolUse（matcher `Bash`，command `echo 已攔截 >&2; exit 2`）與缺 `permissions` 段、含未知鍵 `env.UNRELATED_FLAG`。
- 結果：`touch <marker>` **未執行**（marker 檔不存在）；exit code 0；mock 收到的第二次請求 body 含 `已攔截` 與 `is_error`；stdout 含「已攔截」（見下方「輸出斷言方式說明」）。PASS。

### A2 — matcher `Write|Edit` 不攔截 Bash
- `a2_write_edit_matcher_does_not_block_bash`：matcher `Write|Edit` + Bash 呼叫 → 指令執行、marker 存在。PASS。
- 對照：matcher `Bash` 攔截 Bash（A1）；matcher `Write|Edit` 攔截 Write（`a2_write_edit_matcher_blocks_write` → 檔案不存在、tool_result 含已攔截）。PASS。

### A3 — stdout deny JSON → 攔截，reason 進 tool_result
- `a3_stdout_json_deny_feeds_reason_to_model`：hook 指令輸出 `{"hookSpecificOutput":{"hookEventName":"PreToolUse","permissionDecision":"deny","permissionDecisionReason":"nope"}}`（exit 0）→ marker 不存在；第二次請求 body 含 `nope`。PASS。

### A4 — 真實 git-guard.sh
- `a4_real_git_guard_blocks_git_stash`：fixture 的 hook 指令為 `OMMD_BASE_URL=http://127.0.0.1:4000 bash /home/ubuntu/Workspace/oh-my-moda/scripts/hooks/git-guard.sh`；ommd 以該指令經 `sh -c` 執行；工具輸入為 `git stash`（ommd cwd = 臨時 git repo，含未提交改動）。
- 結果：`tracked.txt` 維持 `v2-dirty`（stash 未執行）；`git stash list` 為空；模型第二次請求 body 含「已攔截」（git-guard 的 deny reason 原文：「已攔截：禁止 git stash（AGENTS.md Git Worktree §7）…」）。PASS。
- 副作用如實記錄：git-guard 於**真實 repo** `/home/ubuntu/Workspace/oh-my-moda/docs/coordination/unexecuted-cmd.log` 追加一行 deny 記錄（guard 的設計行為；handoff A4 明文要求使用真實 script，無法避免）。ommd 本體未連 127.0.0.1:4000。

### A5 — Stop hook exit 2 → 重新提示；連續第 3 次強制結束
- `a5_stop_hook_blocks_twice_then_forced_stop`：Stop hook `echo stop-block >&2; exit 2`；mock 連續回 4 段純文字。模型共被呼叫 **3 次**（第 1、2 次被 block 後重問；第 3 次 stop_blocks=2 → 強制結束）。
- 斷言：exit 0；stderr 含 `Stop hook blocked` 與 `forcing stop`；stdout 含最後一則回覆「還沒做完 C」；第 2、3 次請求 body 皆含 `stop-block`（reason 作為 user message 回饋）。PASS。

### A6 — cargo test --workspace 全綠
- 見上：45 suites / 298 passed / 0 failed。全程 127.0.0.1 mock；未讀取、未輸出真實 `~/.claude/settings.json` 的 env 段；測試使用暫存 HOME。PASS。

### A7 — permissions.deny 實際阻擋（PM 追加）
1. **A7(1)** `a7_deny_rule_blocks_exact_command`：fixture 含 `permissions.deny: ["Bash(git stash)"]` ＋ 一個 exit-2 PreToolUse hook（刻意雙重防線；deny gate 先於 hook 執行）。ommd cwd = 臨時 git repo（未提交改動）。指令 `git stash` **未執行**（`tracked.txt` 維持 `v2-dirty`、stash list 空）；模型第二次請求 body 含 `命中 deny 規則` 與 `Bash(git stash)`（證明是 settings deny gate 生效，而非 hook）。PASS。
2. **A7(2a)** `a7_deny_bash_glob_blocks_any_bash`：`deny: ["Bash(**)"]` → `touch <marker>` 未執行（marker 不存在）；deny 訊息含 `命中 deny 規則`。PASS。
   **A7(2b)** `a7_deny_write_glob_blocks_write_but_not_bash`：`deny: ["Write(**)"]` → Write 被擋（檔案不存在）、Bash `touch <marker>` 照常執行（marker 存在）；Write 的 deny 訊息進入 tool_result。PASS。
3. **A7(3)** `a7_auto_prompts_do_not_override_deny`：`--permission-prompts auto` 下 `deny: ["Bash(git stash)"]` 仍生效（工作區維持 dirty、stash list 空、tool_result 含 `命中 deny 規則`）。缺 `deny` 鍵可解析由 A1 fixture 覆蓋（同一份缺 deny 的 settings 可啟動並完成完整 tool loop）。PASS。
4. **A7(4) 實測指令與 fixture 結構**：本報告「實際執行的指令」與「環境與 fixtures」兩節即為清單；fixture **不含** env 段（除 A1 的 `UNRELATED_FLAG` 占位符，值為非敏感字串 `fixture-value`）；marker/副作用不存在之證據即各測試內的 `assert!(!marker.exists())`／`assert_eq!(read_to_string(...), "v2-dirty\n")`／`stash_list == ""`。

## 輸出斷言方式說明（誠實聲明）

`ommd --print` 的 stdout 只輸出模型最終回覆文字，**不**輸出 tool_result 原文。因此「stdout 含已攔截」的斷言，依賴 mock 的最終腳本回覆包含「已攔截」字樣；**真正的攔截證據是：**
(a) marker/工作樹/stash list 的副作用不存在（指令未執行）；
(b) mock 捕獲的第二次請求 body（即 tool_result 經 wire 格式送回模型者）含拒絕理由原文與 `is_error`。
兩者皆已斷言；僅以 stdout 佐證者不計入攔截證據。

## 已知限制與備註

- PreToolUse deny 的訊息前綴為 `permission denied by settings: <Tool>(<arg>) 命中 deny 規則 "<rule>"`（settings deny gate）或 `Hook denied tool <tool>: <reason>`（hook deny）；兩者皆帶入 tool_result（is_error=true）。
- deny gate 在 tool dispatch 前執行，**先於** PreToolUse hook，亦先於 permission prompt 判斷；`BypassPermissions`（`--dangerously-skip-permissions`）維持既有語意（不執行 deny gate），與 handoff 一致。
- `permissions.allow` 未實作強制（handoff 明示不做）；allow 不覆蓋 deny。
- 無法解析的 deny 規則：載入期 `merge_and_validate` 剔除並逐條 stderr 警告（含規則原文、layer、來源路徑）；AgenticLoop 建構時亦有第二道 `warn_invalid_deny_rules` 警告；絕不靜默。
- Stop hook 上限 2 次後強制結束（第 3 次 block → stderr 警告 + 正常結束），已由 A5 實測。
- A4 副作用（git-guard 向真實 repo 的 unexecuted-cmd.log 追加一行）如上述。
- `git stash` 等限制字串僅出現於測試 fixture 與本報告；本機 shell 未執行任何被禁指令。

## Secret 掃描

`rg -i 'master_key|OMMD_AUTH_TOKEN|OMMD_API_KEY' crates --no-heading`：全部命中皆為 (a) 環境變數名稱本身、(b) 測試中的 `test-fake-token` 假值、(c) 既有錯誤訊息字串中的變數名；**無 `master_key` 命中、無真實憑證**。本次新增檔案僅 `crates/oh-my-moda-cli/tests/boot3_hooks.rs`（同上類型命中）。

## 結論

A1–A7 全數 PASS（A7 依 PM 2026-12-05 追加裁決執行）；Scope 1–7 完成（Scope 7 明示不在範圍）。`cargo test --workspace` 全綠（45 suites / 298 passed / 0 failed）。

## PR #1073

分支 BOOT-3-swe-20262737，head 173a16dcd44680983a4a8ec44695a6944b334af3，由 pr-merge.sh 以 merge commit 合入 main（f48d2969d56233e37c1fda7fefe4dff5d7d55e36）。

BOOT-3：PreToolUse 與 Stop hook 輸入補上會話檔路徑（REQ-004）。`PreToolUse` 與 `Stop` 的輸入新增 `transcript_path`（會話檔的絕對路徑），與 `PostToolUse` 相同；`Stop` 執行時，會話檔已含這一回合的提問與工具呼叫；`--no-session-persistence` 沒有會話檔，因此沒有這個欄位；hook 照常執行。

CI 判定：
```
RUN 52904519344 commit=173a16dcd44680983a4a8ec44695a6944b334af3 branch=BOOT-3-swe-20262737
JOB changes success
JOB repeat-d197 skipped
JOB fmt success
JOB lint success
JOB build-test success
JOB windows-build success
JOB scripts-e2e success
JOB deps success
JOB release-bin skipped
BASE 52894995468 failed=0
CI NOREGRESS run=52904519344 base=52894995468 known=0
```

Build PASS / Test PASS（必要 job 全部 success；沒有 FAILED，沒有 BASEFAIL，known=0）。oh-my-moda-hooks `--lib` 206 項通過（run 52903181117）；oh-my-moda-cli `boot3_` 13 項通過（run 52903363491）；`d202_` 26 項通過（run 52903637892）；`d196_` 49 項通過（run 52903926978）；`sa346_` 100 項通過（run 52904148388）。編譯檢查（hooks、agent、cli，含測試）與 `module_lint` 通過。

本機測試（PR 說明所列，收尾時未重跑）：CI 已判定，未重跑。

使用教學：docs/usage.md 已由 PR 本身更新（PreToolUse 與 Stop hook 輸入的 transcript_path 欄位說明），無額外新增。

備註：
- PR #1073 為 task PR，由 pr-merge.sh 以 gh pr merge 合併（不進 platform 批次），platform 僅執行收尾（報告、清理 worktree／分支、通知 lead）。
- commit 僅加指定檔案，未 git add ./-A/-u，未 -c user.name。
- 未改動 scripts／hooks／.claude／.github／AGENTS.md；無巢狀重複目錄、備份／暫存檔、衝突標記、憑證。

對應測試報告：docs/test-reports/BOOT-3.md
