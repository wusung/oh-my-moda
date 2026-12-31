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
