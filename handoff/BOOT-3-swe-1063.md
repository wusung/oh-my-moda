**Task ID:** BOOT-3（hooks 相容）
**From:** Lead（wD:pT）→ **To:** swe-1063
**派工依據：** handoff/BOOT-pm.md（BOOT-3 列＋Acceptance Criteria #3＋安全節）、backlog BOOT-3（High）；前置 BOOT-2 已驗收 PASS（2026-12-05，docs/acceptance/BOOT-2.md）。

**背景（為何這樣切）：**
1. `oh-my-moda-hooks` crate 存在但不符 Claude Code 格式且**從未接線**：`HooksSettings` 解析 `hooks: HashMap<String, Vec<String>>`，真實 settings.json 是 `{"PreToolUse":[{"matcher":"Bash","hooks":[{"type":"command","command":"..."}]}]}`；`Hooks::run` 無人呼叫。
2. `oh-my-moda-config/src/settings.rs` 的 `PermissionsSettings.allow/deny` 缺 `#[serde(default)]` → 真實 `~/.claude/settings.json`（缺 `deny`）整檔解析失敗 → **hooks 永遠載入不到**（BOOT-2 驗收與 SA-125 驗收皆實測到此現象：`missing field 'deny' at line 46`）。**BOOT-3 必須先修此點，否則 AC 不可達。** 此為最小相容修正（補 default），不改語意、不改既有行為（缺檔本就整檔略過→降級）。
3. BOOT-2 已把工具迴圈接在 `oh-my-moda-agent/src/agent.rs` 的 tool dispatch；PreToolUse 攔截點應在此。

**Scope（只做這些）：**
1. `PermissionsSettings.allow/deny` 補 `#[serde(default)]`；加單元測試：缺 `deny`/`allow` 的 settings JSON（貼近真實結構：含 top-level `hooks`、`model`、`env` 等未知鍵）可解析成功。**注意：測試 fixture 用自建 JSON，不得複製真實 settings.json 內容（避免帶入 env 金鑰值）。**
2. `HooksSettings` 改為 Claude Code 格式：`hooks: HashMap<String, Vec<HookMatcher>>`，`HookMatcher{ matcher: String(預設 "*"), hooks: Vec<HookCommand{ type: String("command"), command: String }> }`。舊 `HashMap<String, Vec<String>>` 格式直接移除（從未用於真實設定；破壞性變更可接受，寫進 commit 訊息）。
3. Matcher 語意：以 tool name 對 `matcher` 做正則搜尋（`Write|Edit` 命中 `Edit`；`*` 全命中；無 matcher 鍵視為 `*`）。
4. PreToolUse：tool dispatch 前執行匹配 hooks（stdin 傳入 JSON：`{"hook_event_name":"PreToolUse","tool_name":...,"tool_input":...,"session_id":...,"cwd":...}`；`cwd` 必填——既有 `scripts/hooks/git-guard.sh` 靠它判斷 main/develop/worktree 位置）：
   - exit 0 且 stdout 無 JSON 決定 → 放行；stdout 含 `{"hookSpecificOutput":{"hookEventName":"PreToolUse","permissionDecision":"deny","permissionDecisionReason":"..."}}` → 攔截（**既有 git-guard.sh 即此模式：exit 0＋stdout 輸出該 JSON，「已攔截」在 reason 內**）；
   - exit 2 → 攔截，stderr 作為拒絕理由；
   - 其他非零 exit → **擋下（fail-closed）**，stderr 作為拒絕理由；
   - 攔截時：tool 不得執行，以拒絕理由作為該 tool_use 的 tool_result（is_error=true）回饋模型，對話繼續（不得 panic、不得靜默成功）。hook deny 不受 `--permission-prompts auto` 覆蓋。
