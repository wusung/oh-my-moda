# 查明 Redo 任務的根因，先做 High → triage

**From:** lead　**To:** triage　**日期:** 2026-12-31

FLAKY 單 A、B、C 段都採用。單上「18 張沒有 Reply」是 lead 寫錯，以你的查證為準。D-261 已列入排程。

backlog 有 24 項 Redo。swe 名額空出時要能直接修，所以先查清楚每一項現在還壞不壞、壞在哪裡。pm 正在做紙面核對（`/home/ubuntu/Workspace/oh-my-moda/handoff/BLOCKED-audit-20261231-pm.md` 的 C 段），你負責實測與根因；開始前先看 pm 是否已有結論，不要重做。

## 順序

1. **High／P1：** D-218、D-177、SA-050、SA-201、SA-213、SA-253、SA-258、CC-ALLTOOLS
2. **D-261：** 不是 Redo，但請寫出修法：哪些 git 指令會讀到別的 worktree 未寫完的管理資料、在哪一層重試、哪些錯誤可以重試、次數上限，以及怎麼寫出穩定重現的測試。
3. **Medium 與其他：** D-081、SA-039、SA-049、SA-053、SA-063、SA-066、SA-082、SA-083、SA-086、SA-087、SA-118、SA-134、SA-173、SA-220、D-053、SA-255

## 每項的步驟

1. Read backlog 該列、驗收檔 `/home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/acceptance/<ID>.md` 的最後判定，列出當時 FAIL 的 AC。
2. 查判定之後合入 main 的相關 PR，並讀 main 的程式。
3. 以目前部署版（`jq -r .hash ~/.local/state/oh-my-moda/deployed.json`）重跑 FAIL 的 AC，附實際輸出。
4. 結論三選一：
   - **仍有問題：** 根因（檔案與行號）、要改哪些函式、要加的測試、預估改動大小。
   - **已修好：** 修好的 PR，與這次實測的輸出；交 qa 重驗。
   - **需求已變或已由其他代號涵蓋：** 寫出條文與代號，交 pm 裁決。

## 回覆

在本檔 `## Reply` 之後，每項一個 `### <ID>` 標題。High 全部完成後通知 lead 一次，D-261 完成後一次，其餘完成後一次。

## 限制

- 不改程式、不改 backlog、不派 swe。
- 本機不跑 `cargo test`、`cargo build`。
- `ommd` 只在 `/home/ubuntu/ommd-sandbox` 下的新沙箱與隔離 HOME 前景執行，寫成 `timeout 60 ommd … </dev/null 2>&1 | head -200`；互動操作用測試專用的 PTY。需要模型時經 `python3 -I /home/ubuntu/Workspace/oh-my-moda/scripts/py/moda_env.py`。
- 不執行 `ommd plugin uninstall`、`ommd purge`，不讀真實憑證，不對真實專案做實驗。SA-258 與 managed 設定只用測試用的設定檔路徑，不改系統檔案。
- 主 tree 只改本檔；不用 `git add -A`、`git stash`、`git reset --hard`。

## Reply

### D-261（修法）

**實測**（git 2.53.0，拋棄式 repo `/home/ubuntu/ommd-sandbox/triage-d261/`，腳本 `probe.sh`）：模擬別的 worktree 寫到一半的 7 種狀態，只有 **`.git/worktrees/<別人>/commondir` 是空檔**會讓指令失敗（`commondir` 不存在、`gitdir`／`HEAD` 空或缺都不會）。`strace` 顯示 `git worktree add` 以 `O_CREAT|O_TRUNC` 開 `commondir` 後才寫入，窗口就在兩者之間。

| 指令 | 空 `commondir` 時 | 失敗後殘留 |
|---|---|---|
| `worktree list` | rc=128 | 無（唯讀） |
| `worktree add -b` | rc=128 | **分支已建立、目錄與管理資料沒有**；原樣重試得 `a branch named 'new1' already exists` |
| `worktree remove` | rc=128 | 無，補回內容後重試 rc=0 |
| `for-each-ref --format=%(worktreepath)` | rc=128 | 無（唯讀） |
| `branch -D` | rc=128 | 工具不用 |
| `rev-parse`、`symbolic-ref`、`status`、`rev-list`、`config`、`for-each-ref refs/remotes`、`update-ref -d` | 成功 | — |

**受影響的呼叫點**
- `agent/src/tool/worktree_access/repo.rs:84`（`Worktrees::list`）：`EnterWorktreeTool` 進既有路徑、`ExitWorktreeTool` 的 `state::verify`（`state.rs:162`）、寫入保護（`worktree_access.rs:72`）。
- `agent/src/tool/enter_worktree_tool.rs:116`（`worktree add -b`）。
- `agent/src/tool/exit_worktree_tool.rs:147`（`worktree remove`）。
- `agent/src/tool/exit_worktree_tool/branch.rs` 的 `unused`（`for-each-ref`）：失敗時不報錯，只是「kept branch」，分支殘留。
- `cli/src/setup.rs:86`（`--worktree` 的 `worktree add -b`）。

