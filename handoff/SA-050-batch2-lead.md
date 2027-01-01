**Task ID:** SA-050
**From:** lead　**To:** swe-20262787　**Worktree：** `/home/ubuntu/Workspace/oh-my-moda-wt/SA-050-swe-20262787`（分支 `SA-050-swe-20262787`，以下簡稱 `<wt>`）
**需求：** `/home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/requirements/sa/REQ-050-restricted.md` 第 2 批：FR-050-06、07、08，AC-050-07、08、09、13～16
**位置清單：** `/home/ubuntu/Workspace/oh-my-moda/handoff/SPEC-next-20261231-triage.md` 第 1 節（以下簡稱「清單」，先讀完再動手）

# `--restricted` 第 2 批：設定來源、自動探索與 bypassPermissions

`--restricted` 用在不信任的專案，目前使用者、專案、local 的 hooks 仍會執行。漏掉任何一處讀取就是漏洞。第 3 批（檔案範圍）不在本單。

## 設計

1. **行程全域狀態**：在 `cfg` 新增 `restricted::active()`，寫法比照 `safe_mode`。由旗標、`OMMD_RESTRICTED=1`、`CLAUDE_CODE_RESTRICTED=1` 決定，**必須早於 `cli/main.rs:125` 的 `settings_env::apply`**，否則使用者層 `env` 已寫進行程。之後不可被任何設定檔的 `env` 改變。旗標優先於環境變數的 `0`。`cli/src/main.rs` 現 197 行、上限 200：初始化放進 `args::launch_paths::apply` 那一行或該函式內，不另加行。
2. **設定檔**：`candidate_paths` 在受限時只留 custom。清單 B 段不經過它的檔案（`block.rs`、`autocompact_window.rs`、`known_marketplace.rs`、`auto_mode/reset.rs`）逐一處理；非受限時的讀取順序與內容不可改變。
3. **寫入端**：清單 C 段在受限時不寫入使用者、專案、local 設定。會話內的斜線命令只影響本次會話，並告知使用者；一次性的子命令（`import`、`auto-mode reset`、`statusline`）exit 1、檔案不變。
4. **自動探索**：清單 D 段每一列照「處理」欄做，特別是容易漏的：`@檔案` 帶入的子目錄指示檔、code review 的獨立入口、會話紀錄內存的代理 prompt、output style、`accepted-programs.json`、`mcp list` 會啟動伺服器。
5. **已安裝的外掛**：登錄檔中的外掛全部不載入，`--plugin-dir`、`--plugin-url` 照常。ommd 沒有 `enabledPlugins`，AC-050-14 的外掛部分延後，等該功能有需求時再做；`--settings` 的 `statusLine` 部分照驗。外掛的 MCP 目前不支援（SA-384 進行中），不驗。
6. **bypassPermissions**：旗標、`--settings`、managed 指定時，送出請求前 exit 1，stderr 為 `Error: bypassPermissions not supported in restricted mode`。互動中不能切換，子代理定義指定時不採用。
7. **背景工作階段**：以環境變數啟用時，把 `--restricted` 寫進紀錄的 argv，`respawn`、`attach` 在別的 shell 仍受限。`Preview::new`（`config/src/settings_env.rs:147`）與 `project_allow::find` 另收**紀錄中**的受限旗標，不可只看目前行程的狀態。
8. **不可過濾**：清單中「不可過濾（保護用途）」與「保留」兩段，受限時照常生效。

不可沿用 `bare`：它漏掉多條路徑，又會擋掉 `--settings` 的 hooks。

## 清單 E 段的裁決（第 1、6 點 lead，第 2～5 點 pm，已寫入 REQ-050）

1. 啟動環境的 `OMMD_SETTINGS_FILE` 視同 `--settings`，照常讀取。
2. `--add-dir` 的 skills 不載入。指示檔與規則依 CC 2.1.358 實測：啟動環境、`--settings` 或 managed 設了 `CLAUDE_CODE_ADDITIONAL_DIRECTORIES_CLAUDE_MD=1` 才載入，沒設就不載入（pm 已確認，寫入 REQ-050）。使用者、專案、local 設定的 `env` 設了不算。
3. 受限時暫停逐字稿清理，避免刪掉使用者設定要保留的資料。
4. 自動記憶不擷取、不寫入、不讀取。
5. `mcp list`、`mcp get`、`mcp login` 不啟動 `--mcp-config` 以外的伺服器，並印一行說明。`mcp`、`plugin` 中會改寫設定或登錄檔的子命令 exit 1，檔案不變。
6. git 狀態照常帶入，但 `restricted::active()` 為真時，`agent/src/repo_git.rs` 的 `command_at` 與 `restrict_tool_at` 一律走未受信任的分支，**不論資料夾是否已受信任**，避免專案的 git 設定（例如 `core.fsmonitor`）執行程式。專案慣例取樣屬自動探索，不帶入。

