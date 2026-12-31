# v0.12.0「功能與修正」稽核：安全修正與不相容條目（docs/changelog.md 第 139～315 行）

- 基準：main d9406a8b4；對照 v0.11.0-rc.3（00c66170a）。原始碼路徑相對於 oh-my-moda/crates/。
- 方法：靜態讀碼。未執行 cargo／ommd。
- rc3 欄語意：「rc3✓」＝已在 rc3 原始碼確認問題或缺少該行為；「rc3~」＝僅由 merge diff 推定。
- 「已列」＝同一 ID 已在第 5～138 行「不相容與行為變更」。

## A. 需修改

| 行 | 任務 ID | merge | 原始碼 | 分類 | 結論 |
|---|---|---|---|---|---|
| 182 | D-136 | 486849d35 | oh-my-moda-config/src/permission/protected.rs:94-98 | 兩者（已列） | 錯誤。bypassPermissions 寫入受保護路徑回 None（直接放行），只有刪除關鍵路徑會詢問。建議：「plan 模式寫入受保護路徑或刪除關鍵路徑會詢問；bypassPermissions 模式只有刪除關鍵路徑會詢問，寫入受保護路徑照常執行。」rc3✓ |
| 191 | D-314 | b54c17085 | oh-my-moda-agent/src/loop_/tool_permission.rs:163-170 | 兩者（已列） | 錯誤（漏例外）。受保護路徑不經 plan 攔截，互動核准後會寫入。建議括號改為「本會話的計畫檔與暫存目錄除外；受保護路徑改為詢問，核准後仍會寫入」。第 21 行同樣需改。rc3~ |
| 225 | D-114 | 2ca127834、9cbba3b7f | oh-my-moda-agent/src/repo_git.rs:46-123 | 兩者（未列） | 前兩句正確（rc3✓ attach 用紀錄的資料夾）。第三句錯誤：rc3 已有相同的受限 git 與 repo 設定檢查（repo_git.rs 差異僅偵測查詢不帶覆寫、改用 sensitive_command；PROGRAM_KEYS 不含被覆寫的鍵）。建議刪除「未信任資料夾中的 git 不再執行 repo 設定指定的程式」。 |
| 239 | SA-127 | a0a4306ca、e51db616c | oh-my-moda-config/src/settings/hook_on_failure.rs:28-47 | 兩者（已列） | 不完整。PreToolUse hook 寫錯時同檔 permissions 移除並 fail-closed。建議句尾加「PreToolUse hook 寫錯時，同一設定檔的 permissions 不套用（fail-closed）」。rc3~ |
| 151 | D-229 | def5d868c | oh-my-moda-agent/src/tool/sandbox.rs:263 | 兩者（已列） | 不完整。建議：「……啟動會印出警告；設定 failIfUnavailable: true 時拒絕啟動。」rc3✓ |
| 152 | D-237 | b47398ad1 | oh-my-moda-agent/src/tool/sandbox/session.rs:47；policy/listed.rs:14 | 兩者（已列） | 不完整。停用原因另含「路徑經過符號連結」與「附加目錄實際位置改變」。建議「無法解析」改為「無法解析或經過符號連結」。rc3~ |
| 200 | SA-354 | 845a3ad67 | oh-my-moda-config/src/settings/sandbox.rs:183；oh-my-moda-agent/src/tool/sandbox/unsandboxed.rs | 不相容（已列） | 不完整。預設開啟，bypassPermissions 下不詢問即在沙箱外執行。建議加「預設開啟（allowUnsandboxedCommands: false 停用）；bypassPermissions 下直接執行」。rc3✓（預設 false） |
| 242 | SA-340 | c04196f0b | oh-my-moda-agent/src/tool/sandbox/credentials.rs:6,15 | 兩者（已列） | 不完整。專案層 allowRead 指向憑證位置不生效。建議「可用使用者層或 managed 的 sandbox.filesystem.allowRead 重新開放（專案層無效）」。--settings 是否受信任未查。rc3✓ |
| 275 | MAIN-CI-fail-791cf033a2a2 | c307e67e6 | oh-my-moda-config/src/settings_env/blocked.rs:14 | 開發期內部修正 | 對 rc3 錯誤：rc3 沒有 OMMD_RESTRICTED，也不套用設定檔 env，問題不存在。建議改為「新增以 OMMD_RESTRICTED=1／CLAUDE_CODE_RESTRICTED=1 啟用受限模式（只認 shell 環境變數）」或刪除。rc3✓ |
| 288 | D-191 | f0a9b0f78 | oh-my-moda-config/src/settings/layer_merge/project_auto_mode.rs:13 | 非 rc3 安全修正 | 行為敘述正確；框架錯誤：rc3 分類器完全不讀 autoMode（D-119 才接上），repo 在 rc3 無法改寫判定。建議併入第 264 行：「專案層設定檔的 autoMode 不採用」。第 39 行「不再生效」同樣需改。rc3✓ |
| 285 | D-133 | 12ff5477a | oh-my-moda-config/src/permission/auto_scope.rs:53 | 兩者（已列） | 略過寬。建議「符合 allow 規則（過寬的規則除外）」「工作目錄內的編輯（受保護路徑與經符號連結離開者除外）」。rc3~ |
| 231 | D-256 | 3bd073407 | oh-my-moda-config/src/rm_guard.rs:1-8,39 | 兩者（已列） | 不完整。攔截靠 PATH，/bin/rm 絕對路徑不經攔截；僅 Unix；模組註明非安全邊界。建議「以 PATH 呼叫 rm 時……（避免誤刪的保護，非安全邊界）」。第 31 行「不能略過」同樣過度宣稱。rc3✓ |
| 194 | MAIN-CI-fail-e1156f622b60 | 5e0979612 | oh-my-moda-agent/src/tool/sandbox.rs:144 | 安全 | 略過寬。只處理 Linux、啟動目錄內「啟動時即為符號連結」的設定檔。建議「Linux：啟動時鎖定為符號連結的專案設定檔目標，載入瞬間改指連結不生效」。rc3✓ |
| 缺條目 | D-278（由 SA-047 7bbf34810 修正） | 7bbf34810 | oh-my-moda-cli/src/remote_control/slash.rs:12-20；session.rs:207 | 安全 | 漏列。rc3 遠端 /run 可不經詢問在主機執行（changelog 第 856 行安全提醒，目標 v0.12.0）；main 已改允許清單。第 52、277 行未標示為安全修正。建議新增：「D-278: 修正持有遠端控制金鑰者可用 /run 等斜線命令在主機直接執行命令（不詢問、deny 無效）。」rc3✓ |