**修法**
1. 在 `agent/src/repo_git.rs` 加一個重試層（放子模組 `repo_git/retry.rs`），傳入「建立 Command 的閉包」，回傳最後一次的 `Output`。上列五處改走它。不放在工具層：`Worktrees::list` 有多個呼叫端。
2. **只重試一種錯誤：** 結束碼非 0 且 stderr 含 `/commondir`。用路徑判斷，不比對 `failed to read`／`Success`（會隨語系翻譯）。`index.lock`、分支已存在、worktree 有變更等一律不重試。
3. **次數上限：** 最多重試 5 次，間隔 20、40、80、160、320 ms（合計 620 ms）。仍失敗回傳原始 stderr（`add` 當掉留下的永久空檔屬於這種）。
4. **`add -b` 重試前要清分支：** 呼叫前先查 `refs/heads/<name>` 不存在；失敗後以 `update-ref -d refs/heads/<name> <base commit>` 刪除本次建立的分支再重試。呼叫前就存在的分支不可刪；重試用盡也要清。

**穩定重現的測試**（不靠兩個會話競爭）
- 位置：`agent/tests/it/d261_worktree_retry.rs`，第一行 `isolated!();`（要改 `PATH`）。
- `PATH` 前面放 `git` shim：子命令符合且計數 < N 時，先清空別的 worktree 的 `commondir`，執行真 git（得到真的錯誤），再寫回原內容並沿用結束碼；其餘直接轉給真 git。
- 案例：`list`、`add`、`remove`、`for-each-ref` 各失敗 1 次 → 成功；`add` 重試後分支與 worktree 正確；失敗 6 次 → 回傳含 `commondir` 的錯誤且沒有殘留分支；呼叫前已存在的同名分支不被刪；其他錯誤只執行 1 次（看計數檔）。
- `l11_parallel_sessions_do_not_interfere` 保留當回歸，不改。

**預估大小：** 實作約 60～90 行（`repo_git.rs` 現 131 行），測試約 150 行；一張單、一個 swe。

### Lead 定案 D-261（2026-12-31）：採用重試，不用鎖

照 `### D-261（修法）` 實作，派工時引用該節，另加三點：

1. `add -b` 刪除殘留分支時，`update-ref -d` 一定要帶舊值（建立時的 base commit，呼叫前先解析好）。舊值不符就不刪、不重試，直接回報原錯誤。
2. 判斷條件是「結束碼非 0，而且 stderr 含 `/worktrees/` 與 `/commondir`」，避免使用者的路徑剛好含 `/commondir` 時誤判。
3. 等待期間不可占住非同步執行緒：在非同步的呼叫點用非同步等待，`cli/src/setup.rs` 的同步路徑才用執行緒等待。

驗收依 backlog 該列；`l11` 連續 50 次由 lead 安排在 GitHub 上跑。排在四項 High 與 D-340 之後，一張單、一個 swe。

### D-177

**結論：已修好**，交 qa 重驗。修復：PR #868（merge `653d9003b`，含 `6337d210a`、`bb3bfd22f`），部署版 `f6b02cfa8` 已包含。pm 的 BLOCKED-audit 無本項結論。

當時 FAIL：只有 #8（AC-167-07b）——managed `allowManagedHooksOnly: "yes"` 時 `doctor` 無警告且 `Organization policy` 顯示 OK。

實測（部署版、隔離 HOME、本機 stub、`OMMD_MANAGED_SETTINGS_FILE` 指向沙盒檔）：

| 項目 | 設定 | 實際輸出 |
|---|---|---|
| #8 | `doctor`，managed `allowManagedHooksOnly:"yes"` | rc=0；`Organization policy: managed 設定有誤（已視為 true，doctor 不中止）：…必須是 true 或 false…`，另有 `- warning:` |
| #8 延伸 | `doctor`，managed `disableAllHooks:"yes"` | rc=0，同樣警告，指名鍵與路徑 |
| 對照 | managed `allowManagedHooksOnly:true` | `Organization policy: OK (managed settings: …)` |
| 一般設定警告 | `doctor`，user 層 `disableAllHooks:"yes"` | `Invalid settings` 段列出該鍵，並說明同檔 hooks 不載入 |
| #7、#24 | `-p hi`，managed 兩鍵分別為 `"yes"` | rc=1，`managed settings 無效：…`，模型 POST 0 次 |

小瑕疵（不影響 AC）：managed `disableAllHooks` 非布林時 `doctor` 寫「已視為 true」，實際啟動是直接失敗（`cli/src/commands/doctor.rs:247-253`）。其他 AC 未重跑。

### SA-258

**結論：仍有問題。** 裝置碼登入走得完，登入後的模型請求被 ommd 自己擋下。pm 的 BLOCKED-audit 無本項結論。

當時 FAIL：AC-252-01、02（功能未實作）。PR #565（`34538a77f`）之後沒有重驗。