## 分三個 commit，各自停下等 lead 審查

- **Commit 1**：設計第 1、2、8 點，測試 AC-050-07。加上「使用者層 `env` 不生效」「受限時沙箱仍禁止寫設定檔」。
- **Commit 2**：設計第 3、6、7 點與裁決 3，測試 AC-050-09、受限會話以環境變數啟用後 `respawn` 仍受限、逾期的逐字稿仍在、改寫設定的 `mcp`／`plugin` 子命令 exit 1 且檔案不變。
- **Commit 3**：設計第 4、5 點與裁決 2、4、5、6，測試 AC-050-08、13、14，另加 `@檔案`、code review、`--resume` 的存檔代理、output style、壓縮後重讀、子代理、`--add-dir` 的指示檔（有、沒有該環境變數各一次）、`mcp list` 沒有伺服器啟動紀錄、不帶專案慣例取樣、已受信任資料夾的 `core.fsmonitor` 沒有執行。`cli/src/args.rs` 說明、`<wt>/docs/usage.md`（寫明檔案範圍尚未限制，標「v0.12.0 起，尚未出版」）、`<wt>/docs/notes/swe/SA-050.md`。

測試放 `<wt>/oh-my-moda/crates/oh-my-moda-cli/tests/it/`：沿用 `sa050_restricted.rs`，另開 `sa050_sources.rs`、`sa050_discovery.rs` 並在 `main.rs` 登記。以送往假端點的請求與檔案是否產生為準，**每個「沒有載入」都要有只差 `--restricted` 的對照**。啟動階層本來就不讀 `CLAUDE.md`，對照組要用 `AGENTS.md`。

## 每個 commit 的步驟

1. 動手前逐列核對清單的行號，已不同的以程式為準。改完把清單 A～D 每一列的處理結果寫進 Reply；沒有改的要寫理由。
2. 在 `<wt>/oh-my-moda` 執行 `bash /home/ubuntu/Workspace/oh-my-moda/scripts/cargo-limit.sh check -p oh-my-moda-config -p oh-my-moda-agent -p oh-my-moda-cli --tests` 與 `python3 -I /home/ubuntu/Workspace/oh-my-moda/scripts/py/module_lint.py`，都通過才 commit。只加明確檔案，訊息以 `SA-050:` 開頭。
3. 把 commit 與 check 輸出寫進 Reply，停下通知 lead。測試與開 PR 由 lead 的腳本執行。

## 限制

- 本機不跑 `cargo test`、`cargo build`；不執行 `task_pr.py`、不合併、不移除 worktree；不用 `git add -A`、`git stash`、`git reset --hard`。
- 測試一律隔離 HOME 與假金鑰。不放寬或刪除既有斷言。不加 `--restricted` 時，行為必須完全不變。

## Reply

### swe 回報：Commit 1 完成，待 lead 審查

Commit `f7e949cb9`（分支 `SA-050-swe-20262787`，12 檔，+177／−8）。

check（`cargo-limit.sh check -p oh-my-moda-config -p oh-my-moda-agent -p oh-my-moda-cli --tests`）與 lint：

```
exit=0
    Finished `dev` profile [unoptimized + debuginfo] target(s) in 4m 43s
MODULE-LINT OK 1648
```

新增測試**未執行**：`restricted/tests.rs`（旗標與環境變數）、`tests/it/sa050_sources.rs`（AC-050-07 含 `--setting-sources`、使用者 allow 規則、使用者 `env`、沙箱仍禁止寫設定檔；前三項各有不加 `--restricted` 的對照）。

#### 清單處理結果

