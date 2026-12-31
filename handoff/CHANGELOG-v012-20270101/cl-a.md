# changelog v0.12.0「不相容與行為變更」前半稽核（docs/changelog.md 第 5～71 行）

- 比對範圍：v0.11.0-rc.3 對 main。僅靜態閱讀原始碼，未執行 cargo／ommd。
- file:line 前綴：`oh-my-moda/crates/`；`…/` 表示前綴同任務的 crate 路徑。
- 第 5～8、43～45、54～56 行為標題或空行，不列。
- 問題行號：19、20、21、23（9～23 段）；25、26、27、31、39、42（24～42 段）；48、51、53、64、66、67、70（46～71 段）。

| 行號 | 任務 ID | merge hash | 原始碼 file:line | 分類 | 結論 |
|---|---|---|---|---|---|
| 9 | SA-322 | 21987577b | oh-my-moda-config/src/path_rules/sources.rs（`origin`）、path_rules/parse.rs:121 | 不相容 | 正確。rc.3 單一斜線規則以檔案系統根目錄為起點 |
| 10 | SA-322 | 21987577b | oh-my-moda-config/src/path_rules/parse.rs:121、uses.rs:108-126 | 不相容 | 正確 |
| 11 | SA-322 | 21987577b | …/path_rules/sources.rs（`is_suspect`、`source`）、uses.rs:117、advice.rs:86-100、tool_rules.rs:72 | 兩者（deny 範圍變窄） | 正確 |
| 12 | SA-322 | 21987577b | …/path_rules/parse.rs:91-106、matcher/exceptions.rs | 不相容 | 正確（只重新開放同一來源中排在前面的相對 deny／ask） |
| 13 | SA-336 | af711fb9c、036c12938、be91c5416 | oh-my-moda-agent/src/tool/sandbox/bwrap.rs:177-181、net/seccomp.rs:30,153、net/launcher.rs:70-73、net/setup.rs:62 | 兩者 | 正確（Linux 沙箱） |
| 14 | D-229 | def5d868c | oh-my-moda-agent/src/tool/sandbox.rs:262-269；oh-my-moda-cli/src/setup/sandbox_notice.rs:25-31 | 兩者 | 正確 |
| 15 | D-237 | b47398ad1 | oh-my-moda-agent/src/tool/sandbox/policy/listed.rs；oh-my-moda-config/src/block.rs:187-190、permission/scope.rs:19-21 | 兩者 | 正確 |
| 16 | D-272 | 732f8dcaa | oh-my-moda-config/src/permission/readonly/commands/macos.rs、commands.rs（`find`） | 兩者 | 正確 |
| 17 | SA-307 | 378028b3d、71a83a1dd | oh-my-moda-cli/src/args/parse.rs:26-40；oh-my-moda-config/src/permission_mode/invalid_value.rs | 不相容（含放寬） | 正確 |
| 18 | D-136 | 486849d35 | oh-my-moda-config/src/permission/protected.rs:82-101；oh-my-moda-agent/src/loop_/tool_permission.rs:156-166 | 兩者 | 正確 |
| 19 | D-192 | 6aec2ba8a、059ff0114 | oh-my-moda-config/src/auto_mode/resolve.rs；settings/layer_merge.rs:162,459 | 不相容（含放寬） | 錯誤。rc.3 非 managed 各層本就串接，分類器不讀 autoMode。建議：「D-192: managed 的 `autoMode` 不再整段取代其他層，改為各來源串接累加（不去重）。新增 `$defaults` 代表該類別的內建規則；類別有自訂規則但沒寫 `$defaults` 時，只用自訂規則。」 |
| 20 | D-289 | ed6ad751d | oh-my-moda-agent/src/tool/worktree_access.rs:219-245、worktree_access/bash_targets.rs | 兩者 | 錯誤（不完整）。建議：「D-289: 在 worktree 中工作時，Bash 的每個寫入目標都會檢查。原本可藉 `git bundle create`、`git diff --output` 寫入其他 worktree 的命令現在會被拒絕；寫入目標含變數、命令替換或 glob 而無法判定時也會拒絕。」 |
| 21 | D-314 | b54c17085 | oh-my-moda-agent/src/loop_/plan_gate.rs:12-25、tool_permission.rs:156-166；oh-my-moda-cli/tests/it/d136_plan_bypass_paths.rs:260-285 | 兩者 | 錯誤（缺例外）。建議：「D-314: plan 模式下 Write／Edit 直接不執行、也不詢問（本會話計畫檔與 scratchpad 除外；受保護路徑依 D-136 詢問）；未宣告 readOnlyHint 的 MCP 工具會被擋下。」 |
| 22 | SA-333 | c2b0fc2da | oh-my-moda-config/src/permission/readonly/commands.rs:187、permission.rs:445；oh-my-moda-agent/src/tool/bash/git_locks.rs:8 | 不相容（放寬） | 正確（環境已有 `GIT_OPTIONAL_LOCKS` 時不覆蓋） |
| 23 | SA-354 | 845a3ad67 | oh-my-moda-config/src/settings/sandbox.rs:31-56,183；oh-my-moda-agent/src/tool/sandbox/unsandboxed.rs:12、loop_/unsandboxed_gate.rs | 兩者（放寬） | 錯誤（不完整）。rc.3 沒有沙箱外執行機制。建議：「SA-354: Bash 新增 `dangerouslyDisableSandbox` 參數，模型可要求在沙箱外執行；`allowUnsandboxedCommands` 預設為 `true`，依權限模式決定是否詢問（bypassPermissions 下不詢問）。要完全停用須設為 `false`。」 |
| 24 | D-220 | 0ed90b9e8 (#844) | oh-my-moda-config/src/permission_rules/bash/restrict.rs:23、inner.rs:16 | 兩者 | 正確 |
| 25 | D-220 | 0ed90b9e8 (#844) | oh-my-moda-config/src/permission_rules/bash/allow.rs:20、targets.rs:14 | 兩者 | 錯誤（部分）。rc.3 已不放行 `eval`、`exec`、`setsid`。建議該段改為：「`watch`、`flock`、`ionice`、`trap` 也不再由含 `*` 的規則放行（`eval`、`exec`、`setsid` 原本就不放行）」 |
| 26 | REGRESS-37f7cf48f | 0cc3eb8b5 (#795)、a036d9e78 (#806) | oh-my-moda-agent/src/loop_/tool_permission.rs:146 | 兩者 | 錯誤（指代斷裂）。建議：「`auto` 模式下，捨棄 worktree 變更的 `ExitWorktree`，以及進入 `.claude/worktrees/` 之外的 `EnterWorktree`，不再交給分類器決定，`-p` 因無人可核准而拒絕。」 |
| 27 | SA-355 | 27b64c8c3 (#963)、e3420b7ef (#975) | oh-my-moda-agent/src/loop_/terminal_prompt.rs:23 | 不相容 | 錯誤（不完整）。建議句末加：「（選單無法顯示而改用文字詢問時仍輸入 `y`／`n`）」 |
| 28 | SA-355 | 27b64c8c3、e3420b7ef | oh-my-moda-agent/src/loop_/terminal_prompt.rs:55 | 不相容 | 正確 |
| 29 | D-187 | a0f234e63 (#834)、45bf9276e (#845) | oh-my-moda-cli/src/proc_privacy.rs:15 | 兩者 | 正確 |
| 30 | D-225 | 574605fa5 (#736) | oh-my-moda-config/src/shell.rs:87 | 不相容 | 正確 |
| 31 | D-256 | a5c40a713 (#785) | oh-my-moda-config/src/rm_guard/judge.rs:55、shell.rs:139 | 兩者 | 錯誤（過度宣稱；docs/usage.md 明列不攔截情況）。建議：「以名稱執行 `rm` 刪除家目錄、其上層、根目錄或系統目錄（含 `/tmp` 本身）時會被擋下，權限模式、allow 規則與 hook 不能略過。這是避免誤刪的檢查，不是安全邊界：改 `PATH`、間接以 `/usr/bin/rm` 執行、`find -delete` 等不會攔截；支援 Linux、WSL、macOS（macOS 未實機驗證）。」 |
| 32 | SA-317 | 9293c6206 (#798) | oh-my-moda-config/src/settings/layer_merge/sandbox.rs:176 | 兩者 | 正確 |
| 33 | SA-340 | c04196f0b (#946) | oh-my-moda-agent/src/tool/sandbox/credentials.rs:14 | 兩者 | 正確 |
| 34 | D-119 | ea7000089 (#956) | oh-my-moda-agent/src/classifier/prompt.rs:141 | 不相容 | 正確 |
| 35 | D-175 | 5d7ffb685 (#879) | oh-my-moda-config/src/permission_gate.rs:168 | 兩者 | 正確（「停用限制」指 bypassPermissions 與 auto 兩個停用閘門） |
| 36 | D-273 | eb08757b8 (#991) | oh-my-moda-cli/src/args/launch_paths.rs:107、setup/config_file.rs:26 | 不相容 | 正確 |
| 37 | SA-017 | 624e422bc (#797) | oh-my-moda-config/src/settings/layer_merge.rs:315 | 兩者 | 正確 |
| 38 | D-133 | ccd052691 (#970) | oh-my-moda-config/src/permission/auto_scope.rs:90 | 兩者 | 正確 |
| 39 | D-191 | 330de7d18 (#906) | oh-my-moda-config/src/settings/layer_merge/project_auto_mode.rs:13 | 安全（相對 rc.3 不改變判定行為） | 錯誤。rc.3 分類器不讀 autoMode。建議併入第 34 行：「專案層（`.claude/settings.json`、`.claude/settings.local.json`、`ommd.json`）的 `autoMode` 不採用；要讓規則生效須放在使用者設定、`--settings`（`OMMD_SETTINGS_FILE`）或 managed。」 |
| 40 | D-280 | 843d61912 (#909) | oh-my-moda-config/src/env/subprocess.rs:24 | 兩者 | 正確 |
| 41 | D-313 | cf3ded27a (#955) | oh-my-moda-agent/src/tool/agent/parent_mode.rs:26 | 兩者 | 正確 |
| 42 | SA-353 | 228617240 (#952) | oh-my-moda-agent/src/tool/sandbox/policy/git.rs:20 | 兩者 | 錯誤（部分）。rc.3 已把 `.git/config`、`.git/hooks` 設唯讀。建議：「沙箱內的 git 保護擴大到 `config.worktree`、`commondir`、`worktrees`、`modules` 與巢狀 repo，`git worktree add`、首次 `git submodule update --init` 等會失敗（`git config` 原本就會失敗）。」（linked worktree 內改為可 commit，屬放寬） |
| 46 | SA-376 | 7f15559ab | 見 47～49 | 不相容 | 正確（僅標題） |
| 47 | SA-376 | 7f15559ab | oh-my-moda-model/src/tls/proxy_guard.rs:205 | 兩者 | 正確 |
| 48 | SA-376 | 7f15559ab | oh-my-moda-model/src/tls/proxy_guard.rs:195 | 不相容 | 錯誤（rc.3 沒有 loopback 例外）。建議：「本機端點沒有例外：依第一項新規則選到的代理同樣套用（例如 `http://localhost` 只設 `HTTPS_PROXY` 時現在也經過代理），要直接連線須列入 `NO_PROXY`。」 |
| 49 | SA-376 | 7f15559ab | oh-my-moda-model/src/tls/proxy_guard.rs:73,205；oh-my-moda-cli/src/setup/network_notice.rs:10 | 兩者 | 正確 |
| 50 | SA-022 | fce809cba | oh-my-moda-config/src/env.rs:23；oh-my-moda-cli/src/setup/betas.rs:10 | 不相容 | 正確 |
| 51 | D-145 | 0dbf3a751 | oh-my-moda-config/src/settings_env.rs:38、settings_env/merge.rs:38 | 兩者 | 錯誤（不精確）。建議：「同名環境變數改為 managed、`--settings`、使用者設定檔的 `env` 優先於 shell（專案與 local 層的 `env` 不生效），設定檔的代理開始生效；設定檔換了端點而金鑰仍在 shell 時，適用於該端點的金鑰（例如 `OMMD_API_KEY`）會送往設定檔的端點。」 |
| 52 | SA-047 | 7bbf34810 | oh-my-moda-cli/src/remote_control/client.rs:56、slash.rs:12 | 兩者 | 正確 |
| 53 | SA-332 | 8341e9c01、aeb077f2e | oh-my-moda-model/src/custom_headers.rs:48、client_timeouts/api_timeout.rs:52 | 不相容 | 錯誤（不精確）。建議句尾改為：「標頭名稱或值含不允許的字元時不送出請求並報錯（`-p` 結束碼 1）」 |
| 57 | SA-346 | 21aca23d5 | oh-my-moda-agent/src/loop_/stop_hook.rs:55；oh-my-moda-hooks/src/hook.rs:321 | 不相容 | 正確 |
| 58 | SA-346 | 52ae0b79e | oh-my-moda-config/src/settings/tool_matcher.rs:64 | 兩者（matcher 範圍縮小，既有阻擋 hook 可能失效） | 正確 |
| 59 | SA-346 | 52ae0b79e、7e5f71b30 | oh-my-moda-hooks/src/hook/post_tool.rs:16；oh-my-moda-agent/src/loop_/prompt_hook.rs:133 | 兩者（開始執行既有命令） | 正確 |
| 60 | D-188 | 89a63e55a | oh-my-moda-hooks/src/interrupt.rs:42 | 不相容 | 正確 |
| 61 | SA-331 | 9e99d7714 | oh-my-moda-agent/src/tool/skill/arguments.rs:5 | 兩者 | 正確 |
| 62 | SA-393 | 4a1d80315 | oh-my-moda-agent/src/subagent/tool_filter.rs:88 | 兩者 | 正確 |
| 63 | SA-390 | 79a0d3603 | oh-my-moda-agent/src/subagent/startup.rs:28 | 不相容 | 正確 |
| 64 | SA-392 | a68058496 | oh-my-moda-agent/src/subagent/files/mod.rs:137 | 兩者 | 錯誤（漏專案層）。建議：「使用者層代理檔或 `--agents` 內既有的 `hooks` 升級後開始執行；專案與 `--add-dir` 代理檔的 `hooks` 在資料夾受信任時也會執行；`hooks` 格式錯誤時整個代理檔略過（`--agents` 直接報錯）。」 |
| 65 | D-166 | ac72a61ce | oh-my-moda-agent/src/tool/agent/child_model.rs:42 | 不相容 | 正確 |
| 66 | D-331 | e4b1cac05 | oh-my-moda-agent/src/tool/agent/depth.rs:15、subagent/tool_filter.rs:163 | 兩者 | 錯誤。rc.3 沒有層數上限（D-293 才加入）。建議：「子代理巢狀層數新增上限，預設 3（以前沒有上限），且子代理能委派自訂代理；代理的 `tools: Agent(名稱)` 在子代理中以前被當成未知工具忽略，現在視為 `Agent`（不限類型）。」 |
| 67 | SA-394 | 4b9664024 | oh-my-moda-agent/src/subagent/agent_hooks.rs:26；oh-my-moda-hooks/src/hook.rs:321 | 兩者 | 錯誤（rc.3 代理定義沒有 `hooks`）。建議：「代理定義中的 `Stop` hook 升級後會執行（作為子代理時以 `SubagentStop` 執行）。」 |
| 68 | D-202 | cf8fd6171 | oh-my-moda-hooks/src/hook/stop.rs:65；oh-my-moda-agent/src/loop_/stop_hook.rs:14 | 不相容 | 正確 |
| 69 | SA-035 | bb047e0e0、ad60460f9 | oh-my-moda-agent/src/subagent/definitions/mod.rs:45,198 | 不相容 | 正確 |
| 70 | SA-127 | 81365f960 | oh-my-moda-config/src/settings/hook_on_failure.rs:28、permission.rs:368 | 兩者 | 錯誤（漏 fail-closed 實際效果）。建議：「`PreToolUse` hook 寫錯時，同一設定檔的 `permissions` 不套用並進入 fail-closed：需要放行或詢問的工具呼叫改為拒絕（互動且由使用者回答時改為逐次詢問）；`command` 空白且沒有 `args` 的 hook 不載入。」 |
| 71 | SA-348 | 9c81bfc58 | oh-my-moda-cli/src/session_plugins.rs:19、interactive/plugins.rs:22 | 兩者 | 正確 |