## B. 正確

| 行 | 任務 ID | merge | 原始碼 | 分類 | 結論 |
|---|---|---|---|---|---|
| 147 | SA-322 | 21987577b | oh-my-moda-config/src/path_rules/parse.rs:91-125 | 兩者（已列） | 正確 rc3✓ |
| 148 | SA-307 | 71a83a1dd、378028b3d | oh-my-moda-config/src/permission_mode/invalid_value.rs:14 | 不相容（已列） | 正確 rc3~ |
| 149 | SA-336 | 036c12938、af711fb9c | oh-my-moda-cli/src/interactive/network_consent.rs:49 | 兩者（已列） | 正確 rc3~ |
| 150 | SA-376 | 247589862、7f15559ab | oh-my-moda-model/src/tls/proxy_guard.rs:26 | 兩者（已列） | 正確 rc3✓ |
| 153 | D-272 | 732f8dcaa | oh-my-moda-config/src/permission/readonly/commands.rs:232 | 不相容（已列） | 正確（未在 macOS 實測）rc3~ |
| 164 | SA-344 | 703da7530、8572ebe73 | oh-my-moda-cli/src/commands/purge.rs:3-15 | 不相容（已列） | 正確 rc3✓ |
| 178 | D-041 | 116538182 | oh-my-moda-cli/src/commands/default/print_output_style.rs:29 | 不相容（已列） | 正確 rc3✓ |
| 185 | D-192 | 059ff0114、6aec2ba8a | oh-my-moda-config/src/auto_mode/resolve.rs:42-60 | 不相容（已列） | 正確 rc3~ |
| 186 | D-210 | 9df8282b7 | oh-my-moda-cli/src/commands/mcp/add_json.rs:46 | 不相容（已列） | 正確（另需無 command）rc3~ |
| 188 | D-281 | 849d6156b | oh-my-moda-cli/src/remote_control/slash.rs:12 | 兩者（已列） | 正確 rc3✓ |
| 189 | D-289 | ed6ad751d | oh-my-moda-agent/src/tool/worktree_access/bash_targets/scope.rs:42-43 | 兩者（已列） | 正確 rc3✓ |
| 193 | D-339 | 15831154e | oh-my-moda-config/src/settings/model_settings.rs:56；http_hook.rs；redacted.rs | 安全 | 正確 rc3✓ |
| 199 | SA-333 | c2b0fc2da | oh-my-moda-config/src/permission/readonly/git/reads.rs:1-4 | 不相容（已列） | 正確 rc3~ |
| 201 | SA-392 | a68058496 | oh-my-moda-agent/src/subagent/files/mod.rs:137 | 兩者（已列） | 正確（需 Exact 信任）rc3~ |
| 204 | D-102 | a687d64f0、ce127e6df | oh-my-moda-cli/src/remote_control/slash.rs:12-20 | 安全（限制） | 遠端部分正確 rc3~ |
| 208 | D-186 | df587a9f5 | oh-my-moda-cli/src/interactive/slash_output.rs | 安全 | 正確（抽查）rc3~ |
| 210 | D-220 | 12b7f9639、ac9005d44 | oh-my-moda-config/src/permission_rules/bash/evaluated.rs:117 | 兩者（已列） | 正確 rc3✓ |
| 216 | REGRESS-37f7cf48f | a036d9e78 | oh-my-moda-agent/src/loop_/tool_permission.rs:146 | 兩者（已列） | 正確 rc3✓ |
| 219 | SA-316 | 2295844ab | oh-my-moda-config/src/denied_mcp.rs:207 | 兩者（已列） | 正確 rc3✓ |
| 220 | SA-334 | 6e1435b60 | oh-my-moda-cli/src/commands/background/trust.rs:152 | 安全（已列） | 正確 rc3✓ |
| 228 | D-187 | 393ce7797、46185a534 | oh-my-moda-cli/src/proc_privacy.rs:12 | 兩者（已列） | 正確 rc3✓ |
| 229 | D-202 | 0b6f0b47a、73ea8e495 | oh-my-moda-agent/src/loop_/stop_hook.rs:14；hook_context.rs | 不相容（已列） | 正確 rc3~ |
| 230 | D-225 | 574605fa5 | oh-my-moda-config/src/shell.rs:6 | 不相容（已列） | 正確（找不到 bash 時退回 sh）rc3✓ |
| 241 | SA-317 | 9293c6206 | oh-my-moda-config/src/settings/layer_merge/sandbox.rs:132；disallowed.rs | 兩者（已列） | 正確 rc3✓ |
| 247 | D-145 | cb9a864fe | oh-my-moda-config/src/settings_env/merge.rs:38 | 兩者（已列） | 正確 rc3✓ |
| 248 | D-168 | 8deb30efb | oh-my-moda-config/src/settings/policy_layers.rs:74 | 不相容（已列） | 正確 rc3✓ |
| 250 | D-271 | c49355cf1 | oh-my-moda-config/src/permission/readonly/options.rs:58 | 權限放寬 | 正確（限 --名稱=值 寫法）rc3~ |
| 251 | D-292 | a3e947849 | oh-my-moda-agent/src/tool/agent.rs:506 | 不相容（已列） | 正確 rc3~ |
| 252 | D-309 | e37851c44、f7e86ac6e | oh-my-moda-cli/src/commands/auto_mode/reset.rs:39 | 兩者（已列） | 正確（註解限制僅及於含 autoMode 的 YAML）rc3✓ |
| 264 | D-119 | 2dfae83b6 | oh-my-moda-agent/src/classifier.rs:178-182 | 不相容（已列） | 正確 rc3✓ |
| 265 | D-146 | b21b406bd | oh-my-moda-config/src/settings/layer_merge/model_string.rs:9 | 不相容（未列） | 敘述正確。建議列入行為變更：較高層字串 model 不再把端點重設為預設值，請求送往較低層設定的端點。rc3~ |
| 266 | D-175 | 5d7ffb685 | oh-my-moda-config/src/permission_gate.rs:81 | 兩者（已列） | 正確 rc3✓ |
| 268 | D-273 | 03d4e8d63 | oh-my-moda-cli/src/args/launch_paths.rs:107 | 不相容（已列） | 正確 rc3~ |
| 269 | D-287 | 6b5318abf | oh-my-moda-config/src/link_registry.rs:31 | 安全 | 正確 rc3✓ |
| 276 | SA-017 | 624e422bc | oh-my-moda-cli/src/tools/selection.rs:9 | 兩者（已列） | 正確 rc3~ |
| 277 | SA-047 | 7bbf34810 | oh-my-moda-cli/src/remote_control/session.rs:207 | 兩者（已列） | 正確；安全面見 A 表 D-278 列 |
| 280 | SA-329 | 9ded1882c | oh-my-moda-agent/src/mentions/access.rs:52 | 不相容（已列） | 正確 rc3~ |
| 289 | D-206 | d6ed9b088 | oh-my-moda-cli/src/terminal_title.rs:7 | 安全 | 正確 rc3✓ |
| 291 | D-280 | e88564be6 | oh-my-moda-config/src/env/subprocess.rs:36 | 兩者（已列） | 正確 rc3✓ |
| 294 | D-313 | 4884f44ed | oh-my-moda-agent/src/tool/agent/parent_mode.rs:26；subagent/agent_mode.rs | 兩者（已列） | 正確；代理定義的 permissionMode 仍可覆蓋（SA-381）rc3✓ |
| 299 | SA-051 | 211e46aa2 | oh-my-moda-cli/src/app.rs:38 | 兩者（已列） | 正確 rc3~ |
| 303 | SA-353 | 708e7d57b | oh-my-moda-agent/src/tool/sandbox/policy/git.rs:74 | 兩者（已列） | 正確（抽查）rc3~ |

## C. 範圍限制
- 第 139～315 行中「非安全、且第 5～138 行已列為不相容」的條目（如 180、187、209、224、246、257～262、267、296、300～302、306～309 等）未逐條核對原始碼。
- 單純功能新增與一般缺陷修正條目未核對。
