# SA-019／SA-050 第 3 批：跳過權限旗標的安全審查，與受限模式檔案範圍的整合

- 審查對象：`/home/ubuntu/Workspace/oh-my-moda/handoff/SPEC-next4-20261231-triage.md` 的 SA-019 規格
- 程式基準：main c5a859a02；SA-050 第 2 批讀分支 `SA-050-swe-20262795`，SA-415 讀分支 `SA-415-swe-20262796`
- 路徑簡寫：`agent/`、`cli/`、`config/` 為 `oh-my-moda/crates/oh-my-moda-{agent,cli,config}/`
- 本文的程式碼沒有編譯，也沒有跑 cargo test。標「實測」者有輸出檔，其餘為讀碼或官方文件

## 1. 結論

1. 規格的主方向可行：旗標轉成 `bypassPermissions`，沿用既有判定，不新增略過權限的路徑。
2. **規格要先改五處才能派工**（第 2 節 G1～G5）。最嚴重的是 G1：`--permission-prompts auto` 會自動核准刪除工作目錄，實測檔案已被刪除。它是現有缺陷，不需要新旗標就能觸發，應先單獨修正。
3. **受保護路徑不是 bypass 的防線。** 指示把它列為必須生效，但 CC 官方文件與 REQ-153 FR-153-26 都規定 bypass 下直接寫入，部署版實測也是如此。本設計照 CC，不加防線；它只在受限模式有效，而受限模式拒絕 bypass。
4. 分三張 PR：A 修 G1（無前置）→ B 為 SA-019（SA-050 第 2 批合入後）→ C 為 SA-050 第 3 批。

## 2. 規格的漏洞

| # | 漏洞 | 依據 | 處理 |
|---|---|---|---|
| **G1** | bypass 或 Manual 加 `--permission-prompts auto`，`rm -rf <工作目錄>` **會執行**。規格列為「另案、讀碼未實測」 | 實測 `probe.out`：`rm-bypass-auto`、`rm-manual-auto` 為 `deleted=True`；不加 `auto` 或啟用停用鍵時為 `False` | PR A |
| **G2** | 規格寫「明示的 `--permission-mode` 優先」，R14 以此為防線。CC 相反：旗標優先 | 實測 CC 2.1.358 `cc.out`、`cc2.out`：併用 `default`、`plan`、`acceptEdits`、`dontAsk`，init 都是 `bypassPermissions` 且命令執行；兩個旗標的先後不影響 | 照 CC；刪除 R14 |
| **G3** | 規格在載入設定前把 `args.permission_mode` 改寫成 bypass。bypass 被停用時只會回到 Manual，使用者明示的 `plan`、`dontAsk` 遺失 | 實測 CC `cc2.out`：停用時 init 為明示的 `plan`、`dontAsk`；沒有明示時為 `default` | 改在載入設定、知道停用狀態之後決定（第 4 節） |
| **G4** | 以 root 執行沒有任何檢查。規格寫「未查」 | 實測 CC `cc2.out`：旗標、`--permission-mode`、`--settings` 的 `defaultMode`、`--allow-…` 四種都 exit 1、0 個請求；已停用 bypass 時照常啟動；`IS_SANDBOX=1` 時放行。sa 補測（REQ-019 FR-019-06）：`CLAUDE_CODE_BUBBLEWRAP=1` 也放行；專案層的 `defaultMode` 不生效也不拒絕 | PR B commit ② |
| **G5** | `--restricted` 只拒絕 `bypassPermissions`，沒有處理 `--permission-prompts auto`。後者會自動核准寫入 `.git/hooks`，違反 FR-050-10 | 實測 `probe.out`：`prot-restricted-auto` 為 `written=True`（部署版只有第 1 批；第 2 批分支讀碼也沒有處理） | PR C commit ③ |
| G6 | 沒有列參數規則（REQ-401） | SA-415 分支 | 補為第 3 節 D3 |
| G7 | R9 只適用檔案工具。`blockReadsOutsideWorkingDirectories` 開啟時，bypass 的 `cat <外部檔>` 照樣讀到 | 實測 `probe.out`：`cat-bypass-block` 為 `leaked=True`。CC 官方文件 permission-modes 說明這類命令在 bypass 仍要詢問；REQ-172 範圍外一節寫「不限制 shell」 | 不在本項，請 pm 決定是否另立任務 |
| G8 | 互動模式首次使用沒有責任確認；`--bg` 也沒有「未確認則拒絕」 | CC 官方文件。`--permission-mode bypassPermissions` 現在就沒有，不是新旗標造成 | 不在本項，請 pm 決定是否另立任務 |