5. Stop：session 結束前（Agent::run 正常結束處）執行 Stop hooks：exit 2 或 stdout `{"decision":"block","reason":"..."}` → 將 reason 作為 user 訊息再送模型一輪，上限 2 次後強制結束並 stderr 警告；其他非零 → 記錄警告，正常結束。
6. `ommd --print` 與互動路徑皆經過此路徑；`--dangerously-skip-permissions`／既有 bypass 語意不變。
7. 範圍外：SessionStart/Notification hooks、hook 逾時設定（給固定 30s）、async hooks、ommd agents 等。

**Acceptance Criteria（swe 自測；PM 以已部署執行檔複驗）：**
- A1. 在暫存 HOME 放入含 `hooks.PreToolUse`（matcher `Bash`，command 呼叫一個列印 `已攔截` 並 exit 2 的腳本）與缺 `permissions.deny` 的 settings.json → `ommd --print` 請模型執行該 Bash 指令 → 輸出含「已攔截」，且該指令未真正執行（以 marker 檔不存在為證）。
- A2. matcher `Write|Edit` 不攔截 Bash；matcher `Bash` 攔截 Bash 工具呼叫。
- A3. stdout `{"hookSpecificOutput":{"permissionDecision":"deny","permissionDecisionReason":"nope"}}` 同樣攔截且 tool_result 含 `nope`。
- A4. 真實 `scripts/hooks/git-guard.sh`：以 `{"hook_event_name":"PreToolUse","cwd":"/home/ubuntu/Workspace/oh-my-moda","tool_name":"Bash","tool_input":{"command":"git stash"}}`、且環境含 `ANTHROPIC_BASE_URL=http://127.0.0.1:4000` 經 hook 執行路徑 → **exit 0 但 stdout 含 permissionDecision=deny 且 reason 含「已攔截」** → ommd 必須攔截、tool 不執行、模型收到含「已攔截」的 tool_result。git-guard 在非 moda 環境（無此 env）會直接 exit 0 放行，測試 fixture 必須設此 env。
- A5. Stop hook（exit 2）→ 模型收到 block reason 並再回一輪；第 3 次仍 block → 強制結束＋stderr 警告。
- A6. `cargo test --workspace` 全綠；全程假端點（127.0.0.1 mock）；不讀、不印出真實 `~/.claude/settings.json` 的 `env` 段值；測試用暫存 HOME。

**Steps**
1. Read `/home/ubuntu/Workspace/oh-my-moda/AGENTS.md`（回覆附 `git -C /home/ubuntu/Workspace/oh-my-moda log -1 --format=%h` 與 `wc -l`）；Read 本單、`/home/ubuntu/Workspace/oh-my-moda/handoff/BOOT-pm.md`（BOOT-3 段與安全節）、`/home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/acceptance/BOOT-2.md`、`crates/oh-my-moda-hooks/src/hook.rs`、`crates/oh-my-moda-config/src/settings.rs`、`crates/oh-my-moda-agent/src/agent.rs`（tool dispatch 處）。**注意：只准讀 settings.json 的 `hooks` 段確認格式；不得印出／複製 `env` 等其他段內容。**
2. `git -C /home/ubuntu/Workspace/oh-my-moda worktree add -b BOOT-3-hooks-swe-1063 /home/ubuntu/Workspace/oh-my-moda-wt/BOOT-3-hooks-swe-1063 develop`；cd 進去。
3. 實作 Scope 1–6（先 config/hooks 解析與單元測試 → 再接 agent tool loop → 再 Stop）。
4. 寫測試（A1–A6；fixture 全自建；暫存 HOME 用 `tempdir`）。
5. `cargo test --workspace` 全綠（貼真實輸出）；`rg -i 'master_key|ANTHROPIC_AUTH_TOKEN|ANTHROPIC_API_KEY' crates --no-heading` 確認僅既有命中。
6. 寫 `docs/test-reports/BOOT-3.md` 與 `docs/qa/BOOT-3.md`（AC 逐項＋真實輸出）；commit（訊息含 `BOOT-3`）→ `git rebase develop` → `cargo build --workspace` → `git -C /home/ubuntu/Workspace/oh-my-moda-wt/develop merge --ff-only BOOT-3-hooks-swe-1063` → 清理 worktree／分支。
7. 回覆 wD:pT：commit hash、測試摘要、AC 逐項、worktree 清理結果。不 prompt 其他 pane；不改 backlog；不動 main；不動 `--print` 既有語意。