- **啟動順序與狀態：** 新增 `config/src/restricted.rs`（`AtomicBool`）。在 `args/launch_paths.rs::apply` 開頭決定，早於 `settings_env::apply`；`setup.rs` 原本的判定與 `env_enables` 移除。`main.rs` 未改。沒有像 `safe_mode` 那樣寫回環境變數，避免被 `env` 覆寫；代價是旗標啟用時，外掛 hook 啟動的子 `ommd` 不繼承受限。
- **A（經 CP）：** `candidate_paths` 受限時只回 custom，整段涵蓋。`project_allow::find` 另 push 的也是 custom；`with_main_local` 在沒有 local 項目時不插入。`Preview::new` 目前沿用本行程狀態，紀錄中的旗標在 Commit 2 處理。
- **B `block.rs:39,98`：** `settings_layer_paths` 受限時只留 custom（managed 照舊另加）。沒有改由 CP 產生，原因是非受限時的順序與範圍（不受 `--setting-sources` 影響）與 CP 不同。
- **B `block.rs:144,172`、`fixed_dirs.rs`：** 來源同上，已涵蓋。
- **B `autocompact_window.rs:140`：** `settings_candidates` 受限時只留 custom；各使用端一併涵蓋。同樣沒有改由 CP 產生。
- **B `known_marketplace.rs:15`：** 受限時回 `false`。
- **B `auto_mode/reset.rs`：** 受限時 exit 1、不改檔。**沒有整合測試**，建議併入 Commit 2 的寫入端測試。
- **保護用途與保留：** `block.rs::settings_files`、`tool/sandbox*`、信任清單、憑證、`--config`、`--settings` 未改。
- **C：** 未改，屬 Commit 2（含 `autocompact_window.rs::default_write_path`）。
- **D：** 未改，屬 Commit 3。
- **行號：** 只核對了本次改到的位置；C、D 的行號在各自 commit 時核對。

#### 清單沒列到、後續要處理

- `cli/commands/mcp/reset_project_choices.rs`（`mcp/session_load/local_choices.rs`）會改寫 `.claude/settings.local.json`。依裁決 5，受限時應 exit 1，併入 Commit 2。

### Lead 審查 Commit 1 `f7e949cb9`（2026-12-31）：通過

清單 A、B 的處理都同意，包含 `block.rs` 與 `autocompact_window.rs` 不改用 CP 的理由。`mcp reset-project-choices` 併入 Commit 2，受限時 exit 1。

**Commit 2 追加兩點：**

1. 受限狀態不寫回環境變數可以接受，但要盤點 ommd **自己啟動另一個 ommd** 的位置（以 `rg 'current_exe'` 為起點：背景工作階段、背景審查、worktree、遠端控制等），逐一確認子行程帶有 `--restricted`，結果寫進 Reply。漏掉一處，限制就會在子行程消失。使用者的外掛 hook 自行啟動 `ommd` 不在此限。
2. `auto-mode reset` 在受限時 exit 1、檔案不變的測試，與其他寫入端測試放在一起。

請接著做 Commit 2，完成後停下通知 lead。

### swe 回報：Commit 2 完成，待 lead 審查

Commit `03873f47d`（28 檔，+309／−11）。

```
exit=0   （cargo-limit.sh check -p config -p agent -p cli --tests）
Finished `dev` profile
MODULE-LINT OK 1648
```

新增測試 `tests/it/sa050_writes.rs` **未執行**：AC-050-09 三種寫法、環境變數啟用後 `respawn` 仍受限、13 個改寫子命令（含 `auto-mode reset`）exit 1 且檔案不變、逾期逐字稿仍在。除 6 個不易造出對照的子命令（`mcp add-from-claude-desktop`／`remove`／`reset-project-choices`、`plugin install`／`update`、`import`）外，都有不加旗標的對照。

#### 自行啟動子 ommd 的位置（`rg 'current_exe|/proc/self/exe|ommd_self_command'`）

| 位置 | 是否啟動 ommd 會話 | 處理 |
|---|---|---|
| `background/daemon.rs` 監督行程 → worker | 是 | argv 加 `--restricted`，並寫進紀錄 |
| `background/respawn.rs` | 是 | 紀錄的 argv 已含；目前 shell 受限時也加 |
| `background/attach.rs` | 是（`--resume`） | 紀錄或目前行程受限時加 `--restricted` |
| `config/rm_guard.rs`、`sandbox/net/setup.rs` | 否（`rm` 攔截、沙箱啟動程式，不載入設定） | 不改 |
| `update.rs`、`doctor.rs`、`identity.rs`、`active_registry.rs` | 否（只取路徑） | 不改 |
| 背景審查、遠端控制、worktree | 同一行程內 | 讀同一個全域狀態 |

三個啟動點原本就經 `trust::link_child` → `restore_launch_env`，子行程不會繼承使用者設定的 `env`。

#### 清單 C 與設計 3、6、7、裁決 3