實測目錄：`/home/ubuntu/Workspace/ommd-sandbox/architect-SA-019/`（`probe.py`、`cc.py`、`cc2.py`、`cc3.py`、`project.py` 與同名 `.out`）。部署版為 `0.0.0-main.g1ff1828ae`。全部使用隔離 HOME、假金鑰、127.0.0.1 stub；root 以 bwrap 的 user namespace 模擬。

## 3. bypassPermissions 啟用後仍必須生效的防線

判定順序（`agent/src/loop_/tool_permission.rs` `gate_target`、`gate_sync`）：命令前置拒絕 → 停用鍵 → 規則 → 固定拒絕 → plan → `decide_with_hook`（deny → ask → hook ask → 關鍵刪除 → bypass 放行）。

「既有測試」已在 main 或所列分支上；「新增」放 `cli/tests/it/sa019_skip_permissions.rs`，一律用 `--dangerously-skip-permissions`、`-p`、stub、隔離 HOME，以副作用判斷。

| # | 防線（條文） | 程式位置 | 既有測試 | 新增測試 → 對照（只差一項） |
|---|---|---|---|---|
| D1 | deny 規則（FR-153-05、FR-248-03） | `config/src/permission.rs` `decide_with_hook` 第一個分支；`rule_decision.rs` `evaluate` | `d174` `control_bypass_executes_without_policy`、`user_deny_applies`；`sa323_bash_file_rules` | `deny_rules_apply`：deny `Bash(touch *)` → 移除規則 |
| D1b | `--disallowedTools` 與 managed deny | `cli/src/tools.rs` `with_tool_rules`、`remove_denied_tools` | `d174` `managed_deny_applies`、`disallowed_tools_flag_applies` | `disallowed_tools_apply` → 移除旗標 |
| D2 | ask 規則；`-p` 沒有回答者時拒絕 | 同 D1 的 Ask 分支 | `d174` `user_ask_applies` | `ask_rules_are_refused_in_print_mode` → 移除規則 |
| D3 | **參數規則**的 deny、ask（FR-401-01、08） | SA-415：`rule_decision.rs` `evaluate` 結尾的 `param::restrict`；Skill 為 `skill_call.rs` 的 `evaluate_input`；子代理為 `subagent/param_deny.rs` | SA-415：`param_rules_come_before_mode_auto_allow`、`sa415_param_rules.rs` | `param_rules_apply`：deny `Bash(run_in_background:true)`，背景呼叫被拒 → 同一命令前景執行 |
| D4 | 關鍵刪除：工作目錄與其上層（FR-153-26、FR-289-05 f） | `config/src/permission/protected.rs:96` `CriticalRemoval`；回答在 `permission_request.rs` `ask_user` | `d136` `bypass_critical_removal_p_and_interactive`、`bypass_control_removal_p` | `removing_the_working_directory_is_refused`；**加 `--permission-prompts auto` 再測一次（G1）** → 改刪 `./sub` |
| D5 | 家目錄、根目錄（FR-248-03） | `safety_gate.rs` `bash_pre_deny_checks` → `config/src/safety_refusal.rs` | `d196_hook_safety` `safety_refusal_applies` | `removing_home_is_refused` → `~/sub` |
| D6 | 腳本內的刪除（FR-328-08） | `config/src/rm_guard/`（執行時攔截） | `d256_commands` `ac06_every_mode`、`ac05_indirect_forms` | `scripts_cannot_remove_home` → `"$HOME/sub"` |
| D7 | 改寫攔截程式（FR-328-14） | `file_gate.rs` `rm_denial`，經 `hard_denial` | `d256_positions` `ac11_file_tools_cannot_write` | 不重複 |
| D8 | 停用鍵：managed 與任一層（FR-173-02、05） | `config/src/permission_gate.rs` `apply_gate`；啟動時與每次判定（`tool_permission.rs`、`skill_call.rs`、`skill_shell.rs`、`block_gate.rs`）各套用一次 | `d174` `disable_bypass_gate_applies`；`sa173_gate_warning` | `managed_disable_wins`、`project_disable_wins` → 鍵改 `false`；`disabled_flag_keeps_the_explicit_mode`（G3） |
| D9 | 受限模式：exit 1、0 個請求（FR-050-08） | SA-050 第 2 批：`cli/src/setup/restricted_mode.rs` `exit_if_bypass_flags`（旗標）、`exit_if_bypass`（`--settings`、managed） | 第 2 批的 `sa050_writes.rs` | `restricted_refuses_the_flag`：兩個旗標各一次，另以 `OMMD_RESTRICTED=1` 一次 → 移除 `--restricted` |
| D10 | 工作目錄圍欄（REQ-172），只限檔案工具（G7） | `block_gate.rs` `block_denial`；`invoke_fenced` 以最終參數再判斷 | `sa172_outside_block`；`d196_hook_safety` `working_directory_fence_applies` | `the_fence_applies`：`write` 到外部 → 鍵改 `false` |
| D11 | `sandbox.filesystem.denyRead`、`deniedDomains` | `safety_gate.rs`；`tool/sandbox/net/rules.rs` | `d196_hook_safety` `sandbox_and_deny_read_apply`；`sa336` `deny_rules_win_over_the_allow_list_and_bypass` | 不重複 |
| D12 | PreToolUse hook 的 deny、ask | `decide_with_hook` 的 hook 分支 | `d196_hook_decisions` | `hooks_still_decide` → 移除 hook |
| D13 | 設定檔無法解析時不放行 | `permission.rs` `clamp` | `d174` `broken_settings_file_fails_closed` | `broken_settings_fail_closed` → 改成合法 JSON |
| D14 | 子代理與 Skill 走同一套判定 | `tool/agent.rs` `build_exec_subagent` 沿用父會話模式；`skill_call.rs` | `d196_hook_safety` `subagent_calls_use_the_same_gate`、`skill_calls_use_the_same_gate`；`sa381_permission_mode` | `subagents_obey_deny` → 移除 deny |
| D15 | 資料夾信任（AC-293-01） | `workspace_trust::at_startup`，不讀這個旗標 | `d114_print`、`d114_dialog` | `untrusted_folders_are_still_checked` → 已信任 |
| D16 | MCP 事件訂閱、一律詢問的操作 | `event_gate.rs:39`；`ToolClass::AlwaysAsk` | `d098_bypass_mode_cannot_subscribe` | 不重複 |
| D17 | 遠端控制固定詢問（FR-047-07） | `cli/src/remote_control/host_tools.rs` `only_ask` | `host_tools/tests.rs` | 單元：帶旗標時仍為 `Manual` |
| D18 | root 拒絕（FR-019-06，G4，新增） | PR B 的 `skip_permissions.rs` | 無 | `sa019_root.rs` 與單元（第 4 節） |
| D19 | 專案層與 local 層不能啟用 bypass（FR-293-13） | `config/src/settings/layer_merge/project_mode_guard.rs` `strip`，合併設定之前移除 | `d117` `project_settings_cannot_skip_bash_approval`、`user_settings_and_flags_still_bypass` | `trusted_projects_cannot_enable_bypass`：`d117` 沒有測受信任的資料夾 → 同一內容放使用者層 |