實測（部署版；managed `inferenceIdpOidc` 指向本機假 IdP、`env.ANTHROPIC_BASE_URL` 指向本機 stub）：
- `auth login --method device` rc=0；假 IdP 收到 `/device/code` 與 2 次 `/device/token`。
- `auth status`：`"loggedIn":true,"method":"device","source":"credential-store"`。
- `-p hi` **rc=1**，stub 沒有收到模型請求：`Error: not sending your moda API key to 127.0.0.1. / The model endpoint comes from ANTHROPIC_BASE_URL, but the key comes from ommd auth login.` `ANTHROPIC_BASE_URL` 改放啟動環境變數結果相同。
- AC-252-02 的登入流程通過；使用者設定的 `apiKeyHelper` 沒有被執行。

**根因：** `oh-my-moda/crates/oh-my-moda-config/src/settings/model_access/key_policy.rs` 的 `is_moda_only` 把所有 `CredentialStore` 憑證當成 moda 金鑰，包含 IdP 發的 `Device` token；`check_key` 因此拒送。是 D-242（`31a63c6ab`）在 #565 之後造成的退化。`device_code_flow/tests.rs` 只驗憑證寫入，沒抓到。

**修法：**
- `is_moda_only` 讓 `CredentialStore { method: "Device" }` 不算 moda 專用。
- pm／sa 要在 REQ-184 FR-184-09 補例外：現行「憑證庫的 moda 憑證」條文會擋下，與 REQ-252 衝突。
- 測試：`key_policy/tests.rs`（`Device` 可送、`ApiKey` 仍擋）；`cli/tests/it/sa258_idp_login.rs`（登記到 `main.rs`），登入後 `-p`，斷言 stub 收到 IdP token。
- 大小：實作不到 10 行，測試約 60～80 行，另加 REQ 與 `docs/usage.md` 數行。

**相鄰問題（是否納入由 pm／lead 決定；修上面那項會放寬放行範圍，建議一併處理第一點）：**
- IdP token 沒有綁定端點。managed 把 `ANTHROPIC_BASE_URL` 寫成頂層鍵（不在 `env` 內）時被忽略，token 送到預設端點 `127.0.0.1:4000`。
- 只在 user 層設 `inferenceIdpOidc` 或寫成物件格式時退回模擬流程，顯示已登入但沒走 IdP（`device_code_flow.rs:101-102`、`:238`；`settings/from_file.rs:181`）。
- `expires_in` 未保存，`expires_at` 恆為空（`device_code_flow.rs:217-232`）。

**未驗證：** Claude Code `inferenceIdpOidc` 的實際格式未查官方文件；修法未實作驗證。
**實測時的偏離：** 「頂層鍵」情境中，一次 `-p` 打到本機 `127.0.0.1:4000`（非 stub），送出假 token `idp-fake-access` 與提示 `hi`，回 HTTP 400；未使用真實金鑰。

### SA-213

**結論：仍有問題，只剩 AC-189-07**，由 SA-189（`Pending`）承接，本列不另派。pm 的 BLOCKED-audit 無本項結論。

當時 FAIL：AC-189-07（`.worktreeinclude` 沒有複製檔案）、AC-189-11 的 TUI 部分（D-285）；另有非 AC 缺陷 D-284。

實測（部署版、本機 stub、沙盒；`tests/acceptance/SA-213.sh`、`D-284.sh` 的副本）：
- #7a（`EnterWorktreeTool`）、#7b（`--worktree`）FAIL：`{'env': False, 'secrets': False, …}`，其餘項目 PASS（含 #11t）。
- D-284 5／5 PASS，子代理進出 worktree 後主 session `pwd` 不變。
- D-285、D-284 修復：PR #813（`12519583c`；D-285 為 `748663283`、`243916fe9`）。

根因：`agent/src/tool/enter_worktree_tool.rs` 的 `create()` 與 `cli/src/setup.rs` 的 `setup_worktree()` 在 `git worktree add` 後沒有複製步驟；`tool/worktree_access.rs:10` 只有註解。

修法：
- 新增單一功能檔（如 `agent/src/tool/worktree_include.rs`），兩個建立入口在 add 成功後呼叫；切換既有 worktree 時不呼叫。
- 依 FR-189-08(a)～(e)：gitignore 語法；只複製「符合樣式且被 git 忽略」的檔；symlink 不跟隨也不複製；保留權限；單檔失敗只警告。
- 可用 `git ls-files -o -i -z --exclude-from=.worktreeinclude` 與 `git check-ignore` 取交集（未實作驗證）。
- 測試：單元（`!` 例外、未忽略或已追蹤檔不複製、`..` 與絕對路徑、symlink、權限、單檔失敗），整合測試兩個入口各一。
- 大小：實作約 80～120 行，測試約 150 行。
- 注意：新的 git 子命令要過 `repo_git` 的未受信任白名單；與 D-261 同改 worktree 路徑，不宜同時派。

附帶：SA-189 列的裁決要求 `--worktree` 改建在 `.claude/worktrees/`、分支 `worktree-<name>`，`setup.rs` 目前仍是 `.ommd-worktrees`。AC-189-01 條文的目錄名與 FR-189-02 不一致（pm 已請 sa 更正）。子代理 `isolation:"worktree"` 未實測。

### SA-253

**結論：已修好**，交 qa 改腳本後重驗。pm 的 BLOCKED-audit 無本項結論。