**Notes:** 不載入 skill；不讀金鑰；develop 只 ff；禁止 `git clean/reset --hard/restore`；不合 main；不部署；不碰 swe-1062 的分支（SA-056 Redo 進行中，避免同檔衝突——BOOT-3 不需改 session/name 相關程式碼）。

---

## 追加（2026-12-05 PM 裁決，probe-3c27af4 複核）— 必讀必做

**PM 原文裁決**：settings.json 解析失敗修復維持 BOOT-3 範圍，額外驗收條件：修復後須實測「含 deny 規則的 settings.json → ommd 確實阻擋對應工具」，不得僅以警告訊息代替。

**重要事實（lead 實測確認）**：ommd 目前**沒有** deny 規則執行路徑——`loop_.rs check_permission()` 只看 `permissions.mode`；`permission_rules.rs` 只有規則管理（add/remove/inspect/validate），無 `rule_matches(tool,args)`。故本追加項是**新實作**，不只是解析修復。

**8. Scope 追加（最小可行 deny 執行，不重構 permission modes）**
1. 在 tool dispatch 前（與 PreToolUse hook 同一攔截點，hook 之前或之後皆可，但 deny 攔截結果以同一語意回饋模型：tool 不執行、tool_result is_error=true）評估 `permissions.deny`：
   - 語法沿用 CC／既有 permission_rules 的 `Tool(pattern)` 形式；支援：`Tool(**)` 全擋、`Tool(prefix*)` 前綴 glob、`Tool(exact)` 精確；pattern 對工具主參數比對（Bash→command、Write/Edit/Read→path）。無括號僅工具名（如 `Bash`）視為 `Bash(**)`。
   - 多條 deny 任一命中即擋。deny 優先於 Auto/AcceptEdits/Manual/DontAsk 的自動放行決策。`BypassPermissions` 維持既有語意不動（是否改由 SA-153 定案）。
   - **不實作 allow 清單強制**（allow 僅維持現狀）；allow 不覆蓋 deny。
   - 無法解析／不支援的 deny 規則 → stderr 逐條警告（含規則原文）並跳過，不得靜默（與 SA-125 原則一致）。
   - 攔截訊息要可讀（例：`permission denied by settings: Bash(git stash) 命中 deny 規則 "Bash(git stash)"`），並進 tool_result 回饋模型。
2. 解析修復（Scope 1）不變；本追加不擴 permission modes、不動 `--permission-prompts` 語意。

**A7. 追加驗收（必須實測，缺一不可）**
1. 暫存 HOME 之 settings.json 含 `permissions.deny: ["Bash(git stash)"]`（其餘為合法結構、無 deny 之外缺鍵）＋PreToolUse fixture：`ommd --print` 請模型執行 `git stash` → **指令未執行**（marker 檔／副作用不存在）、模型收到拒絕訊息。
2. `deny: ["Bash(**)"]` → 任一 Bash 呼叫皆被擋；`deny: ["Write(**)"]` 對 Write 擋、對 Bash 放行。
3. 缺 `deny` 鍵的 settings.json 仍可解析（原 A1/A6 不變）；deny 規則命中時 `--permission-prompts auto` 亦擋（auto 不得覆蓋 deny）。
4. 報告列出：實測指令、settings.json fixture 結構（不貼 env 區段）、marker 不存在之證據。

**分界**：auto 模式 deny 是否強制的完整語義、permission modes 重構、Bash 沙盒／路徑限制、`--permission-prompts` 語意文件化 → 全部屬 SA-153（SA 起草 REQ 中），BOOT-3 不做。

**順序**：若 Scope 1–6 已接近完成，先把本追加做完再合入 develop；若已合入，開新 commit 補。測試全綠（含新增 deny 測試）才可 ff 合入。