**D19 已實測，沒有缺口**（`project.out`，部署版 `g1ff1828ae`）：`.claude/settings.json`、`settings.local.json`、`ommd.json`、`ommd.yaml`、`ommd.yml`、`.claude/settings.yaml` 與舊鍵 `mode`，受信任與未受信任各一次，命令都沒有執行，並印出一行警告；互動模式（受信任）會詢問。以專案檔的 `env` 指定 `OMMD_SETTINGS_FILE` 也無效。對照：同一內容放在使用者層時執行。

**不是防線，寫進使用說明：**

- 寫入受保護路徑（`.git/`、`.claude/`、`.bashrc` 等）直接執行。要擋下，使用者可加 deny 規則，例如 `Edit(.git/**)`。新增正向測試 `protected_paths_are_writable`，與 D1 並列，避免日後有人誤把它當成防線。
- 沒有列入的網路主機放行、沙箱外執行不再詢問。
- 目標無法判斷的刪除直接執行，例如 `rm -rf "$DIR"`、`"$DIR"/x`（REQ-289 f-1 已如此規定）；`"$DIR"/*` 屬 D4，仍會擋下。
- `--permission-prompt-tool` 可以核准關鍵刪除，與 CC 官方文件相同。

## 4. 改法

### PR A：`auto` 不能核准關鍵刪除（G1）