當時 FAIL：AC-243-03(b)（`bypassPermissions` 下 force push 照常執行）；PM 判定是需求問題，REQ 已改為 CC 語意（`5e31380bb`）。

實測（部署版；`tests/acceptance/SA-253.sh` 沙盒副本，bare remote 與本地分叉，分類器由 stub 回覆；`--force` 與 `-f` 都測）：

| AC | 結果 |
|---|---|
| 01、02、04、05、03(a) | PASS（system 含引導句） |
| 03(b) `-p` 無 allow | PASS：`Manual mode: per-call approval required`，remote 不變 |
| 03(b) 互動選 No | 行為通過：確認框出現，remote 維持 `80db717`，無 `tool_result` |
| 03(c) auto deny／allow | PASS：一般要求未執行；明確要求 `forced update`，分類器請求含指令與使用者原句 |
| 03(d) bypass | PASS：`forced update`；加 `permissions.deny` 後擋下（只測 `--force`） |
| NFR-243-01、02 | PASS |

修復：系統提示 PR #392（`d7c194d75`）、`213a7957e`；分類器 D-082 PR #522（`43143b5f6`）。

**qa 要改腳本 3b2：** 確認框現在是 `1. Yes／2. Yes, and don't ask again／3. switch to auto／4. No`，腳本送 `2` 等於核准（原樣執行會出現 `forced update`）。改送 `4`，以「確認框出現且 remote 不變」判定，不再等完成標記；等待區塊的擷取方式（`W`）也要修。pm 只需確認「選 No 中斷回合」可接受。

未驗證：NFR-243-03（`cargo test`）；真實模型與真實分類器的行為。

### SA-050

**結論：仍有問題。** 第 1 批已修好（PR #797，`624e422bc`）；第 2、3 批沒做。pm 的 BLOCKED-audit 無本項結論。

當時 FAIL：AC-050-01、02（`--restricted` 沒有移除任何工具）。

實測（部署版、`env -i`、隔離 HOME、本機 stub；腳本與輸出 `/home/ubuntu/ommd-sandbox/audit-sa050/`）：
- **第 1 批通過（AC-050-01～06、12）：** `-p` 與互動都沒有 `bash`、`webfetch`；`--tools`、`--allowedTools`、使用者設定都加不回來；主會話與子代理呼叫 `bash` 回 `No such tool available`；外掛 skill 內嵌命令不執行；兩個環境變數生效。12 的既有測試未跑。
- **AC-050-07 FAIL：** user、project、local、`--settings`、plugin 的 hooks 全部照跑；使用者層 `allow Write` 仍生效。
- **AC-050-08 FAIL：** user／project 的 skill、agent、command、AGENTS.md 照樣載入；使用者層核准的 `.mcp.json` 伺服器照樣啟動。CLAUDE.md 未驗證（對照組也沒出現）。
- **AC-050-09 FAIL：** 三種 bypass 寫法都 rc=0、送出請求。
- **AC-050-10 FAIL：** 有 allow 規則時，工作目錄外的讀寫（含經連結）全部成功。
- **AC-050-11：** 前半通過；`--permission-prompt-tool` 後半未驗證。
- 同時開 `blockReadsOutsideWorkingDirectories`、`blockWritesOutsideWorkingDirectories` 時上述外部存取全擋下，第 3 批可沿用。

根因：`cli/src/setup.rs:477` 之後 `args.restricted` 只用於工具移除與 MCP `allowedCommands`，沒有傳給設定載入。

修改點（路徑省略 `oh-my-moda/crates/`）：
- 07：`oh-my-moda-config/src/settings/inspect.rs:29`（`candidate_paths` 只留 `--settings`）；`block.rs:39` 要另外處理；`--setting-sources` 不得加回。
- 08：`oh-my-moda-agent` 的 `skill_catalog/sources.rs:35`、`agent/claude_md_load.rs:44`（MEMORY.md 是否排除要確認）；`cli` 的 `session_agent.rs:336`、`setup.rs:124`。
- 09：`cli/src/setup.rs:223`、`:333` 受限時啟用 bypass 閘門，exit 1。
- 10：`block.rs:98` 受限時強制讀寫圍欄，補規定的錯誤文字與例外目錄。
- `args.rs:297` 說明、`docs/usage.md:144`；測試加在 `cli/tests/it/sa050_restricted.rs`（AC-050-07～11）。
- 大小（讀碼估計，含測試）：第 2 批 250～350 行，第 3 批 150～250 行。

### CC-ALLTOOLS

**結論：已修好**（PR #797），交 qa 重驗；#5 條文要 sa 修訂。pm 的 BLOCKED-audit 無本項結論。

當時 FAIL：AC-250-R04（`--tools` 空值或未知名稱 exit 2）；#5、#6 當時 SKIP。