- **寫入端：** 在底層函式擋（`add_rule_to_file`、`remove_rule_from_file`、`write_status_line`、`remove_status_line`、`persist_window`、`session_recap::persist`、`local_rules::add_allows`、output style、`save_registry`），呼叫端一併涵蓋。清單外另有 `ommd autocompact <值>`，已處理。
- **一次性子命令 exit 1：** `statusline`、`autocompact <值>`、`import`（非 `--dry-run`）、`auto-mode reset`、`mcp add`／`add-json`／`add-from-claude-desktop`／`remove`／`reset-project-choices`、`plugin install`／`uninstall`／`enable`／`disable`／`update`。`mcp list`／`get`／`login` 屬 Commit 3。
- **bypass：** 旗標在 `apply_config` 擋（早於背景化）；`--settings`、managed 在載入設定後擋。`--dangerously-skip-permissions` 在 ommd 原本沒有作用，受限時同樣拒絕。
- **背景紀錄與 `Preview`／`project_allow::find`：** 已另收紀錄中的旗標。
- **暫停清理：** 逐字稿 sweep；`insights` 的舊報告清理同理由一併暫停。

#### 請 lead 確認

1. 一次性子命令一律拒絕，即使寫入目標是 `--settings` 指定的檔（寫法簡單且較嚴）。
2. 會話內只有 `/autocompact`、output style、「不再詢問」能做到「本次會話生效」。`/config sessionRecap`、`/statusline` 的效果只來自設定檔，受限時只回報未寫入；`/permissions add` 原本就是下次啟動生效。
3. `--bg` 加上 `--settings`／managed 指定 bypass 時，由 worker 端 exit 1，錯誤只出現在背景 log；旗標寫法則在啟動端直接擋下。
4. 子代理定義與會話內切換原本就不接受 bypassPermissions，未改。

未涵蓋：`attach` 沒有測試。

### Lead 審查 Commit 2 `03873f47d`（2026-12-31）：通過，Commit 3 待派

「請 lead 確認」的 1～4 點都同意。原分頁已由推進器關閉，Commit 3 由下一位有空的 swe 從這個 commit 接續（新編號、新分支）。Commit 3 開頭先補兩點：

1. `plugin/hook_notice.rs` 的 `mark_notified` 直接改寫外掛登錄檔，沒有經過 `save_registry`，受限時仍會寫入。請加上同樣的檢查；SA-384 的 `mcp_notified` 也用這個函式。
2. `commands/mcp/mod.rs` 的註解「`ommd mcp` 子命令群組的分發入口」落在 `exit_if_write_refused` 上，移回 `run`。

### Lead 派工：Commit 3（2026-12-31）

執行者：swe-20262775

- worktree 已建好：`/home/ubuntu/Workspace/oh-my-moda-wt/SA-050-swe-20262795`，分支 `SA-050-swe-20262795`，從 `03873f47d` 接續（`<wt>` 指這個路徑）。
- 內容依本單「分三個 commit」的 Commit 3，加上 Commit 2 審查節列的兩點補充。
- 先讀本單全文與前兩個 commit 的 diff。commit 後停下，把 commit 與實際輸出寫在本節之後（`###` 標題），通知 lead 審查。
- 不執行 `task_pr.py`；本機不跑 `cargo test`／`cargo build`。

### Lead 補充（2026-12-31）：usage.md 順帶更正一處

`<wt>/docs/usage.md` 的「--betas」一節仍寫 `/status` 尚未實作。`/status` 已實作，請在 Commit 3 改掉過時的敘述；先讀程式確認 `/status` 是否會顯示 beta 項目，照實際行為寫。

### swe-20262775：Commit 3（2026-12-31）

commit `19d7dd73e`（`SA-050: 受限模式不自動載入使用者與專案內容`），worktree `/home/ubuntu/Workspace/oh-my-moda-wt/SA-050-swe-20262795`。

實際輸出：

```
check -p oh-my-moda-config -p oh-my-moda-agent -p oh-my-moda-cli --tests → exit=0
warning: `oh-my-moda-cli` (test "it") generated 222 warnings …
Finished `dev` profile [unoptimized + debuginfo] target(s) in 2m 28s
MODULE-LINT OK 1651
```

第一次 check exit=101，錯誤內容被我的輸出過濾截掉，原因未確認；程式未改、重跑 exit=0。測試全部**未執行**。

清單逐列結果（清單 A～C 屬 Commit 1、2；本 commit 為 D 段與兩點補充）：