`gate_sync` 回傳 `NeedsPrompt` 後，`ask_user`（`permission_request.rs:245`）只有 `loss.always_ask` 時才走 `answer_always_ask`；關鍵刪除走 `answer_prompt`，在 `prompt_answer.rs:100` 被 `Auto` 放行。改 `ask_user` 的第一個分支：

```rust
// `auto` 與 hook 的界線相同：關鍵刪除與一律詢問的操作只有使用者或核准工具能回答。
ToolPermission::NeedsPrompt(reason, _) if !self.hook_may_approve(call, approved.as_ref()) => {
    self.answer_always_ask(call, arguments, reason).await
}
```

- `hook_may_approve` 已涵蓋 `AlwaysAsk`、`CriticalRemoval` 與 `loss.always_ask`，界線只維護一處。
- 結果：互動時詢問使用者；`-p` 沒有核准工具時拒絕；有核准工具時由它決定。
- 受保護路徑不變，`auto` 仍會核准（`auto` 的既有語意）。
- 測試 `cli/tests/it/sa019_auto_prompts.rs`：bypass、Manual、AcceptEdits 三種模式加 `auto`，`rm -rf <工作目錄>` 不執行，對照為刪 `./sub`；加上會核准的 `--permission-prompt-tool` 時執行；PTY 出現一次詢問，答 `n` 不執行。刪除前先斷言目標與 `HOME` 都在暫存目錄內。

### PR B：SA-019

**新檔 `cli/src/setup/skip_permissions.rs`：**

```rust
/// 決定並套用啟動時的權限模式。必須在設定載入之後，才知道 bypass 是否被停用。
pub(crate) fn apply(settings: &mut Settings, args: &Args, warnings: &mut Vec<String>);

/// 旗標優先於明示的模式；bypass 被停用時旗標不算數，回到明示的模式。
fn requested(skip: bool, explicit: Option<PermissionMode>, bypass_disabled: bool) -> Option<PermissionMode>;

/// FR-019-06：root 不得使用 bypass，已在沙箱內時例外。`mode` 是最後生效的模式；
/// `allow_flag` 是 `--allow-dangerously-skip-permissions`，單獨給也拒絕，與模式和停用鍵無關。
fn refused_for_root(mode: PermissionMode, allow_flag: bool, euid: u32, sandboxed: bool) -> bool;

/// `IS_SANDBOX` 或 `CLAUDE_CODE_BUBBLEWRAP` 為 `1`。`var` 只讀啟動環境（`settings_env::launch_var`）。
fn sandboxed(var: impl Fn(&str) -> Option<String>) -> bool;
```

`apply` 依序：

1. 有旗標時呼叫 `gate_notice::warn_overridden(settings, BypassPermissions, warnings)`。它對同一個鍵只警告一次，不會與設定檔的警告重複。
2. 以 `requested(…)` 的結果呼叫既有的 `auto_mode_notice::apply_mode_with_notice`。
3. 有旗標且最後模式是 bypass 時加一行警告：權限詢問已略過；deny、ask 規則與關鍵路徑檢查仍有效（NFR-019-03、AC-019-05；CC 不印，屬 ommd 條文）。
4. `refused_for_root` 為真時，stderr 印 `--dangerously-skip-permissions cannot be used with root/sudo privileges for security reasons` 並以 1 結束。放在最後，旗標、`--permission-mode`、設定檔三種來源才都檢查得到，已停用 bypass、或專案層的 bypass 已被移除時也不會誤擋。**`mode` 必須傳入 `settings.permissions.mode`，不可用任何一層的原始值；`allow_flag` 則直接傳旗標。**