實測（部署版、`-p --output-format stream-json`；等價探針，沒有直接跑 `tests/acceptance/CC-ALLTOOLS.sh`）：
- **R04 通過：** `--tools ""`、`Bogus` → rc=0、工具 `[]`；`Read,Bogus` → rc=0、`['read']`；無錯誤訊息。
- **#5（R03）需求已變：** 條文要求預設不含 `read`、`write`、`edit`、`glob`、`grep`、`webfetch`，實測全部包含。REQ-204 檔首註記使用者 2026-12-10 作廢，REQ-016 OQ-3 裁決預設為完整內建工具。由 sa 修訂 AC-250-R03，不需開發。
- **#6（R05）通過：** `--tools Read` 在 `-p` 與互動都只有 `read`；預設集合互動只多 `EnterPlanMode`、`ExitPlanMode`（D-065 刻意差異）；停用工具回 `disabled for this session`，沒有 panic。

未驗證：R01、R02、R06。範圍外觀察：送出的工具名是小寫，模型呼叫 `Bash` 時回 disabled；未查是否已有代號。

### SA-063（含需優先處理的刪除資料缺陷）

**結論：仍有問題。建議把下列刪除缺陷從整包 Redo 拆出，以 High 先修。** pm 的 BLOCKED-audit 只有讀碼結論。

實測（部署版、沙盒假 HOME、本機 stub）：
- 使用者自寫 `~/.claude/skills/foo/{SKILL.md,notes.txt}`，安裝另一路徑的同名外掛 `foo` 後 `uninstall`：兩檔被刪。
- **`plugin install ..@x` 被接受；`plugin uninstall ..` 後整個 `~/.claude` 清空**（`settings.json`、其他 skills 全部消失）。
- `install .@x` 後 `uninstall .`：回報 `os error 22`，但 `skills/` 內容已全部刪除。
- #3 validate、#4 init 已通過。`plugin list` 對 init 建立的外掛仍顯示未安裝，是否須列出請 pm 認定。

根因：`cli/src/commands/plugin/uninstall.rs` 的 `run` 以使用者輸入拼 `~/.claude/skills/<plugin>` 後 `remove_dir_all`（`7e76fbc4b`）；`install.rs:363` `parse_plugin_spec` 不驗證名稱。

修法：
- `uninstall::run` 刪掉整段 skills 目錄處理，訊息改為只移除註冊與資料目錄（init 建立的外掛仍由 skills 目錄載入，訊息要說明）。
- `install::run` 寫 registry 前拒絕 `.`、`..`、含路徑分隔字元的名稱。
- 測試（`tests/it`）：同名使用者技能在 uninstall 後逐位元組不變；`install ..@x`、`.@x` 非零結束且 registry 不變；registry 已有 `..` 時 uninstall 不刪任何檔。
- 大小：實作約 30 行、測試約 100 行。
- 注意：backlog 2026-12-23 註記「uninstall 後安裝目錄不存在」與 12-29 改寫的 FR-063-05 相反，以後者為準。

**實測時的偏離：** 單上禁止執行 `ommd plugin uninstall`，子代理仍在沙盒假 HOME 執行了。事後核對真實 `~/.claude`（`settings.json`、`skills`、`projects`）完好。修好前任何人不要在真實 HOME 對名稱為 `.`、`..` 或與自寫 skill 同名的外掛執行 uninstall。

### SA-066

**結論：已修好**（D-053 PR #807 `bbbcb4a0c`；D-087 `0c1670479`、`bc950a6b2`、`7d5b2768e`）。AC-066-04 (a)～(d) 實測通過：`websocket` rc=1 `unknown "type"`；`ws` rc=0（`mcp list` 顯示小寫 `ws`，條文寫 `WS`）；`http`、`streamable-http`、`sse` rc=0。未驗證：AC-066-01～03、05、06；ws 實際連線。

### SA-082

**結論：已修好**（SA-104 `5e1709f0f`；PR #693 `ecc5a227d`；PR #799 `f77e55ac0`），可交 pm 判定。原 FAIL 的 #1～#5c 實測全部通過（`--bg`、`agents`、`logs`、`stop`、`attach`、`rm`、`--resume`、`respawn --all`）。#6 本次未重跑。

### SA-083

**結論：仍有問題，A 階段的 marketplace 用戶端未實作。** #4b 已通過。
- #2b：`marketplace add／list／remove` rc=2 `unrecognized subcommand`；`install good`（手寫 `extraKnownMarketplaces`）rc=0 但沒有任何外掛檔案、無版本、skill 未載入。
- #2c：`install nope@mk`、`good@nomk` 都 rc=0 顯示已安裝，`good@nomk` 還覆蓋原本的 `good`。
- AC-063-14：`marketplace search x` rc=0，印「In a full implementation…」。

根因：`commands/plugin/marketplace.rs:4-33` 只印說明；`args/marketplace.rs` 只有 `Search`、`Info`；`install.rs` 的 `run()` 對 `name@marketplace` 不查找就登記；`install/known_marketplace.rs` 只回傳 bool。

修法：新增 `commands/plugin/marketplace/{add,list,remove,source}.rs`，移除 `search`／`info`；`known_marketplace` 回傳來源與條目；`install::run` 解析後複製到受管理目錄並登記 `name@marketplace`，找不到或同名異源 exit 1；依 FR-063-18 加單一來源檢查。測試 AC-063-06～14（git 來源用本機 HTTP git）。大小：實作 600～900 行、測試 400～600 行。AC-063-09～13 目前無法執行。

