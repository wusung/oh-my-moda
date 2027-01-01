**Task ID:** SA-391
**From:** lead（triage 擬稿）　**To:** swe-<n>
**優先度：** Medium，涉及安全
**前置：** SA-427、D-422、D-432。
**前置說明：** D-275（#1116，`3dcb4f9c2`）已在 main。建議等 `SA-427-swe-20262796`、`D-422-swe-20262792` 合入（同改一區），排在 SA-161 第一批之後。
**Worktree：** `/home/ubuntu/Workspace/oh-my-moda-wt/SA-391-swe-<n>`（`<wt>`，分支 `SA-391-swe-<n>`，從 main 建）

# 代理的 `isolation: worktree`：子代理在自己的 worktree 執行（REQ-332 第 3b 批）

## 範圍與現況

FR-332-18、AC-332-18、19（`<wt>/oh-my-moda/docs/requirements/sa/REQ-332-agent-definition-files.md` 的 C9～C13）。現況：`Agent` 的 `isolation` 參數只驗證、不套用；代理檔的 `isolation` 只警告（`subagent/files/parse.rs:29`）。
路徑根 `<wt>/oh-my-moda/crates/oh-my-moda-agent/src/`；讀碼所得，未執行，開工時重核行號。

## 三條硬性要求（各有對照測試）

1. **寫入限制重用 D-275 的判定，不寫第二份。** `tool/worktree_access.rs`：`Isolation::current`（48）、`deny_message`（206）、`bash_deny_message`（222）；呼叫點 `loop_/file_gate.rs`、`loop_/pre_tool_hook.rs`。在 `state::scope_unit`（`worktree_access/state.rs:76`）之內 `exec_cwd::set(<子 worktree>)` 加 `state::enter(...)`，判定即生效。
2. **建不起來就回工具錯誤，不送子代理請求，不在主工作樹執行。** 含：不在 git repo、沒有 commit、`worktree add` 失敗、`RepoRunsPrograms`。`state::enter` 回警告、或事後 `current_worktree_root()` 不等於新路徑，也算失敗。
3. **清除不得刪掉有變更或新 commit 的 worktree。** 任何一步無法判斷就保留。**有未追蹤或被忽略的新檔也保留**（移除不可逆）。

## 做法（新檔 `tool/agent/isolation.rs`，`tool/agent.rs` 只接線）

- 觸發：呼叫參數或代理定義任一為 `worktree`／`remote`。`remote` 警告；無效值忽略並警告。
- 代理定義的值存進 `AgentType.default_isolation`：`parse.rs` 解析並移出 `UNSUPPORTED`；`--agents` 目前在 `definitions/convert.rs` 丟掉此值，要帶過去。
- 建立（在 `mcp_run::start` 之前）：名稱只用子代理 uuid（`agent-<id>`，分支 `worktree-agent-<id>`），不取模型或代理檔給的字串。路徑用 `location::new_worktree`（擋符號連結），起點用 `enter_worktree_tool/base_ref.rs::resolve`（改 `pub(crate)`），git 一律走 `repo_git::command`（未受信任時停用 hooks、含 filter 就拒絕）。**不得用 `Command::new("git")`。**
- 不得呼叫 `set_current_dir`；平行子代理各自持有目錄。
- **防逃脫：** 隔離子代理及其孫代理內，`EnterWorktreeTool`、`ExitWorktreeTool` 回錯誤。只移除工具不夠（孫代理另組清單，`scope_unit` 把狀態降為 `Existing`，`keep` 會回主工作樹）。做法：加 `Entry::Isolated`，`scope_unit` 保留它。
- 清除：子代理結束後（成功與錯誤都做，放在 `ended?` 之前），且 `SubagentRunGuard` 停掉背景任務之後。
  - `changes::Changes::inspect(..).loss()` 只看 HEAD 且不算 ignored；另外：目前分支不是建立的分支、該分支 tip 不等於起點、或 `git status --ignored` 有項目，一律保留。
  - 移除重用 `exit_worktree_tool.rs` 的 `remove_worktree`（不帶 `--force`）與 `branch::delete`。
  - 保留時，結果與錯誤訊息都寫出路徑與分支。
  - 呼叫被取消（future drop）時不清除。
- 不改 `bash_targets`：Bash 以檔案操作寫主工作樹照舊放行（FR-189-24）。AC-332-19 只要求 Write 與 git 被拒。

## 不在本單

`.worktreeinclude` 複製（SA-189，Pending、High）。建立函式要讓 SA-189 能掛上；AC-189-07 的子代理加測留給它。

## 衝突與行數

- `SA-427` 改 `tool/agent.rs` 結尾（`ended?` 改 match），清除須涵蓋 `partial` 與錯誤兩條路；`D-422` 改 `agent.rs` 與 `environment_injection`。
- `agent.rs` 800／800 不得增行。`--bare` 的 CWD（約 578 行）用行程目錄，子代理會看到主工作樹路徑；原地改用 `exec_cwd::current()`。
- `tool/agent.rs` 576、`state.rs` 263、`parse.rs` 262，皆不在 module-baseline；函式 ≤100 行。
- D-422 的非同步環境探測須仍讀到子代理目錄（`spawn_blocking` 不帶 task_local）。

## 測試（先寫，確認修正前失敗）

`cli/tests/it/sa391_agent_isolation.rs`（依字母序登記），函式名前綴 `sa391_`，隔離 HOME、127.0.0.1 stub、假金鑰、暫存 repo。