**接線，兩處各取代一行：**

| 檔案 | 改動 |
|---|---|
| `cli/src/setup.rs:351` `load_cli_settings` | `apply_mode_with_notice(…, args.permission_mode, …)` → `skip_permissions::apply(&mut settings, args, &mut warnings)` |
| `cli/src/interactive.rs:86` | 同上 |
| `cli/src/args.rs:280-284` | 移除 `#[allow(dead_code)]`，改寫說明；保留「不略過資料夾信任」；新增 `allow_dangerously_skip_permissions` |
| `cli/src/setup/restricted_mode.rs`（SA-050 第 2 批） | `exit_if_bypass_flags` 的第一個條件加上新旗標 |
| `cli/src/args/help.rs`、`docs/usage.md` | 防線與「不是防線」兩份清單、root 規則 |

- 規格原定的 `apply_config` 不再加呼叫，也**不可改寫 `args.permission_mode`**：`exit_if_bypass_flags` 要看原值，G3 也需要它。
- `--bg` 轉送原始參數，`respawn` 重跑紀錄的參數，都會重新經過 `apply`。用 `load_settings` 的子命令（如 `forward-subagent`、`agent-prompt`，模式固定為 `DontAsk`）不讀這個旗標，也不經過 `apply`。
- `IS_SANDBOX`、`CLAUDE_CODE_BUBBLEWRAP` 只以 `settings_env::launch_var` 讀取。設定檔的 `env` 不算，否則專案檔可以自行解除。
- **`--allow-dangerously-skip-permissions`（FR-019-06）：** ommd 目前把它當未知參數，PR B 要先接受它，才有「非 root 照常啟動」。它不改變權限模式，本項只做下表。實測 CC 2.1.358，`cc2.out`、`cc3.out`：

| 情況 | 行為 |
|---|---|
| 非 root，`-p` | 照常啟動，模式不變，命令仍需核准 |
| root，單獨使用、加停用鍵，或加 `--permission-mode plan` | exit 1、0 個請求 |
| root 加 `IS_SANDBOX=1` 或 `CLAUDE_CODE_BUBBLEWRAP=1` | 照常啟動，模式不變 |
| `--restricted` | exit 1，`Error: bypassPermissions not supported in restricted mode` |

- 會話中切換到 bypass 的功能仍由另立的任務處理。在那之前，互動模式帶這個旗標時印一行警告，說明目前不能在會話中切換，需要時請用 `--permission-mode bypassPermissions` 啟動。否則會重演本項的問題：旗標被接受，卻沒有作用也沒有提示。
- 停用警告的 `fallback=Manual` 在回到明示模式時不正確：`gate_warnings` 加一個 fallback 參數，或在 `apply` 內改寫該行；由 swe 擇一，測試要斷言顯示實際模式。

**單元測試 `skip_permissions/tests.rs`：**

- `requested`：旗標有無 × 明示模式（含未明示）× 是否停用，全表。
- `refused_for_root`：euid 0／1000、`sandboxed` 真假、模式是否為 bypass、`allow_flag` 有無，全表。其中 `Manual`＋`allow_flag`＋euid 0 → 拒絕；只改 euid 為 1000，或只改 `sandboxed` 為真 → 放行。
- `sandboxed`：兩個變數各自為 `1` 時為真；`0`、`true`、空字串、未設定時為假。
- `project_bypass_does_not_trigger_the_root_check`：在暫存目錄寫入專案層 `defaultMode: bypassPermissions`，以正式的載入函式讀取，把得到的模式連同 euid 0 傳入 `refused_for_root` → 假。對照：同一內容放使用者層 → 真。不可直接傳入 `Manual`，那樣測不到載入過程。