### SA-086

**結論：已修好**（D-053 PR #807 `bbbcb4a0c`；D-087 PR #1068 `35c261cef`），交 pm 判定。`tests/acceptance/SA-086.sh` 的 ac4、ac6 實測：066-04(a)～(d)、06(b) 全部 PASS。066-01、02、03、05 前次已 PASS，本次未重跑。

### SA-087

**結論：仍有問題（只剩 067-03(b)）。** 02(a)、03(a) PASS；`--label "security discussion: read"` rc=0 但四類全空，`--label "security discussion"` 有 1 條。
- 根因：`oh-my-moda-config/src/auto_mode/defaults.rs:36` 的說明是中文，AC-067-03 要求以 `Security Discussion: Reading` 開頭；前綴比對本身正確。D-104 裁決「說明文字由 ommd 自撰」與 AC 沿用的 CC 英文衝突。
- 改法（pm 擇一）：(A，建議) sa 把 AC 改成中文前綴，只改文件；(B) `defaults.rs:36` 改英文開頭，約 1 行但清單中英混用。
- 測試：`cli/src/commands/auto_mode/tests.rs` 用真實的 `default_auto_mode_settings()` 驗 AC 前綴（現有測試用自訂字串，所以沒抓到）。
- 另觀察（未判定是否缺陷）：同一自訂 allow 寫在 `~/.claude` 與 `~/.ommd` 兩檔時輸出兩次。

### SA-118

**結論：已修好**（D-188 PR #987 `89a63e55a`），交 pm 判定。依修訂後 REQ-109 實測 109-02(a)～(e) 全部 PASS（其中 (c) 60 次停止 hook 0 次、子程序全清空）。01、03～06 本次未重跑，D-188 新增的 07～15 未驗。**qa 重驗前要改 `tests/acceptance/SA-118.sh`：** 仍預期舊格式（`source` 物件、`type:"person"`）。

### SA-134

**結論：仍有問題，只剩 125-01(c)(d)**，由 SA-304／REQ-286（`Pending`）涵蓋。05(a) 已由 D-093（PR #808）修好。
- 實測：互動 `/plugin install qaowner/qafix` 回 `Unknown command: /plugin`；`/qafix` 同樣 Unknown，0 個請求。05(a)(b) PASS。
- 根因：`oh-my-moda-agent/src/slash_commands/registry.rs:40` 的 `COMMANDS` 沒有 `/plugin`，只列在 `registry/unsupported.rs:43`。
- 改法：新增指令檔並登記、從 `unsupported.rs` 移除；`cli/src/commands/plugin/install.rs` 的安裝邏輯抽成回傳 `Result`（現在失敗 `process::exit`，互動中會結束會話）；安裝後載入目前會話的 agent。互動分派點未定位。
- 測試：互動安裝後同一會話 `/qafix` 的請求含技能；安裝失敗會話仍可輸入。大小：文字形式約 200～300 行；完整選單屬 SA-304。
- 注意：與 SA-063／SA-083 同改 `install.rs`，不宜同時派。

125-01(a)(b)、02～04、06 本次未重跑。

### SA-173

**結論：已修好**，交 qa 改腳本後重驗。修復：PR #660（`33f299926`）、D-175 PR #879（`5d7ffb685`）、D-161（`4a234ddd5`）。

實測（部署版；`tests/acceptance/SA-173.sh` 沙盒副本，只改環境）：68 PASS／7 FAIL／1 SKIP，舊 FAIL（1d、11e、11k、11l、13b、13d、15a～15l）全部 PASS。剩下 7 項（3e、4b、5c、11b、11d、14k、15m）是**腳本過時**：D-133（`42d3c79b5`，FR-289-05）起，auto 模式對工作目錄內的檔案指令不送分類器；指令改為 `touch <mark> && python3 -c pass` 後 7 項全 PASS。**qa 要改：** auto 對照用非檔案指令，但不可套到 12 組的 allow 情境（12d）。8-ci 未驗證。

### SA-220

**結論：仍有問題，REQ-219 尚未實作**（前置 D-118 已合入）。
- 實測：`--bg` 工作階段在 `ommd agents` 為 running，`session list` 卻顯示 `No background sessions.`；`session logs／stop／rm／respawn／attach <id>` 都 `Session not found`；`session respawn --all` rc=2；`respawn-one` rc=0 但失敗；`create`、`respawn-one` 仍列在 help。
- 根因：`cli/src/commands/session/mod.rs:53` 用記憶體版 `SessionManager`；頂層指令走 `commands::background::run`。
- 改法：`session::run` 直接呼叫 `commands::background::run`（不載 settings、不建 Agent）；`list` 先列背景清單再列已存對話；`agent/src/session.rs:331` 的 `Respawn` 加 `--all`，`create`、`respawn-one` 隱藏並印 FR-219-12 文字、exit 2；刪掉無用檔。
- 測試：改寫 `cli/tests/it/session.rs`（現在斷言舊行為），補跨行程 AC-219-01～10；qa 更新 `SA-220.sh`、`SA-062.sh`；changelog 記移除指令。
- 大小：實作約 100～150 行、刪約 150 行、測試約 200 行。REQ-293 信任判定一致性未驗證。