- 限制：bypassPermissions 加 `Write` allow，寫主工作樹與 `git -C <主> status` 都被拒、主工作樹不變；對照：不隔離時同一呼叫成功；隔離子代理寫自己的 worktree 成功（含 `acceptEdits`）。
- 逃脫：子代理與孫代理呼叫 `ExitWorktreeTool`／`EnterWorktreeTool` 被拒，之後寫主工作樹仍被拒。
- 失敗：非 git repo、`.claude/worktrees` 是指向庫外的連結 → 工具錯誤、無子代理請求、無任何新檔；對照：正常 repo 成功。
- 清除：無變更 → 目錄與分支移除；未追蹤檔、ignored 檔、已改檔、新 commit、commit 後 `checkout --detach` → 各自保留且結果含路徑與分支；子代理以 API 錯誤結束且有變更 → 保留。
- 其他：路徑與分支符合 C9；主工作樹未提交的變更不出現；相對路徑的 `read`／`glob`／`bash pwd` 與系統提示 CWD 指向 worktree；兩個隔離子代理互不影響；無效值、`remote` 有警告。
- **前提失效的既有測試：** `agent/tests/it/tool/agent_validation_test.rs:87` 期望無效 `isolation` 回錯誤，與 FR-332-18 相反；改為期望忽略並警告，Reply 註明。其他斷言不放寬。

## 限制與步驟

- 在 `<wt>/oh-my-moda` 執行 `bash /home/ubuntu/Workspace/oh-my-moda/scripts/cargo-limit.sh check -p oh-my-moda-agent -p oh-my-moda-cli --tests` 與 `python3 -I <wt>/scripts/py/module_lint.py`，都通過才 commit（`SA-391:`）。
- 本機不跑 `cargo test`／`cargo build`。commit 後：`python3 -I /home/ubuntu/Workspace/oh-my-moda/scripts/py/quick_test.py test oh-my-moda-cli sa391_`（項數大於 0），另跑 `d275_`、`d235_`、`sa381_`、`sa390_`，以及 `test oh-my-moda-agent --lib`。
- 不執行 `task_pr.py`、不合併、不移除自己的 worktree；不用 `git add -A`、`git stash`、`git reset --hard`。
- `<wt>/docs/usage.md` 代理定義檔一節（約 1476～1510 行）補 `isolation`，從「尚未支援」清單移除（標「v0.12.0 起，尚未出版」）；做法記在 `<wt>/docs/notes/swe/SA-391.md`。
- 結果寫在 `## Reply` 之後（`###` 標題），通知 lead，停下等審查。

## 要問 sa（不自行發明 CC 行為；不擋其他部分）

1. 沒有遠端且在功能分支：C9 是從 HEAD 起，REQ-189 的 `fresh` 會取本機 `main`／`master`。
2. 只有 ignored 新檔時 CC 是否移除（本單取保留）。
3. 從子目錄啟動、或主會話本身在 linked worktree 時，worktree 建在哪裡、子代理目錄是哪個。
4. plan 模式是否仍建立；`--agent` 主會話的 `isolation` 是否生效（本單不套用）。
5. 子代理的指示檔、內嵌 MCP 行程用哪個目錄（本單沿用主會話）。

## 派工前確認（lead，附 triage 取值）

1. `Entry::Isolated` 同時拒絕 `Enter` 與 `Exit`：REQ 未寫、CC 未測，取拒絕。
2. 呼叫取消時一律保留（與 C10 有差，可能累積殘留目錄）。
3. 有 ignored 檔就保留：子代理跑建置後多半會留下目錄。取保留。
4. 起點依 REQ-189 會使 AC-332-18 在無遠端功能分支上可能不過：需 sa／pm 定案。
5. `--agents` 的 `isolation` 型別錯誤（`definitions/validate.rs:181`）是否一併放寬（取：非字串維持現狀，只放寬無效字串值）。

## Reply

### Lead 裁決（2027-01-01）：規格採用，等第 4 點定案後可派

1. 隔離子代理與其孫代理內，`EnterWorktree`、`ExitWorktree` 都拒絕。採用；這是防止離開隔離的必要條件。
2. 呼叫被取消時一律保留。採用；下次啟動不自動清除，使用說明要寫明目錄位置與手動清除方式。
3. 有被忽略的新檔時保留。採用，並在結果寫明「只有被忽略的檔案」與目錄大小，因為建置產物可能很大。sa 測出 CC 會移除時，再由 pm 決定是否放寬。
4. 起點：以 sa 對 CC 的實測為準，pm 定案。lead 傾向 `isolation` 與 `EnterWorktree` 用同一個起點規則，不做兩套；AC-332-18 與它牴觸時改 AC。
5. `--agents` 的 `isolation`：非字串維持報錯，無效字串忽略並警告。採用。

SA-427、D-422 合入後再從 main 開 worktree。

### Lead 定案（2027-01-01）：sa 五點實測完成（21ec86b56、22883b5ab）

- 起點：`fresh` 有遠端取 `origin/<預設分支>`，無遠端取 HEAD；`isolation` 與 `EnterWorktree` 同一函式。函式由 D-432 先修，本單只呼叫，前置加 D-432。AC-332-18 不改。
- 只有 ignored 檔時 CC 會移除 worktree；本單維持保留，因為移除不可逆，屬較保守的差異；PM 已核准（REQ-332 末節）。
- 其餘照 CC：從子目錄或 linked worktree 啟動都建在主 repo 根；plan 模式仍建；`--agent` 主會話的 isolation 不生效；子代理沿用主會話的指示檔，MCP 的 cwd 仍是主工作樹。

### lead 稽核（2027-01-01）

未派。等 SA-427、D-422（PR #1162）、D-432（PR #1170）合入。