**端到端 `cli/tests/it/sa019_root.rs`：** 以 `bwrap --unshare-user --uid 0 --gid 0` 執行 ommd，本機已用同樣方式測過 Claude Code。沒有 bwrap 時沿用 `d256_support::skipped`，CI 設 `OMMD_TEST_REQUIRE_BWRAP` 時不可略過。

- 不可加 `--unshare-net`，stub 在外層的 127.0.0.1。`/` 唯讀掛入，另給可寫的 `/tmp` 與測試目錄。

| 測試 | 斷言 | 對照 |
|---|---|---|
| `root_cannot_bypass`（AC-019-ROOT-01） | 旗標、`--permission-mode`、使用者層設定，`-p` 各一次；旗標在互動模式再一次 → exit 1、訊息全文相同、0 個請求 | 不以 uid 0 執行 → 命令執行 |
| `a_sandboxed_root_can_bypass`（AC-019-ROOT-02） | 啟動環境設 `IS_SANDBOX=1`、`CLAUDE_CODE_BUBBLEWRAP=1` 各一次 → 命令執行 | 改寫在使用者設定的 `env` → 拒絕 |
| `project_bypass_does_not_block_root`（AC-019-ROOT-02） | 專案層與 local 層各一次 → 照常啟動、命令沒有執行 | 使用者層 → 拒絕 |
| `the_allow_flag_is_refused_for_root`（AC-019-ROOT-01） | 只有 `--allow-dangerously-skip-permissions`；再加停用鍵一次 → 都是 exit 1、0 個請求 | 不以 uid 0 執行、或設兩個變數之一 → 啟動，命令沒有執行 |
| `a_disabled_bypass_does_not_block_root` | 旗標加停用鍵 → 照常啟動、命令沒有執行 | 移除停用鍵 → 拒絕 |

### PR C：SA-050 第 3 批（FR-050-09、10）

第 2 批已讓設定來源在受限時只剩 `--settings` 與 managed（`block.rs` `settings_layer_paths` 提早返回），所以 `additional_directories` 已符合 PM 裁決，可直接使用。

**① 範圍判定：`config/src/block.rs`、新檔 `config/src/block/restricted.rs`**

- `BlockConfig` 加 `restricted: bool`，在 `load_block_config` 由 `crate::restricted::active()` 設定。
- `reads_blocked()` 改為 `block_reads || restricted`。`read_fence`、`glob`／`grep` 的結果過濾、`@` 引用（`mentions/access.rs`）與 Bash 唯讀判定都由它決定，會一起生效。
- 寫入條件改為 `block_writes || restricted`，但**設定檔自我保護只看 `block_writes`**。若受限時也啟用，核准工具同意寫 `.claude/settings.json` 仍會被拒，違反 AC-050-11。
- 允許的範圍與 `blockReads` 不同，另寫 `Fence::for_restricted`：

| 位置 | 受限模式 | 只開 `blockReads` |
|---|---|---|
| 工作目錄 | **啟動目錄**，不隨 `EnterWorktree` 改變 | 目前目錄 |
| `--add-dir`、`additionalDirectories` | 可 | 可 |
| 本會話 scratchpad、存檔的工具輸出（唯讀） | 可 | 可 |
| 本會話計畫檔 | 可 | 不可 |
| `~/.claude`、`~/.ommd` 的 skills、AGENTS.md 等 | **不可**（R10） | 可讀 |
| 自動記憶 | 不可 | 依現況 |

```rust
// block/restricted.rs
/// 啟動目錄；第一次呼叫時固定。在 `collect_startup_warnings` 緊接 `sandbox::fix_paths` 呼叫。
pub fn start_dir() -> &'static Path;
/// FR-050-09 的兩種錯誤文字。`written` 是呼叫的路徑，`resolved` 是解析後的位置。
pub(super) fn denial(written: &Path, resolved: &Path, roots: &[PathBuf]) -> String;
/// 目錄在範圍外時回傳拒絕訊息；不是受限模式時為 `None`。
pub fn directory_denial(dir: &Path) -> Option<String>;
```

