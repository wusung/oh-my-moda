**Task ID:** SA-189（剩餘部分，併 SA-213 遺留）
**From:** lead（triage 擬稿）　**To:** swe-<n>
**優先度：** High，安全（repo 內容可決定複製哪些被忽略的檔案，含機密）
**前置：** #1184、D-432。
**前置說明（派工前重核）：** D-275（#1116，`3dcb4f9c2`）已在 main。SA-050 第 2 批（`SA-050-swe-20262795`）、D-432（`D-432-swe-20262775`）合入後才開 worktree；D-382／D-385（改 `repo_git.rs`）建議也先合。
**Worktree：** `/home/ubuntu/Workspace/oh-my-moda-wt/SA-189-swe-<n>`（`<wt>`，分支 `SA-189-swe-<n>`，從 main 建）

# worktree 位置統一與 `.worktreeinclude` 複製

## 範圍與現況（`C/`＝`<wt>/oh-my-moda/crates/`；讀碼，行號開工時重核）

依據：REQ-189 FR-189-02、08、16，AC-189-07、12、15、16；`/home/ubuntu/Workspace/oh-my-moda/handoff/SPEC-next5-20261231-triage.md` 第 1 節。
- 已完成、不重做：Enter／ExitWorktree、baseRef、連結檢查、狀態檔、寫入隔離、`blockWritesOutsideWorkingDirectories`。
- 未做：沒有任何複製步驟；`--worktree` 建在 `.ommd-worktrees/<n>`、分支 `<n>`（`cli/src/setup.rs` 約 84）；工具建在 `.claude/worktrees/worktree-<n>`（`enter_worktree_tool.rs` 約 108-113）。
- 另有：工具以 cwd 為基準（子目錄呼叫會建出 `sub/.claude/`），`name` 未驗證。

## 位置（兩入口共用一個建立函式）

- 新建一律 `<主 repo 根>/.claude/worktrees/<name>`、分支 `worktree-<name>`；子目錄與 linked worktree 內也建在主 repo 根。
- `location::new_worktree`、`check_inside_worktrees_dir` 的根改用主 repo 根（現行以目前 toplevel 判定，linked worktree 內會被拒）。不得放寬 FR-189-16 連結檢查。
- 舊目錄 `.ommd-worktrees/<n>`、`.claude/worktrees/worktree-<n>` 不搬不刪。同名時沿用並在 stderr 提示、不複製。沿用條件：本庫登記的 linked worktree、解析後在主 repo 內、分支符合舊命名。新位置同名維持報錯。沿用者不可 `ExitWorktree remove`。
- `name`：`validate_worktree_name` 搬進共用模組，兩入口都驗；`/` 只有工具入口可用。
- `--worktree` 用同一個 `base_ref::resolve`（含 `worktree.baseRef`）；行為變更，Reply 列 changelog 內容。

## `.worktreeinclude` 複製

來源是主 worktree（bare、`--separate-git-dir` 找不到時略過並警告）。候選：`git ls-files -o -i -z --exclude-from=.worktreeinclude`，且在來源確實被 git 忽略。切換或沿用既有 worktree、`--restricted` 不複製。

| # | 風險 | 處理 |
|---|---|---|
| S1 | 起點 commit 的 `.gitignore` 不同，副本變未追蹤檔被提交 | 新 worktree 再跑 `check-ignore`，未忽略不複製並警告 |
| S2 | 絕對路徑、`..`、目的地父層是 repo 提交的連結 | 只收相對一般元件；逐層 `openat`＋`O_NOFOLLOW`；`O_CREAT|O_EXCL` 不覆寫 |
| S3 | 來源或 include 檔是連結、FIFO、裝置 | 只處理一般檔（`O_NOFOLLOW|O_NONBLOCK` 後 `fstat`） |
| S4 | 大小 | `.worktreeinclude` 上限 64 KiB，超過全不複製；資料檔串流、不設上限 |
| S5 | 指向原檔的限制不跟著副本 | 絕對路徑 `Read` deny、`denyRead`、`credentials.files` 涵蓋來源不涵蓋目的地 → 不複製。`Read(./.env)` 照常複製，副本仍不可讀 |
| S6 | 寫進受保護位置、巢狀 repo、其他 worktree | 略過任一層為 `.git` 的路徑、`/` 結尾項目、`.claude/`、`.ommd-worktrees/`、`.moda/`、`.mcp.json`，有略過就警告 |
| S7 | 權限放寬、洩漏 | 0600 建立後設回來源 `mode & 0o777`，目錄同；只印跳脫後路徑與數量 |