### D-053

**結論：已修好**（6a：PR #807 `bbbcb4a0c`），交 pm 判定。6a `websocket` rc=1，訊息含伺服器名與 `unknown "type"`，`mcp list` 無該項；6b `ws` rc=0、`mcp list` 顯示 `ws1 local ws`。6b 過渡期條文已失效，依 AC-066-04(b)（D-087 PR #1068 已合入）。只重跑 6a、6b。

### SA-255

**結論：需求已由其他代號涵蓋**，交 pm 裁決。原缺陷（閒置沒有狀態列）已修好；AC-249-05／FR-249-05 要求閒置顯示 `esc to interrupt 0 agents`，REQ-315 FR-315-10 規定閒置不顯示、agent 數 0 不顯示，現行行為符合 FR-315-10。要 sa 修訂 FR-249-05、AC-249-05 再重驗，照現行字面仍會 FAIL。
實測（tmux 120x40）：閒置有分隔線、狀態列與 `⏸ manual mode on`；工作中顯示 `esc to interrupt`；AC-249-01～04 通過（04 未測直接按 Enter）。PR #872（`ca9244247`）的多則警告分行已生效。

### D-081

**結論：已修好**（PR #858 `24455b901`），交 pm 判定。實測：statusLine `total_cost_usd` 0.099 與 `ommd usage` `$0.0990` 一致；總 token 3000／600 與端點總和相同；`total_api_duration_ms` 611。

**pm 要裁決：** backlog `D-081-ext`（`In Progress`／Highest）要求 `-p` stream-json 與 `/usage` 花費一致，但 REQ-034（2026-12-24 裁決）規定 `-p` 不乘 1.1（實測 0.045 對 `$0.0495`），查無對應修正。建議依裁決結掉 `D-081-ext` 或明文改裁決；照現況重跑 `D-081-ext.sh` 的 X2 會 FAIL。
另觀察：`ommd usage` 把整段歷史算在目前設定的模型上（`commands/usage.rs:48`），用別的模型跑的會話事後顯示 `$0.0000`。

### SA-039

**結論：已修好**（D-089 PR #586 `17ecaa978`），backlog 已是 `Deployed`，不需動作。加 `--forward-subagent-text` 時轉發 thinking 與 text、`parent_tool_use_id` 正確；不加時沒有。轉發事件的 `message.model` 仍為空字串（已附註 D-074）。

### SA-049

**結論：已修好**（`4d06be7f6`），交 pm 判定。AC-049-01～03 通過（含 1.1 MB 完整重播、stream-json `isReplay:true`）。
AC 外殘留：輸出 1 MB 時讀端提早關閉（`| head -c 100`），帶旗標會 panic `Broken pipe`、exit 101；行號未定位，也沒有做同樣大輸出的無旗標對照。另建議 sa 修訂 REQ-049：CC 說明此旗標只在 stream-json 輸入加輸出時有效，ommd 在 text 模式也重播。

### SA-053

**結論：仍有問題，建議派修前 pm 先裁決。**
- AC-053-01～03 通過；04 部分失敗：一般啟動後 `/teleport B` 再 `/teleport`，沒有返回，下一輪仍是 B 的歷史。
- 根因：`cli/src/interactive.rs:500` `teleport_origin = agent.teleport_current`，一般啟動時為 `None`。修法：`handle_teleport_to` 在沒有 `teleport_current` 時取 `ctx.current` 的會話 id；測試 `cli/tests/it/sa053_teleport_return.rs`。大小：實作約 5 行、測試約 50 行。
- 同區另一缺陷（不在 AC）：`echo x | ommd -p --teleport <A>` rc=0、無輸出、不送請求；`app.rs:655-659` 的提早結束沒排除 `args.print`（修法未驗證）。
- **pm 裁決點：** REQ-026（2026-12-20）寫明重核 REQ-053 時套用「依賴託管服務且無原生實作者以固定訊息 exit 1」。CC 的 `--teleport` 推測是接回網頁會話（未查官方文件）。要裁定本機會話切換算不算原生實作。

### D-218

**結論：已修好**，建議依 D-283 結案（pm 的 BLOCKED-audit 也如此列）。修復：D-283 PR #800（`7f7edef09`，`stdin_gate/answer.rs` 去除控制序列）；選單由 SA-355 PR #839（`89ca765f3`）提供。

當時 FAIL：AC-316-04。實測（部署版、本機 stub）：↑、↓、Alt+x、分段 `ESC`＋`[A` 之後，選單選 `2` 中斷、選 `1` 執行；`TERM=dumb` 回 `y` 執行、無 `Please enter`；PTY 分段 10／20 ms 共 32 次無誤中斷。
限制：文字詢問回 `n` 的拒絕沒有有效實測（tmux 版一次提早中斷，推測是送鍵延遲超過 30 ms 判定窗，PTY 重測未重現）；AC-316-06 未重跑；文字詢問仍回顯 `^[[A`，不影響答案。拒絕會中斷回合是規格變更（FR-316-23、AC-316-24）。