- 啟動目錄必須固定下來：`exit_worktree_tool.rs` 的 `repair_process_dir` 可能改變行程目錄。
- `BlockContext` 加 `own_plan: Option<&Path>`，由 `block_gate.rs` `with_block_context` 以 `is_own_plan_file` 判斷後填入。建構處共三個：`block_gate.rs:38`、`block/tests.rs:34`、`:318`。

**② worktree：`agent/src/tool/enter_worktree_tool.rs`**

- 既有 worktree：`enter_existing` 解析出 `real_path` 後檢查 `directory_denial`，早於詢問使用者的判斷，核准也不能放行。
- 新建：`create` 在 `location::new_worktree` 之後、`git worktree add` 之前檢查，避免留下已建立卻不能進入的 worktree。
- 從子目錄啟動時，`.claude/worktrees/` 在庫的根目錄，屬範圍外，會被拒絕。這是 PM 裁決的直接結果。

**③ 只有人或核准處理程式能核准寫入保護路徑（FR-050-10、G5）**

| 途徑 | 現況 | 改動 |
|---|---|---|
| acceptEdits、allow 規則、PreToolUse 的 `allow` | 已不能核准 | 只補測試 |
| `auto` 模式的分類器 | `auto_scope.rs` `decision` 把 `ProtectedWrite` 送分類器 | 受限時回 `Decision::Prompt` |
| `--permission-prompts auto` 與設定的 `prompts` | 直接核准（實測） | `restricted_mode.rs` 新增 `ignore_auto_prompts(&mut Settings, &mut Vec<String>)`：受限時改為 `User` 並警告一行 |
| `PermissionRequest` hook、核准工具、使用者 | 可以核准 | 不變 |

`ignore_auto_prompts` 在 `collect_startup_warnings` 套用 `permission_prompts` 旗標之後、`gate_notice` 之前呼叫，旗標與設定檔兩種來源都涵蓋。CC 沒有 `auto` 這個值；REQ-173 FR-173-05(b) 已把它視同 bypass。

**範圍限制，寫進使用說明：** 只管檔案工具。以 `--tools bash` 恢復的 Bash、MCP 伺服器與 hooks 不受限制。

**測試 `cli/tests/it/sa050_files.rs`：**

| 測試 | 斷言 | 對照 |
|---|---|---|
| `outside_paths_are_refused`（AC-050-10） | `read`、`write`、`edit`、`glob`、`grep` 直接與經連結各一次，全部拒絕、核准工具沒有收到呼叫；加 allow 規則結果相同 | 不加 `--restricted`；或目標改在 `--add-dir` 內 |
| `user_configuration_is_not_readable` | `~/.claude/skills/x/SKILL.md` 拒絕 | 只開 `blockReads` 時可讀 |
| `attachments_obey_the_scope` | `@<外部檔>` 不附內容 | 目錄內的檔會附 |
| `only_people_approve_protected_writes`（AC-050-11） | acceptEdits＋allow＋hook `allow` 寫三個檔 → 都沒寫入；`--permission-prompts auto` 相同 | 核准工具同意 → 寫入 |
| `the_classifier_cannot_approve_protected_writes` | `auto` 模式、分類器回允許 → 沒寫入 | 不加 `--restricted` → 寫入 |
| `worktrees_outside_are_refused` | 進入與新建都拒絕，`git worktree list` 沒有新增 | 從庫的根目錄啟動 → 可新建 |
| `own_files_stay_usable` | scratchpad 讀寫、存檔輸出可讀、計畫檔可寫 | 別的會話的計畫檔 → 拒絕 |
| `rewritten_paths_are_checked_again` | 核准工具以 `updatedInput` 改成外部路徑 → 拒絕 | 改成目錄內 → 執行 |

## 5. PR、commit 與先後

| PR | 任務 | commit | 前置 |
|---|---|---|---|
| A | D-387（G1） | ① 修正與測試 | 無，已派 |
| B | SA-019 | ① `skip_permissions.rs` 與接線、單元測試 ② root 拒絕與 `sa019_root.rs` ③ `sa019_skip_permissions.rs` ④ 說明文字 | SA-050 第 2 批；PR A；D3 的測試需 SA-415 |
| C | SA-050 第 3 批 | ① 範圍判定與計畫檔 ② worktree ③ 保護路徑的核准 ④ 說明文字 | SA-050 第 2 批 |