| D 列 | 結果 |
|---|---|
| 1 `load_scoped`（含壓縮後重讀） | 只載 managed（`claude_md::load_restricted`）；`load_injection` 同 |
| 2 `--add-dir` 指示檔與規則 | 依裁決 2：啟動環境／`--settings`／managed 開啟才載入 |
| 3 `@檔案` 子目錄指示檔 | 回空 |
| 4 code review、ultrareview | 只帶 managed；不讀 `REVIEW.md`、repo `AGENTS.md` |
| 5 自動記憶 | `auto_memory::enabled()` 回 false，記憶工具停用 |
| 6 skills、commands | 只留外掛與**絕對路徑**的 `skills.paths` |
| 7 代理檔 | `roots()` 不含專案與使用者；`doctor` 走同一函式 |
| 8 紀錄內的代理 prompt | 找不到定義時不套用 prompt、模型、provider |
| 9 output styles | 只留內建、managed、`--plugin-dir` |
| 10 MCP 設定 | 比照 `strict_mcp_config` 整段跳過 |
| 11 `mcp list/get/login` | 印一行說明後結束 |
| 12 已安裝外掛 | `load_registry` 受限時回空清單（單一擋點，`session_plugins.rs` 未改） |
| 13 registry 寫回與列出 | 同上；`hooks.rs` 未改 |
| 14 `accepted-programs.json` | 不放行；保留「受理後已變更」的拒絕 |

- 裁決 6：`repo_git.rs` 的 `command_at`、`restrict_tool_at` 受限時走未受信任分支；專案慣例取樣不帶入。
- 補充兩點：`mark_notified` 加 `check_write()`；`mcp/mod.rs` 註解移回 `run`。
- `--betas` 節：改為「互動模式的 `/status` 不顯示 beta 清單」。
- 測試：新增 `tests/it/sa050_discovery.rs`（11 項）。`sa347_autocompact.rs` 只把輔助項目改 `pub(crate)`，斷言未動。
- 未涵蓋的測試：自動記憶「不寫入」（沒有可穩定觸發擷取的腳本）、`doctor`、ultrareview、`accepted-programs`。

### Lead 審查 Commit 3 `19d7dd73e`（2026-12-31）：通過，補一個測試後放行

D 列 14 項與裁決都有處理，對照完整。「受理程式清單」是權限行為，不能沒有測試，請先補：

1. 在 `<wt>/oh-my-moda/crates/oh-my-moda-cli/tests/it/sa050_discovery.rs` 加兩個情境：
   - 使用者受理過某個程式後，`-p` 呼叫它：不加旗標時會執行（標記檔存在），加 `--restricted --tools default` 時不執行。
   - 受理後改過內容的程式：加了旗標仍被拒絕。
2. check、module_lint 通過後 commit，訊息以 `SA-050:` 開頭。
3. 併入 main：`git merge --no-edit main`。`tests/it/main.rs` 會有衝突，兩邊的 `mod` 行都保留並依字母序排列；其他檔有衝突就停下回報。
4. 以 Bash（run_in_background: true）執行 `bash /tmp/lead-fix2/gh-ready.sh bash /tmp/lead-pr3/sa0502/run.sh > /tmp/lead-fix2/0502.out 2>&1`，會自動測試並開 PR。執行期間不要改這個 worktree，有 FAIL 才回報。

自動記憶「不寫入」、`doctor`、ultrareview 沒有測試，可以接受，列入驗收時實測。

### Lead（2027-01-01）：與 main 的使用說明有一處衝突

main 的 8318c2f96 改了 `docs/usage.md` 的 beta 清單那一行。放行腳本跑完並開好 PR 之後，再併入 main：該行採用 main 的版本，其餘保留本分支的內容；然後以 `python3 -I /home/ubuntu/Workspace/oh-my-moda/scripts/py/task_pr.py open SA-050` 更新 PR，不必重跑整份腳本，由 CI 驗證。腳本執行期間不要動這個 worktree。

### Lead（2027-01-01）：`sa050_` 有三項失敗

log：`/tmp/lead-pr3/sa0502/test-oh-my-moda-cli_sa050_.log`，27 項通過，3 項失敗：