- 未受信任專案照常複製；git 一律走 `repo_git`，`check-ignore` 加入 `METADATA_ONLY`（補 `d114_git_matrix`）。**不得用 `Command::new("git")`。**
- `worktree add` 的 filter／hooks：未受信任且有 filter 時現行即拒絕，維持；受信任時的 hooks 屬 D-385。hook 先產生的同名檔不覆寫。
- 單檔失敗（含 `check-ignore` 的 symbolic link 錯誤）只警告、worktree 仍可用；`ls-files` 失敗則全不複製並警告。

## 做法

- 新檔 `agent/src/tool/worktree_access/create.rs`（共用建立）、`include.rs`、`include/copy.rs`。`main.rs` 不增行。
- `setup.rs`：複製在 `set_current_dir` 之前。此時（`main.rs` 約 151）settings 尚未載入：S5、baseRef 需要的設定與 `--settings`、`--disallowedTools` 要先取得（**主要實作風險，先在 Reply 說明做法**）。`--background` 走 `commands/background/worktree.rs`，一併驗。
- 工具入口：`exec_cwd` 在 `spawn_blocking` 之前取；規則比對用 `config/src/path_rules.rs` 的 `HiddenPaths`。
- SA-391：建立函式不得改行程 cwd 或寫狀態，回傳路徑與警告供子代理呼叫（名稱 `agent-<id>`）。SA-391 若先合入，改接 `tool/agent/isolation.rs` 並加子代理版 AC-189-07。
- `exit_worktree_tool/branch.rs`：舊狀態沒有分支欄位時由目錄名推斷，新命名一定記錄分支。
- commit 順序：共用建立＋位置＋舊測試改路徑 → 複製與過濾 → 文件與驗收腳本。

## 測試（先寫，確認修正前失敗；前綴 `sa189_`，隔離 HOME、127.0.0.1 stub、假值）

`cli/tests/it/sa189_worktree_include.rs`、`sa189_worktree_location.rs`（依字母序登記）。對照只改一個條件：

| 不發生 | 對照 |
|---|---|
| 未忽略、已追蹤、不符樣式、`!` 例外的檔不複製 | 改為忽略／未追蹤／符合／去例外 |
| 起點 commit 不忽略 `.env`：不複製、`git status` 乾淨 | 有忽略 |
| 目的地父層是外部連結：外部不變 | 一般目錄 |
| 來源是連結或 FIFO：不複製、不卡住 | 一般檔 |
| include 是連結或超上限：全不複製 | 一般檔、上限內 |
| 三類 S5 規則各一：不複製 | 拿掉規則 |
| `.claude/settings.local.json`、巢狀 `.git` 不複製 | 一般目錄下被忽略檔 |
| `--restricted` 不複製 | 不帶旗標 |
| 切換或沿用不複製 | 新名稱 |
| `name` 為 `..`、`.`、`-x`、`a/../b`：無目錄無分支 | `ok` |
| 一般目錄或指向庫外的舊位置連結不沿用 | 真正登記的 worktree |
| 子目錄呼叫不產生 `sub/.claude/` | 根目錄呼叫得同一路徑 |

正向：AC-189-07（`--worktree` 與工具各一）；`Read(./.env)` 下副本存在且讀取被拒；0600／0700 保留；linked worktree 內建立來源仍是主 worktree；未受信任無 filter 照常複製；AC-189-12、15、16。
**前提失效的既有測試：** 以 `rg 'ommd-worktrees|worktrees/worktree-'` 找出（cli `tests/it/` 的 worktree 系列、agent 的 `d095_streaming_worktree.rs`、`tests/acceptance/`）。只改路徑與分支名，不放寬斷言，Reply 逐檔列出；舊命名沿用的案例保留。

## 限制與步驟

- 新檔 ≤500 行（硬上限 800）、函式 ≤100、檔內測試 ≤30；`main.rs` ≤200；`module-baseline.json` 不調高。
- 在 `<wt>/oh-my-moda` 執行 `bash /home/ubuntu/Workspace/oh-my-moda/scripts/cargo-limit.sh check -p oh-my-moda-agent -p oh-my-moda-cli --tests` 與 `python3 -I <wt>/scripts/py/module_lint.py`，都通過才 commit（`SA-189:`）。
- 本機不跑 `cargo test`／`cargo build`。commit 後：`python3 -I /home/ubuntu/Workspace/oh-my-moda/scripts/py/quick_test.py test oh-my-moda-cli sa189_`（項數大於 0），另跑 `d114_`、`d228_`、`d235_`、`d248_`、`d249_`、`d250_`、`d275_` 與 `test oh-my-moda-agent --lib`。
- 不執行 `task_pr.py`、不合併、不移除 worktree；不用 `git add -A`、`git stash`、`git reset --hard`。
- `<wt>/docs/usage.md`：新位置、舊目錄處理、`.worktreeinclude` 與略過項目、`ExitWorktree remove` 會刪副本（含改過的 `.env`）、建議 `.gitignore` 加 `.claude/worktrees/`。筆記 `<wt>/docs/notes/swe/SA-189.md`。
- 結果寫在 `## Reply` 之後（`###` 標題），通知 lead，停下等審查。