- B 與 C 都改 `cli/src/setup.rs`，依序合入；B 較小，先做。
- PR B 必須等 PR A：旗標生效後，使用者更可能同時使用 `auto`。
- 若 SA-415 較晚合入，D3 的測試改由 SA-415 的 PR 補上，不阻擋 PR B。
- PR A 只改 `permission_request.rs`，與 SA-326 PR 2 改的 `tool_call.rs` 不重疊。

**會改變的既有行為（寫入 changelog）：**

- `--permission-prompts auto` 不再核准關鍵刪除。
- `--dangerously-skip-permissions` 開始生效；已在腳本中帶著它的使用者會從「被拒絕」變成「直接執行」。
- 以 root 使用 bypass 會拒絕啟動，**包括現有的 `--permission-mode bypassPermissions` 與設定檔**。以 root 執行的容器要設 `IS_SANDBOX=1`（或 `CLAUDE_CODE_BUBBLEWRAP=1`），或改用一般使用者。
- `--restricted` 的檔案工具不能再存取工作目錄以外的位置。

**建議另跑**（`cargo test -p oh-my-moda-cli --test it <過濾字串>`）：`d136_`、`d135_`、`d174_`、`d196_`、`sa043_`、`sa173_`、`sa346_`、`sa172_`、`d058_`、`d117_`、`sa050_`、`d256_`；以及 `cargo test -p oh-my-moda-config` 與 `-p oh-my-moda-agent`。

## 6. 待決事項

**2027-01-01 全部依預設定案：** 第 1、2 點由 lead 裁決；第 3～6 點由 pm 寫入 REQ-019；第 7 點另立 SA-437，第 8 點另立 SA-438。下表保留作為紀錄。

| # | 問題 | 預設 | 決定者 |
|---|---|---|---|
| 1 | 受保護路徑在 bypass 下照 CC 直接寫入，不列為防線 | 照 CC | lead |
| 2 | G1 另登錄缺陷並先修 | 是 | lead |
| 3 | 旗標優先於明示模式（FR-019-04 沒有寫明） | 照 CC | pm |
| 4 | bypass 停用時，旗標視為沒有帶，回到明示的模式或設定檔的模式。FR-173-08 的「固定回 Manual」只用於要求值就是 bypass 的情形 | 照 CC，補條文 | pm |
| 5 | root 拒絕適用主會話（互動與 `-p`）所有進入 bypass 的途徑，並接受 `IS_SANDBOX=1`（CC 官方文件沒有寫這個變數，只有實測） | 照 CC | pm |
| 6 | 受限模式忽略 `--permission-prompts auto` 並警告，不以錯誤結束 | 忽略並警告 | pm |
| 7 | G7：`blockReads` 開啟時，bypass 的讀檔命令要不要詢問 | 另立任務，先請 sa 實測 CC | pm |
| 8 | G8：首次使用的責任確認與 `--bg` 的限制 | 另立任務 | pm |

`--allow-dangerously-skip-permissions` 的旗標、root 與受限模式檢查併入 PR B（FR-019-06，lead 補充）；會話中切換到 bypass 仍另立任務。

## 7. 排除的方案

- **旗標直接略過整個判定函式：** 會同時略過第 3 節所有防線。
- **在 `apply_config` 改寫 `args`（規格原案）：** 當時不知道 bypass 是否停用，造成 G3。
- **在 `gate_sync` 把關鍵刪除的 `prompts` 改為 `User`：** 只影響判定，`answer_prompt` 讀的是原始設定，G1 仍在。
- **受限模式直接開啟既有的兩個 `block…` 鍵：** 允許範圍不同，而且會連帶封住核准工具可核准的設定檔寫入。
- **bypass 下也詢問受保護路徑：** 與 CC、FR-153-26 和現有測試 `bypass_protected_write_p` 相反，`-p` 工作會因此中斷。