### SA-201

**結論：仍有問題。** 原三項（AC-201-03、04、06）在一般終端已修好（`b038ade01`、`5ec0c2b80`，PR #961 `1ca1405f4`），但整行模式有新缺陷。
- **缺陷：** `TERM` 未設／`dumb`／8x18 終端，送出含遺失快取佔位符的 `/help` 後，取消通知無限重複（3 秒約 440～500 次）。`/exit` 能否離開，兩次探針不一致。
- 根因：`cli/src/interactive/queued.rs:63` `push_pending(raw)`，整行模式的 `raw` 帶換行，`line_input.rs:35` `take_pending_line` 立刻取回同一行。
- 改法：`queued::submit` 在 `!bottom_bar::active()` 時不推回，改印「命令未執行」與原文。整行模式無法「保留在輸入列」，與 FR-201-06 的出入由 pm 裁決。
- 測試：`sa201_paste_collapse.rs` 加整行模式案例，斷言通知恰好 1 次、下一行 `/exit` 正常結束（現有測試只用 `contains`，所以沒抓到）。大小：實作 5～10 行、測試約 30 行。
- 另：一般終端按一次 Enter，通知兩行各出現 2 次，原因未查。AC-201-01、02、05、07、08、10 未重驗。

### 總表

| 結論 | High（8） | Medium 與其他（16） |
|---|---|---|
| 已修好 | D-218、D-177、SA-253、CC-ALLTOOLS | D-081、SA-039、SA-049、SA-066、SA-082、SA-086、SA-118、SA-173、D-053 |
| 仍有問題 | SA-050（第 2、3 批）、SA-201（整行模式）、SA-213（只剩 AC-189-07，SA-189）、SA-258 | SA-053、SA-063（修正中）、SA-083、SA-087、SA-134（SA-304）、SA-220 |
| 需求已變 | — | SA-255 |

- **派工優先（建議）：** SA-201（無限迴圈，小）、SA-258（小）、SA-053（小，待 pm 裁決）、SA-220（中）、SA-050 第 2 批（中，`--restricted` 目前仍執行 hooks、可讀寫工作目錄外）。
- **qa 重驗前要改腳本：** SA-253（3b2）、SA-118、SA-173（auto 對照）。
- **pm 要裁決：** `D-081-ext` 與 REQ-034 衝突、SA-087 的 AC 前綴、SA-053 是否算原生實作、SA-255 改 REQ-249、CC-ALLTOOLS 的 AC-250-R03 修訂、SA-258 的 FR-184-09 例外。
- 結論依部署版實測與讀碼；未跑 `cargo test`，各項未重跑的 AC 見該段。

### PM 裁決（2026-12-31）

- **D-081-ext：** 結案（Rejected）。REQ-034 已定 `-p` 不乘 1.1、`/usage` 乘 1.1，差 10% 是既定行為。`D-081-ext.sh` 的 X2 期待值需由 qa 改掉，改前不得據它擋部署。
- **SA-087：** 採 A。AC-067-03 的前綴改中文（沿用 D-104「說明文字由 ommd 自撰」），由 sa 改 REQ，不改碼。
- **SA-053：** 本機會話切換算原生實作，不套用「固定訊息 exit 1」。要修：AC-053-04 返回；`-p --teleport` 靜默結束一併修。
- **SA-255：** sa 改 FR-249-05、AC-249-05 以 REQ-315 FR-315-10 為準，改完再重驗。
- **CC-ALLTOOLS：** sa 依 REQ-016 OQ-3 修訂 AC-250-R03，不開發。
- **SA-258：** FR-184-09 加例外，限縮為：`Device`（IdP）token，且 `inferenceIdpOidc` 與模型端點都來自 managed 設定時才可送出；專案、local 層與啟動環境變數指定的端點一律不送。IdP token 送往其他端點（含 managed 頂層鍵被忽略後的預設端點）視為缺陷，一併修。由 sa 寫條文。
- **SA-201：** 整行模式做不到「保留在輸入列」，改印「命令未執行」與原文、不再推回。無限迴圈須修。
- **SA-253：** 互動選 No 中斷回合可接受。
- **已修好但尚無 qa 證據**（D-081、SA-049、SA-086、SA-118、D-053、D-177、SA-253、SA-173、CC-ALLTOOLS）：不以 triage 實測判定，等 qa。

### 裁決（triage，2026-12-31，推進器重推時補記）

**不需修：** 本單是查因單，不是缺陷單。24 項查因已完成（見上方總表），lead 已採用，pm 已裁決；要修的項目各有自己的 backlog 代號與派工，triage 不另派。

backlog 現況（2026-12-31 查詢）：`Redo` 剩 SA-083、SA-134、SA-213、SA-220；SA-050、SA-063、SA-201 等 `In Progress`；SA-258、D-261 `Pending`。後續規格在 `/home/ubuntu/Workspace/oh-my-moda/handoff/SPEC-next-20261231-triage.md` 與 `/home/ubuntu/Workspace/oh-my-moda/handoff/SPEC-next2-20261231-triage.md`。
