# BOOT-3 QA 自審 — Claude Code hooks 相容（PreToolUse / Stop）＋ permissions.deny 執行

- Task ID: BOOT-3
- 審核者：swe-1063（自審；獨立抽審依 AGENTS.md §4.2 D 由 lead 執行）
- 日期：2026-12-05
- 對照文件：`handoff/BOOT-3-swe-1063.md`（含 2026-12-05 PM 追加 Scope 8 / A7）
- 測試證據：`docs/test-reports/BOOT-3.md`（`cargo test --workspace` 45 suites / 298 passed / 0 failed）

## 逐項對照

### Scope（Scope 1–7 ＋ PM 追加 Scope 8）

| 項 | 要求 | 結果 | 證據 |
|---|---|---|---|
| S1 | `PermissionsSettings.allow/deny` 補 `#[serde(default)]`＋單元測試（缺 deny/allow、含未知鍵） | ✅ | `settings.rs` 兩欄位 `#[serde(default)]`；`parses_claude_code_hooks_and_missing_permissions_deny`（含 top-level `hooks`/`model`/`env` 未知鍵）PASS |
| S2 | `HooksSettings` 改 Claude Code 格式；舊格式移除 | ✅ | `HooksSettings{ #[serde(transparent)] hooks: HashMap<String, Vec<HookMatcher>> }`、`HookMatcher{ matcher=預設"*", hooks }`、`HookCommand{ type=預設"command", command }`；舊 `HashMap<String,Vec<String>>` 已刪；破壞性變更寫入 commit 訊息 |
| S3 | matcher＝對（映射後）工具名 regex search；`Write|Edit` 命中 `Edit`；`*`/缺省全命中 | ✅ | `hook.rs::matcher_matches`（regex search、無效 regex→不匹配+stderr 警告、無 matcher→`*`）；e2e `a2_write_edit_matcher_*` |
| S4 | PreToolUse：dispatch 前執行；stdin 含 hook_event_name/tool_name/tool_input/session_id/**cwd**；exit0 放行、exit2 攔截、stdout deny JSON 攔截、其餘非零→fail-closed；攔截時 tool 不執行、tool_result is_error=true 回饋模型、hook deny 不受 auto 覆蓋 | ✅ | `loop_.rs` 兩條路徑（run / run_streaming）皆在 dispatch 前呼叫 `run_pre_tool_use`；stdin JSON 含 `cwd`（= 行程 cwd）；A1（exit 2）、A3（stdout deny JSON）、fail-closed 單元測試（exit 1）、marker 不存在＋tool_result is_error 皆斷言通過 |
| S5 | Stop：session 結束前執行；exit 2 或 stdout `{"decision":"block"}` → reason 作為 user 訊息重送；>2 次強制結束＋stderr 警告；其他非零→警告並正常結束 | ✅ | `loop_.rs` 兩條路徑 `run_stop`；A5（exit 2 路徑，3 次呼叫後強制結束＋stderr 警告）；JSON 決策路徑與 warn 路徑有單元測試（`hook.rs` Stop 測試） |
| S6 | `--print` 與互動路徑皆經此路徑；bypass 語意不變 | ✅ | `Agent::run` 與 `Agent::run_streaming`（互動模式走 streaming）皆含 deny gate＋hook；`--print` 路徑 = `Agent::run`；e2e 走 `--print`。`PermissionMode::BypassPermissions` 明確跳過 deny gate（`--dangerously-skip-permissions` 語意不變） |
| S7 | 不做 SessionStart/Notification/逾時設定/async hooks/agents | ✅ | 未實作；hook 逾時固定 30s（`HOOK_TIMEOUT`） |
| S8 | deny 規則執行：`Tool(pattern)` 語法、`**`/前綴 glob/精確、主參數比對（Bash→command、Write/Edit/Read→path）、裸工具名＝`Bash(**)`；多條任一命中即擋；deny 優先於 auto/acceptEdits/manual/dontAsk；bypass 不擋；無 allow 強制；無效規則逐條 stderr 警告並跳過 | ✅ | `permission_rules.rs::{parse_rule_parts, glob_match, rule_matches, deny_rule_violation, invalid_deny_rules}`；`loop_.rs` deny gate（dispatch 前、先於 permission prompt）；A7 全部實測；`warn_invalid_deny_rules`（AgenticLoop 建構時）＋ CLI 啟動 `warning_lines()` 雙重警告 |

### 驗收條件（AC/A 系列）

| AC | 要求 | 結果 | 證據 |
|---|---|---|---|
| A1 | 暫存 HOME、hooks PreToolUse(exit 2)＋缺 deny 的 settings → 指令未執行＋輸出含「已攔截」 | ✅ | `a1_pretooluse_exit2_denies_bash_and_skips_execution`：marker 不存在、exit 0、stdout 含「已攔截」；真正的攔截證據為 marker 不存在＋捕獲的第二次請求 body 含 `已攔截` 與 `is_error`（見測試報告「輸出斷言方式說明」） |
| A2 | `Write|Edit` 不攔 Bash；`Bash` 攔 Bash | ✅ | `a2_write_edit_matcher_does_not_block_bash`／`a2_write_edit_matcher_blocks_write`／A1 |
| A3 | stdout deny JSON → tool_result 含 `nope` | ✅ | `a3_stdout_json_deny_feeds_reason_to_model`（marker 不存在、captured body 含 `nope`） |
| A4 | 真實 git-guard.sh（`OMMD_BASE_URL=http://127.0.0.1:4000` inline）→ exit 0＋stdout deny＋已攔截；tool 不執行；模型收到含已攔截的 tool_result | ✅ | `a4_real_git_guard_blocks_git_stash`：工作樹維持 dirty、stash list 空、captured body 含「已攔截」 |
| A5 | Stop exit 2 → 重問；第 3 次 block → 強制結束＋stderr 警告 | ✅ | `a5_stop_hook_blocks_twice_then_forced_stop`：恰 3 次模型呼叫、stderr 含 `Stop hook blocked`＋`forcing stop`、stdout 含最終回覆 |
| A6 | `cargo test --workspace` 全綠；假端點；不讀真實 settings env | ✅ | 45 suites / 298 passed / 0 failed；全 127.0.0.1 mock；e2e 全暫存 HOME；secret scan 無真實憑證 |
| A7-1 | `deny:["Bash(git stash)"]`＋PreToolUse fixture → `git stash` 未執行、模型收到拒絕訊息 | ✅ | `a7_deny_rule_blocks_exact_command`：工作樹 dirty 不變、stash list 空、captured body 含「命中 deny 規則」與 `Bash(git stash)` |
| A7-2 | `Bash(**)` 全擋；`Write(**)` 擋 Write 放行 Bash | ✅ | `a7_deny_bash_glob_blocks_any_bash`；`a7_deny_write_glob_blocks_write_but_not_bash` |
| A7-3 | 缺 deny 仍可解析（A1）；`--permission-prompts auto` 不覆蓋 deny | ✅ | A1 fixture；`a7_auto_prompts_do_not_override_deny`（auto 下工作樹仍 dirty、stash list 空） |
| A7-4 | 報告列出實測指令、fixture 結構（不含 env 段值）、marker 不存在證據 | ✅ | `docs/test-reports/BOOT-3.md`「實際執行的指令」「環境與 fixtures」「A7」節 |

## 與 Claude Code 語意的一致性檢查

- matcher 為 regex **search** 而非 fullmatch（`Write|Edit` 命中 `Edit`）——與 Claude Code 一致。
- PreToolUse deny 的三種路徑（exit 2／stdout `permissionDecision:"deny"`／其他非零 fail-closed）與 Claude Code 文件一致；deny 的 `permissionDecisionReason` 進 tool_result。
- deny 規則先於 hook 與 permission prompt 執行；`BypassPermissions` 不受 deny 管制（handoff 明定，與 Claude Code 的 bypass 語意對應）。
- `cwd` 置於 hook stdin JSON 且必填（git-guard 依此判斷 main/develop/其他）——A4 實測確認 git-guard 實際被觸發並 deny。

## 已知限制與技術債（如實記錄，非缺陷）

1. **deny gate 先於 hook 執行**：同一 tool call 若同時命中 settings deny 與 PreToolUse hook，先回 settings deny（訊息為 `permission denied by settings: … 命中 deny 規則 …`）。這是本實作選擇的順序（settings 為靜態策略、優先於 shell 腳本），handoff 允許「hook 之前或之後皆可」。
2. **stdout deny 的輸出斷言**：`--print` 不列印 tool_result 原文，「輸出含已攔截」以 mock 腳本的最終回覆承擔；真正證據為 marker 不存在＋捕獲的請求 body（見測試報告「輸出斷言方式說明」）。
3. **A4 副作用**：git-guard 依設計向真實 repo 的 `docs/coordination/unexecuted-cmd.log` 附加一行 deny 記錄（A4 明文要求使用真實 script）。
4. **`env` 段**：fixture 僅 A1 含占位旗標 `UNRELATED_FLAG=fixture-value`，其餘無 `env`；未放入任何憑證。
5. **無效 deny 規則雙保險**：載入期（`merge_and_validate` 剔除＋`warning_lines`）＋ `AgenticLoop` 建構期（`warn_invalid_deny_rules`）；兩處皆含規則原文，不靜默。
6. Hook 逾時固定 30s（handoff Scope 7：不做可配置逾時）；timeout → fail-closed deny。
7. allow 清單不強制（handoff 明示）；deny 優先於 allow 無議題（allow 不參與強制）。
8. 單元測試中的 `CountingTool` 名為 `bash`（小寫）以對映 Claude Code 工具名映射；實際 ommd 內建工具本就是小寫。

## 結論

BOOT-3（含 PM 追加 Scope 8 / A7）全部驗收條件達成；`cargo test --workspace` 全綠。無未解決的阻斷問題。`--print` 與互動路徑共用同一 AgenticLoop，hook/deny 行為一致；bypass 語意未變動。

## PR #1073

- ✅ Review：PASS（PR-1073-review.md，head 173a16dcd44680983a4a8ec44695a6944b334af3；靜態審查，未自行執行 cargo）
- ✅ Merge-guard：由 pr-merge.sh 在合併前檢查，PR MERGED #1073 f48d2969d56233e37c1fda7fefe4dff5d7d55e36
- ✅ CI：`CI NOREGRESS run=52904519344 base=52894995468 known=0`

內容：BOOT-3（與 PR #1073）。PreToolUse 與 Stop hook 輸入補上會話檔路徑（REQ-004）。`PreToolUse` 與 `Stop` 輸入新增 `transcript_path`（會話檔絕對路徑）；`oh-my-moda-hooks/src/hook.rs` 新增 `HookPaths<'a>`（scratchpad_dir + transcript_path），`run_pre_tool_use` 最後參數改為 `paths: HookPaths<'_>`，`StopInput.scratchpad_dir` 改為 `paths: HookPaths<'a>`；`loop_/pre_tool_hook.rs` 與 `loop_/stop_hook.rs` 從 `history_recorder.transcript_path()` 取路徑並傳入，與 `post_tool_hook.rs` 第 77 行同一取法；`--no-session-persistence` 時兩輸入無 `transcript_path`、`session_id` 仍在、兩 hook 皆執行。新增 `tests/it/boot3_hook_transcript.rs` 並已依字母序註冊於 `tests/it/main.rs`。

CI：head 173a16dcd 已於本 PR 內通過（oh-my-moda-hooks `--lib` 206 項、boot3_ 13 項、d202_ 26 項、d196_ 49 項、sa346_ 100 項；hooks/agent/cli 含測試編譯與 module_lint OK），故不以「測試未跑」作 FAIL 理由。

自動檢查確認無巢狀重複目錄、備份／暫存檔、衝突標記、scripts／hooks／.claude／.github／AGENTS.md 改動、資源類路徑或憑證。

備註：
- docs/usage.md 僅補充 transcript_path 欄位說明；docs/notes/swe/BOOT-3.md 為 swe 筆記，非驗收條件，不影響判定。
- hook 腳本 unexecuted-cmd-guard.sh 讀取 ommd 會話檔格式的修正不在本 PR（歸 pr/unexecuted-cmd-guard-ommd），兩邊合入後才重做驗收，與 PR 說明「不在本 PR」一致。

✅ Review PASS

## Merge-guard（pr-merge.sh）

- pr-merge.sh 以 merge commit 合併 PR #1073（f48d2969d562）

✅ 合併執行：PR MERGED

## CI 結論（ci-result.sh --pr 1073）

- RUN: 52904519344，commit 173a16dcd，branch BOOT-3-swe-20262737
- BASE: 52894995468，failed=0
- changes: success；repeat-d197: skipped；fmt: success；lint: success；build-test: success；windows-build: success；scripts-e2e: success；deps: success；release-bin: skipped

✅ CI NOREGRESS run=52904519344 base=52894995468 known=0，無 FAILED／BASEFAIL，known=0。

## 綜合結論

PR #1073（BOOT-3）合入 main 已完成，CI 與 Review 均為 PASS，platform 收尾報告已產出。