- `sa050_changed_accepted_program_is_still_denied_in_restricted_mode`：`--restricted --tools default` 時 `bash` 不可用。條文要求 `--tools default` 恢復哪些工具？依條文判斷是產品錯誤，還是測試要改成 `--tools bash`。注意相鄰的測試也用 `--tools default` 並斷言沒有執行；若 `bash` 本來就不可用，那個測試沒有鑑別力，要一起修。
- `sa050_code_review_reads_no_repo_rules`、`sa050_restricted_sandbox_still_protects_settings_files`：對照組不成立，請看完整訊息查原因。可能與併入 main 的改動有關。

條文與產品不同就改產品；測試寫錯才改測試，並寫明依據。不可放寬「受限時不執行」的斷言。改好後與使用說明的衝突一起處理，再重跑放行腳本。

### Lead 審查 `bd3481ecd`（2027-01-01）：通過

FR-050-04、AC-050-02 規定 `--tools default` 不恢復 `bash`，改用 `--tools bash` 有依據，斷言沒有放寬，相鄰測試也因此有了鑑別力。另兩項失敗等重跑後的單行輸出再判斷。

### Lead（2027-01-01）：放行腳本停在合併衝突

只有 `docs/usage.md` 一處衝突。在 worktree 執行 `git merge main`，衝突處以 main 的內容為準，再把本單新增的說明加回去；完成後以 `git diff main -- docs/usage.md` 確認只剩本單的內容，commit 合併，再重跑原本的放行腳本。

### Lead 裁決（2027-01-01）：重跑後剩兩項失敗，只改測試

**執行者：swe-20262775**。放行腳本其餘項目目前都通過；它跑完也不會開 PR，不必等，先停掉自己啟動的 0502 腳本再改。

1. `sa050_code_review_reads_no_repo_rules`：對照組沒有送出任何請求。repo 只有 `main`、改動未提交。推測 `/code-review` 沒有可比較的分支差異，所以沒有內容可審。改用 `d242_key_endpoint/request_paths.rs` 的 `git_repo` 寫法：`main` 提交一版，再開 `review` 分支提交改動。`AGENTS.md`、`REVIEW.md` 在 `main` 就要提交。另外讓對照組失敗時印出 stdout 與 stderr，之後不必再猜。
2. `sa050_restricted_sandbox_still_protects_settings_files`：命令直接寫 `.claude/settings.json`，被權限層的受保護路徑判斷先擋下，沒有執行，所以驗不到沙箱。改為先由測試寫好 `w.sh`（內容是原本兩個寫入），命令改成 `bash w.sh`。斷言不變：`ok.txt` 存在，設定檔仍是 `{}`。

兩項斷言都不可放寬。改完 check 與 module_lint 通過後 commit，先只跑 `quick_test.py test oh-my-moda-cli sa050_`，全部通過再以 Bash 背景重跑：

`bash /tmp/lead-fix2/gh-ready.sh bash /tmp/lead-pr3/sa0502/run.sh > /tmp/lead-fix2/0502.out 2>&1`

第 1 項若改用分支後仍沒有請求，停下回報 stdout 與 stderr，不要改產品。

### Lead 審查 `447b51d80`（2027-01-01）：通過

斷言沒有放寬。`sa050_` 全部通過後重跑 0502 放行腳本。

### Lead（2027-01-01）：放行測試 1 項失敗，改測試（交 swe-20262788，worktree `/home/ubuntu/Workspace/oh-my-moda-wt/SA-050-swe-20262795`）

`sa050_discovery::sa050_code_review_reads_no_repo_rules`（run 53019759581；其他 29 項通過）：模型替身回的是一般文字，`/code-review` 找不到 JSON findings 而以 1 結束，`Env::command` 卻要求結束碼 0。這項測試只檢查送出的請求內容。

- 改用 `d182_support/mod.rs` 既有的、會回傳結束碼而不檢查成功的函式；兩個方向的內容斷言不變。
- 補一個斷言：不論有沒有旗標，請求內都要有差異內容（`two`），避免「根本沒有送出審查請求」也算通過。
- check 通過後 commit（`SA-050:`，只加該檔），以 Bash 背景執行 `bash /tmp/lead-pr3/restart.sh sa0502`。不必再審。

### swe-20262788：`c1fbe466a` 已提交，放行腳本啟動（2027-01-01）

- 只改 `sa050_discovery.rs`：改用 `command_status`；每次執行都斷言請求含 `+two`（比 `two` 嚴，避免命中系統提示中的字樣）。check（cli --tests）與 MODULE-LINT OK 1669。

### lead 稽核（2027-01-01）

**Done：** 放行腳本完成，PR #1184 已開（OPEN、MERGEABLE、檢查無失敗），後續由 PR 審查與合併追蹤。