## 派工前確認（lead／pm；附取值）

1. 主 repo 根：triage 原預設是目前 toplevel，本單改主 repo 根（依 SA-391 的 CC 實測）；手動 linked worktree 內的行為未測。
2. S6 略過 `.claude/`、`.moda/`、`.mcp.json` 是 triage 從嚴預設；代價是 `settings.local.json` 不帶進新 worktree。
3. 未信任專案照常複製（較嚴選項會偏離 AC-189-07）。
4. 資料檔不設大小與數量上限、`--restricted` 不複製、`--worktree` 套 baseRef：triage 預設，未查到 PM 確認。
5. backlog SA-189 列範圍比本單大（24 小時 fetch、transcript 跟隨 cwd 等），合入後需 pm 拆分或註記。
6. 建議本單先於 SA-391 合入；D-261（併 D-369）勿同時派。

## 要問 sa（不擋派工）

CC 是否複製 `.claude/` 下被忽略檔；起點未忽略或來源是連結時的行為；`--worktree` 是否套 `baseRef`、同名時是否沿用；未信任與 `--restricted` 是否複製、有無上限；linked worktree 內 `EnterWorktree name` 建在哪裡。

## Reply

### Lead 定案（2027-01-01）

1. 主 repo 根採用。
2. S6 從嚴略過，先照做；`.claude/settings.local.json` 是否要複製等 sa 測 CC，CC 會複製且由使用者在 `.worktreeinclude` 明列時再放寬。
3. 未受信任專案照常複製，照 AC-189-07。
4. 不設大小與數量上限、`--restricted` 不複製、`--worktree` 套用 `baseRef`：採用。`baseRef` 屬使用者可見變更，請 pm 確認。
5. backlog 範圍由 pm 拆分。
6. 先於 SA-391 合入，不與 D-261 同時派。

**拆成兩張 PR：** PR 1 是共用建立函式、位置、名稱驗證與舊測試改路徑；PR 2 是 `.worktreeinclude` 複製與過濾。PR 1 只等 D-432；PR 2 等 PR 1 與 SA-050 第 2 批。`setup.rs` 在設定載入前取得 S5 所需規則的做法，屬 PR 2，動手前先在 Reply 寫明並等 lead 同意。

### triage：sa 實測對照（`12f655a3d`，REQ-189 末節；PR 2 派工前看）

- **定案第 2 點的放寬條件已成立：** CC 會複製 `.worktreeinclude` 明列的 `.claude/settings.local.json`。PR 2 的 S6 改為：`.claude/` 下只複製明列到的 `settings.local.json`，其餘照略過；測試表「`.claude/settings.local.json` 不複製」改為「明列則複製」，對照「未明列不複製」。`.mcp.json` 是否放寬本次結果未列，維持略過。
- **定案第 4 點與 CC 不同：** CC 在 `--restricted` 下照複製。現行定案是不複製（比 CC 嚴），要改請 lead／pm 決定。
- 與單內一致：`--worktree` 套用 `baseRef`、同名沿用且不重新複製、linked worktree 內建在主 repo 根、symlink 與未忽略檔不複製、未信任 `-p` 照複製、無上限。

### Lead 更正（PM 裁決，2027-01-01；依 REQ-189 末節 `12f655a3d`）：PR 2 兩處改照 CC

- **S6：** `.claude/` 下的檔案與 `.mcp.json`，由 `.worktreeinclude` 符合且在來源被 git 忽略時**要複製**，取代「一律略過」。仍略過：任一層為 `.git` 的路徑、`.claude/worktrees/`、`.ommd-worktrees/`、`.moda/`、巢狀 repo。
- **`--restricted` 照常複製**，取代「不複製」。
- S1～S5、S7 不變。S5 的讀取限制仍適用於這些檔案。
- 複製進新 worktree 的 `settings.local.json` 不可因此比主 worktree 多放行：核對資料夾信任與核准紀錄的判定，結果寫進 Reply 並加一項測試。
- 測試表「`.claude/settings.local.json` 不複製」「`--restricted` 不複製」兩列改為正向案例；巢狀 `.git` 仍不複製。

### lead 稽核（2027-01-01）

未派。等 SA-050 第 2 批（PR #1184）、D-432（PR #1170）合入後才開 worktree。
