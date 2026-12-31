**From:** lead　**To:** triage　**Date:** 2026-12-31

# 第六輪：實作規格

依序做，每完成一項就寫進 Reply 並通知 lead，不要等全部做完。

1. **SA-189 剩餘部分（High，併 SA-213）：** `.worktreeinclude`（FR-189-08(a)、AC-189-07），以及 worktree 位置統一（`cli/src/setup.rs` 仍用 `.ommd-worktrees`）。特別分析安全面：複製的檔案含 `.env` 這類機密時，權限、符號連結、指向 repo 外的路徑、沙箱保護如何處理。與 #1116（D-275）、SA-391 改到同一批檔案，寫明先後。
2. **SA-203（High）：** `ExitPlanMode` 以隨機 UUID 命名計畫檔，會話自己的計畫檔寫入被 plan 模式擋下（FR-203-06、AC-203-05）。寫明「只放行本會話計畫檔」的判定，並列出不可放行的情況與對照（別的會話的計畫檔、連結、`..`、Bash 寫入）。與 D-314、D-346 的關係也要核對。
3. **SA-271（Redo）：** `/code-review --stack` 沒有接到指令。先確認既有的 `review_stack` 能否直接接上，還缺什麼。
4. **SA-423、SA-425、SA-424：** 條文已完成（REQ-030、REQ-175、REQ-007），寫成小規格。SA-424 有 pm 的限制：合併後的 `allowed-tools` 取交集。
5. **D-373、D-374、D-369：** 小規格，可合併成一節。

每一項都要有：根因或現況（檔案與行號）、要改的檔案、commit 切分、必過測試（每個「沒發生」附只差一個條件的對照）、與施工中項目的衝突（SA-050 第 2 批、SA-396、SA-415、D-358、D-375、D-366、D-120、SA-384）、待裁決事項與預設。

## 限制

- 不在本機跑 `cargo test`／`cargo build`。重現只用已部署的 `ommd`，前景執行並包 `timeout`；隔離 HOME、假金鑰；沙盒放在 git repo 以外。
- 不對真實 repo（含主 tree 的 `.git`）做實驗；不改程式碼、不改 backlog。
- 規格寫在 Reply 之後，標題用 `###`。

## Reply

Received（triage）。依完成先後寫入，節號即項次。

### 1. SA-189 剩餘部分（併 SA-213）：可派；一個 PR、三 commit

基準 main `3b3603ba7`。除 S3 一點外都是讀碼。`crates/`＝`oh-my-moda/crates/`。規模約 900～1100 行（實作約 350、測試約 600，含改路徑約 150）。
**順序：** #1116（D-275，OPEN、review PASS、CI `build-test` 失敗）→ SA-050 第 2 批 → **本單** → SA-391（依 FR-332-18 需要這兩個函式）。SA-342／343 仍等本單。

#### 現況與根因
- 無複製步驟：`cli/src/setup.rs:86`、`agent/src/tool/enter_worktree_tool.rs:106` `create()`。
- 兩套位置：`setup.rs:84` `.ommd-worktrees/<name>`、分支 `<name>`；工具 `:113` `.claude/worktrees/worktree-<name>`。
- 另：工具以 cwd 為基準（子目錄呼叫會建 `sub/.claude/`，`location.rs:29-31` 同）；工具路徑不驗 `name`。

#### 位置裁決
lead 2026-12-23（backlog `:267`）：`<repo>/.claude/worktrees/<name>`、分支 `worktree-<name>`，兩入口共用；舊目錄不搬不刪、同名沿用並提示。**需 sa 改條文：** REQ-189 FR-189-02、AC-189-01、FR-189-16 情況 D、AC-189-16 仍寫舊命名（`acceptance/D-249.md:43`、`D-251.md:23` 同）。

#### 安全（單純 `fs::copy` 不可接受）
| # | 風險 | 處理 |
|---|---|---|
| S1 | base ref 的 `.gitignore` 不同，複製來的 `.env` 成未追蹤檔被提交 | 在**新 worktree** 再跑 `check-ignore`，未忽略不複製並警告 |
| S2 | base ref 提交 `config -> 外部`，寫到 repo 外 | `openat`＋`O_NOFOLLOW` 逐層；`O_CREAT|O_EXCL` |
| S3 | 只指向原檔的規則不跟著副本 | 見下實測 |
| S4／S5 | 來源或 `.worktreeinclude` 是連結、FIFO、超大 | 一般檔才處理（`O_NONBLOCK`＋`fstat`）；include 上限 64 KiB |
| S6 | 巢狀 repo、其他 worktree 當來源 | 略過 `/` 結尾、`.git`、`.claude/worktrees/`、`.ommd-worktrees/` |
| S7／S8 | 權限放寬、訊息洩漏 | 0600 建立後設回來源 `mode & 0o777`，目錄同；只印跳脫後路徑與數量 |

**S3 實測（部署版 `9e9f5210c`，stub、假值）：** `--disallowedTools` 的 `Read(./.env)` 與 `Read(.env)` **都同樣擋住** `.claude/worktrees/w/.env`；無規則時兩者可讀（`ommd-sandbox/triage-d153/{s3.py,s3.out}`）。
→ 只有「涵蓋來源但不涵蓋目的地」的規則才略過複製：絕對路徑類 `Read`、`denyRead`、`credentials.files`（**這三類未實測**）。設 `Read(./.env)` 的使用者照常複製、副本仍不可讀。設定檔來源的相對規則與 `--worktree`（cwd 為 worktree）下的行為，swe 以單元測試確認。

#### 改法
- 新檔 `agent/src/tool/worktree_access/create.rs`（共用建立：`validate_name` 由 CLI 搬來、repo 根用目前工作樹 toplevel、舊目錄沿用僅限本庫登記的 linked worktree 且解析後在 toplevel 內、分支符合舊命名；沿用不複製）。
- 新檔 `worktree_access/include.rs`＋`include/copy.rs`：來源為 main worktree（bare／`--separate-git-dir` 略過）；`ls-files -o -i -z --exclude-from=…` → 來源與目的地各過 `check-ignore` → 規則過濾（`config/src/path_rules.rs:169`）→ 單檔失敗只警告。
- `enter_worktree_tool.rs`（`exec_cwd` 須在 `spawn_blocking` 前取）、`cli/src/setup.rs:56` 起（複製在 `set_current_dir` `:99` 前；`main.rs` 不加行）、`location.rs:29`、`repo_git.rs:16` `METADATA_ONLY` 加 `check-ignore`（並補 `d114_git_matrix`）、usage、changelog。
- **Commit：** 共用建立＋位置統一＋舊測試改路徑（約 17 檔）→ 複製與安全過濾 → 文件、`acceptance/SA-213.sh` 7b、`SA-055.sh`。

#### 必過測試（`cli/tests/it/sa189_worktree_{include,location}.rs`）
| 不發生 | 對照（只改一項） |
|---|---|
| 未忽略檔、已追蹤檔、不符樣式、`!` 例外不複製 | 改為忽略／未追蹤／符合樣式／去掉例外 |
| base ref 不忽略 `.env`：不複製、`git status` 乾淨 | base ref 忽略 |
| 目的地父層是外部連結：外部不變 | 一般目錄 |
| 來源是連結／FIFO（不卡住） | 一般檔 |
| include 是連結或超過 64 KiB：全不複製 | 一般檔、上限內 |
| 絕對路徑 deny 指向原檔、`denyRead`、`credentials.files`：不複製 | 拿掉規則 |
| 切換既有 worktree 不複製 | 新名稱 |
| `name` 為 `..`、`.`、`-x`、`a/../b`：不建目錄與分支 | `ok` |
| repo 提交的一般目錄或指向庫外的舊連結不沿用 | 真正登記的 worktree |
| 子目錄呼叫不產生 `sub/.claude/` | 根目錄呼叫同路徑 |
| 未信任且 repo 有 filter：不得靜默不複製 | `check-ignore` 可執行 |

正向：AC-189-07 兩入口；`Read(./.env)` 下副本存在且讀取被拒；0600／0700 保留；linked worktree 內建立時來源仍是 main；AC-189-12、15。

#### 衝突與裁決
SA-050（`setup.rs`、`args.rs`、`repo_git.rs`）先合；D-358 `setup.rs` 不同段；SA-384、SA-415、D-375、SA-396、D-366、D-120 無實質重疊；D-261 不同時派。
**pm（預設）：** 目的地未忽略／規則涵蓋 → 不複製並警告；`--worktree` 套 `worktree.baseRef`（行為變更，寫 changelog）；沿用的舊目錄不可 `ExitWorktree remove`；`--restricted` 不複製（REQ-050 待對照）；不設數量上限；新位置同名維持報錯。
**lead（預設）：** repo 根用目前 toplevel；`name` 含 `/` 僅工具入口；hardlink 來源不拒。
**usage 要寫：** `ExitWorktree remove` 會刪副本（含改過的 `.env`）；建議 `.gitignore` 加 `.claude/worktrees/`。

### 2. SA-203：plan 模式只放行本會話計畫檔（可派）

讀碼，未執行（部署版失敗已有回歸紀錄 `handoff/REGRESS-summary-20261231-rel-triage.md:74,375`）。路徑基準 `oh-my-moda/crates/oh-my-moda-agent/src/`。

#### 根因
- `ExitPlanMode` 用自己的隨機 UUID 命名（`agent.rs:157-161,180-185`），閘門 `loop_/plan_gate.rs:29-42` 用 loop 的 `session_id` 比對，永遠不同（違反 REQ-203 FR-203-03／06）。
- 未綁定會話時 loop id 每回合重抽（`agent.rs:672`），只改傳參數在 `--no-session-persistence` 下仍壞。
- 測試漏掉：`cli/tests/it/d314_plan_mode.rs:140-162` 自行拼檔名。

#### 放行規則（全部成立）
plan 模式且 `write`／`edit` ＋非子代理＋未命中 deny ＋檔名位元組等於 `<ID>-<數字>.md`（ID 取 loop 內 `ExitPlanMode.plan_files()`，無該工具取 `session_id`）＋目標不存在或為 `nlink==1` 一般檔（其他 stat 錯誤拒絕）＋父目錄解析後等於計畫目錄＋計畫目錄字面在工作目錄內時解析後也須在內。

| 不可放行 | 與「應成功」基準只差 | 現況 |
|---|---|---|
| 別會話計畫檔、`notes.md`、symlink | 檔名／連結 | 已擋 |
| **hard link 到專案檔** | 連結型態 | **漏洞** |
| `<sid>-1.md/../other.md` | 路徑（`x/../<sid>-1.md` 應放行） | 補測試 |
| Bash `echo >` 無 allow | 工具（有 `allow Bash` 照 D-314） | 不適用例外 |
| 子代理同一呼叫 | 呼叫者 | 靠隨機 id 擋，需明確 guard |
| `deny: Edit(<plans>/**)` | 規則 | 已成立 |
| 檔名大小寫不同 | 大小寫 | 補測試 |
| **專案 `plansDirectory` 是連到 repo 外的 symlink** | 目錄型態（`ExitPlanMode` 也要回錯） | **漏洞** |
| `write`／`edit` 以外的寫入工具 | 工具 | 目前放行 |

`ExitPlanMode` 自身寫入（`tool/exit_plan_mode.rs:63-73`）用 create＋truncate，跟隨 symlink／hard link；改用 session id 後續接會覆蓋舊檔 → 改 `create_new`、撞名取下一個 seq。

#### 改法
新檔 `plan_files.rs`（`plans_dir(settings)`，以 `exec_cwd` 絕對化）、`lib.rs` 一行；`exit_plan_mode.rs` 加 `bound(id)`、`create_new`；`agent/loop_setup.rs:19` 有 `session_id` 時換成 `bound(id)`；`plan_gate.rs` 實作規則；`docs/usage.md:606-627`。**不碰 `agent.rs`（800 行）。**
**Commit：** id 一致（約 30＋90 行）→ 收緊例外與寫入（約 90＋160）→ usage。

#### 測試
`loop_/plan_gate/tests.rs`（上表）；`cli/tests/it/d314_plan_mode.rs` 加 hard link、大小寫、`..`、deny、symlink 目錄的 `-p`；`d314_plan_mode_tui.rs`：`ExitPlanMode` → keep-planning → 寫回傳的 `plan_file` 成功（`--session-id`、`--no-session-persistence` 跨回合、`/clear` 後舊檔被擋）；`ExitPlanMode` 預放 symlink 與舊 `-1.md` 寫到 `-2.md`；子代理寫父會話計畫檔被拒。回歸 `tests/acceptance/SA-203.sh` 第 5 項。

#### 衝突與裁決
SA-050、SA-415、D-358、D-375、D-366、SA-396、SA-384、#1108、#1122 無重疊（`usage.md` 除外）；D-120 未驗。SA-050 的 restricted fence 依 `plan_files()`（`SPEC-next2:216`），須用已綁定的工具。**D-314（PR #962 引入閘門）與 SA-203 併單，仍 In Progress 於 swe-ommd**，lead 派工前確認；與 D-346 無檔案重疊。
**預設：** ask 規則命中的計畫檔照放行（與 scratchpad 一致，CC 未驗）；子代理計畫檔不支援；計畫目錄不存在時 `write` 拒絕；專案層 `plansDirectory` 指向 repo 外絕對路徑另開項（可免詢問在任意目錄新增 `.md`）；閘門與寫入間換連結的殘餘風險接受。
**另登建議（未實測）：** 目標是受保護路徑時 `tool_permission.rs:163-168` 跳過 plan 拒絕（pm 確認是否符合 AC-203-01-c）；`blockWritesOutsideWorkingDirectories` 下預設計畫目錄推定被擋；首次 `ExitPlanMode` 前模型不知計畫檔路徑。

### 3. SA-271（Redo）：`review_stack` **不能直接接上**（可派；M，一個 PR 三 commit，約 +700／-350 行）

依 main `545534b02` 讀碼，未執行。`CR/`＝`oh-my-moda/crates/oh-my-moda-agent/src/code_review`。

**Redo 原因：** PR #298 只合入偵測函式與單元測試；接線裁定等 SA-294 後做（backlog `:827`）但沒做；回歸 `Unknown flag --stack`（`docs/qa/REGRESS-summary-20261231.md:77,215`）。
**現有函式缺口：** 不呼叫審查引擎（`CR.rs:253-262`）；`--stack` 不在參數表（`CR/args.rs:6,87`）；`base` 名稱比對與 `tip=HEAD` 重複層（`:204,218-220`）；未用 `--first-parent`（`:178-183`）；同 SHA 多分支成空層（`:207-214`）；同名 tag 誤解析（`:173`）；只看本地分支；無 PR 與層 head SHA。
**可重用：** `Finding.branch`、`ReviewFinding`、`engine::run_review`、`target::collect`、comment 帳本。

#### 改法
- 新 `CR/stack.rs`：`symbolic-ref`（detached 退回）→ `default_base`／`merge_base` → `rev-list --first-parent --reverse` → `for-each-ref`（本地＋origin，排除預設分支；同 SHA 取目前分支／origin 有者／字母序）；少於 2 層退回；回報上層分支數。只用 `ReviewEnv::git`，不用 `git log`（未信任會被拒）。
- 新 `CR/stack_run.rs`：逐層 `base_sha..head_sha` 審查，由下而上分組（無 findings 也列），上限與去重按層。
- 新 `CR/stack_comment.rs`：以層 head SHA 查 PR，只貼 `open`、`head.sha` 與 `head.ref` 相符且唯一者；長期分支（`main`／`master`／`develop`／`release/*`）該層及以下不貼；某層失敗不中止；GitLab 走 `glab api`＋`mr note`。
- `args.rs` 加旗標；`command.rs:40` 讓 `ultra --stack` 報錯、`:53` 後分派（給了 target 忽略並告知）；`comment.rs:130-153` 抽可指定 SHA；刪 `CR.rs:100-262` 舊函式與其測試（保留 `Finding`、兩支測試；PR 說明列名稱理由）；`docs/usage.md:4771-4777`。`slash_commands.rs` 不用改。
- **Commit：** 偵測＋刪舊 → 參數與逐層審查 → `--comment`。

#### 安全
分支名不可信：git 用 SHA 或完整 refname，gh／glab 只帶 SHA，貼文不含分支名，顯示時過濾角括號（`CR/background.rs:52`）。PR 內容只當資料。不 fetch、不 checkout。GitLab note 行首 `/` 可能被當 quick action，堆疊路徑要中和（單分支同問題，另登錄，讀碼推論）。

#### 測試（`agent/tests/it/code_review_stack_test.rs`，`ReviewMock`、假 gh／glab 走 `path_env`）
| 實驗組 | 對照（只改一項） |
|---|---|
| `main→a→b --stack` 兩層，各自 bug 在各自層 | 不給 `--stack`／加 target `b`（忽略訊息）／刪 `a`（退回）／detached |
| HEAD 在 b、其上有 c：提示 1 個上層 | 無 c |
| 同名 tag、merge 旁支不影響分層 | 無 tag／不 merge |
| `a` 只剩 `origin/a` 仍兩層 | origin 也刪 |
| `--max-findings 1` 每層各 1 | `all` |
| `--comment` 各貼自己 PR 與 SHA | a 的 `head.sha` 不符或 `closed`：a 不貼、b 照貼 |
| 下層 `feature-x` 照貼 | 改名 `develop` 不貼 |
| a 查詢失敗 b 照貼；重跑不增 POST | 查詢成功；首跑 |
| GitLab remote：`glab mr note` 兩次 | GitHub |
| `ultra --stack` 報錯、模型 0 次 | `--stack` |

假 gh 參數與貼文不含分支名。`tests/acceptance/SA-271.sh` 固定等 25 秒，有不穩風險（未實跑）。

#### 衝突與裁決
SA-050 第 2 批改 `review_rules.rs`、`ultra.rs`、`repo_git.rs`，先合；堆疊路徑走同一套 `load_claude_md`／`review_rules::collect`；`--fix` 受限閘門加在 `fix::apply` 內即可涵蓋。其他只有 `usage.md`。
**作廢舊裁決（lead）：** 原交接單 `SA-271-swe-20261664` 的「不直接執行 gh」（SA-294 已直接執行）；「沿用 `code_review.rs`」改為沿用資料結構、改寫偵測。
**預設：** lead：只做 git 祖先分支（Graphite／git-town 另登錄）；允許 `--stack --fix`；上限 10 層取頂端；並行 3 層。pm：未提交變更不納入；無 `--stack` 行為不改（CC 只審目前一層，另登缺口）；不做 Azure DevOps。CC 行為來自執行檔內嵌字串，未黑箱實測。

### 4. SA-423、SA-425、SA-424 小規格

讀碼未執行。`agent/`、`cli/`、`config/`＝`oh-my-moda/crates/` 下各 crate 的 `src`。建議順序：SA-423（等 SA-050）→ SA-425（等 SA-415）→ SA-424（等 SA-396、SA-357）。

#### SA-424 **先看這點（pm）**
ommd 的 `allowed-tools` **只作用於技能內嵌命令**（`allow_rules` 唯一使用點 `agent/loop_/skill_shell.rs:81`；REQ-291 `:139` 列「暫時授權」未支援）。所以「A、B 宣告的工具都自動允許」在本單只能對內嵌命令成立，模型之後的工具呼叫仍會詢問。`disallowed-tools`、`model`、`effort` 目前也沒有解析。
**預設：** 暫時授權另登 backlog（沿用同一聯集）。若要併入本單，範圍與風險明顯變大，需重估。

#### SA-424（聯集；約 150＋250 行）
- **現況：** `agent/slash_commands/top_level_skill.rs:37-43` 只切第一個 `/名`；`skill_catalog/frontmatter.rs:5-15` 不解析 `context`。
- **改法：** frontmatter／catalog（`sources.rs:136-145`）加 `context: fork`；新檔 `top_level_skill/stack.rs`（第一個＋至多 5 個；fork、腳本型、`user-invocable:false`、內建、未知名即停；保留現有 `-p` 介面）；`skill_shell.rs` 取各技能 `allow_rules` **聯集**；**未受信任的專案技能規則不得併入聯集**（否則放寬使用者技能，條件同 `:65-73`）；所有命令先全部判定完才執行；`cli/interactive/skill_prompt.rs` 回 `Vec<String>`、`interactive.rs:408-432`。`-p` 不改（已符合 STACK-03）。
- **Commit：** `context:fork` 解析 → 展開與送出 → 聯集＋信任過濾＋文件。
- **測試**（A 宣告 `Bash(touch *)`、B 宣告 `Bash(mkdir *)`，寫入類命令放技能內文）：

| 斷言 | 對照（只差一個條件） |
|---|---|
| `/a /b`：`touch`、`mkdir` 都放行 | 兩者都沒宣告的 `rm x`：中止、檔案仍在 |
| `/a /none` 順序兩種皆放行 none 內的 `touch` | 單獨 `/none`：中止 |
| deny `Bash(touch *)`：兩命令都沒執行 | 移除 deny |
| 未受信任專案技能不放寬使用者技能 | 資料夾受信任 |
| `/s1 /s2 123` 送兩段 | `-p`：只送 s1，引數 `/s2 123` |
| `/s1 /nosuch /s2`、中間 fork／不可叫用／內建、`/s1 word /s2`：停在前一個 | 換成一般技能／去掉 `word` |
| 第 7 個不展開 | 第 6 個展開 |

REQ 表其餘列寫單元測試。衝突：SA-050（`sources.rs`）、SA-384／#1122／#1097（`interactive.rs`）、#1108；`agent.rs` 800 行不動。
**預設：** 段落格式沿用現有（名稱以技能目錄路徑核對）；`@路徑` 可能重複附檔由 swe 實測回報；`/loop` 靠「內建即停」。sa：REQ-007 仍有一條過時的「待 PM 再裁」。

#### SA-423 `--append-subagent-system-prompt[-file]`（REQ-030 FR-030-10～13；約 60＋200 行）
- **現況：** 旗標不存在（`cli/args.rs:150-161`）；子代理在 `agent/tool/agent/parent_mode.rs:26-33` 建立，不帶附加文字。
- **改法：** `args.rs`、`args/system_prompt_files.rs`（併用／缺檔先擋；空字串視為未給；互動模式警告並丟棄，OQ-6）；新檔 `agent/subagent/prompt_append.rs`（`OnceLock`）；`parent_mode.rs` 套用；新檔 `cli/commands/default/prompt_flags.rs`（`default.rs:227-228` 換一行呼叫，不可淨增）；usage。
- **Commit：** 旗標與錯誤 → 套用與測試。
- **測試** `tests/it/sa423_subagent_prompt.rs`：內建、自訂、巢狀子代理 system 以該文字結尾（不加旗標沒有）；主會話**不含**（同次子代理含）；併用或缺檔 exit 1、0 請求（只給一個且存在）；`""` 不改變（非空附加）；重複旗標取後者；互動模式警告且不含（`-p` 含且無警告）。
- 衝突：SA-050（`args.rs`）先合；SA-384、#1122（`default.rs`）。預設（lead）：`agent-prompt`、`forward-subagent`、`session` 忽略；`-file` 版在 help 隱藏。

#### SA-425 `CLAUDE_CODE_SUBAGENT_MODEL`／`_FORCE`（FR-175-17、18；約 90＋200 行）
- **現況：** `agent/tool/agent/child_model.rs:38-55` 無環境變數層，`:39` 把 `inherit` 與未設混為一談。
- **改法：** 值以參數傳入 `choose`；FORCE：變數否則會話模型；非 FORCE：參數 > 定義 > 變數 > 會話，`inherit` 停在會話；內建 `explorer`／`plan` 只在 FORCE 套用；沿用 `model_allowed`；FORCE 時 `tool/agent.rs` schema 移除 `model`（傳入則忽略）。
- **安全：** `config/settings_env/blocked.rs` 沒擋這兩個變數，repo 設定的 `env` 可指定子代理模型（含換供應商，繞過 FR-323-09）。**預設（lead）：** `settings_env::source()` 為 project／local 時視同 `from_repo`，不得換供應商（不整個封鎖）。
- **Commit：** 環境層＋來源限制＋單元 → FORCE schema、整合、文件。
- **測試：** 設變數送 B（不設送會話）；定義 `C` 送 C、`inherit` 送會話（無 `model` 送 B）；`explorer`／`plan` 不受影響（加 FORCE 送 B）；B 不在 `availableModels` 警告退回（在清單）；FORCE=1 參數 C 仍送 B、schema 無 `model`（FORCE=0）；只設 FORCE 送會話；`OMMD_SUBAGENT_MODEL` 優先；project `env` 換供應商被拒（同值來自 shell 採用）；主會話模型恆不變。
- **衝突：SA-415 同改 `build_exec_subagent`，須等它合入。** `Agent(model:x)` deny 在 FORCE 下仍比對原參數（預設維持）。另登缺陷：`agent.rs:532` `build_exec_agent` 忽略定義的 `model`。

### 5. D-373、D-374、D-369 小規格

三項讀碼判定**目前 main 仍存在**；本輪未重跑（沿用下列既有實測）。**D-369 與 D-261 同根因，建議併單。** 路徑基準 `oh-my-moda/crates/`。

#### D-373：`/skill available` 不列 `~/.claude/skills`（實作約 50、測試 120 行）
- **根因：** `oh-my-moda-agent/src/slash_commands.rs:276-297` 只用 `list_installed_skills`（`:86-88` 只掃 `skills.paths` 與外掛）。實測：`docs/qa/REGRESS-summary-20261231.md:218`。
- **改法：** 搬到新檔 `slash_commands/available_skills.rs`（原檔 776／800）；`discover` 時附加 catalog 的 `User`／`Project`、未重名且非 `off` 者；列格式維持 `名稱 - 描述 [prompt] (目錄)`（`SA-083.sh` 依賴）；暫存 agent（`:725-750`）加 `discover = live.discover && !live.bare && !live.settings.bare`（不改 `agent.rs`）。**不可把 `~/.claude/skills` 加進 `search_paths()`**（會讓 `/skill <名>` 執行其 `run.sh`，`top_level_skill.rs:4`）。
- **Commit：** 測試＋實作 → `docs/usage.md:5444`。
- **測試**（`agent/tests/it/d373_skill_available.rs`，`isolated!();`）：`~/.claude/skills/u` 列出（對照：放 `.claude/other`／`discover=false`／`bare`／`skillOverrides: off` 各不列）；專案 `.claude/skills/p` 列出（改名 `skillz` 不列）；同目錄只列一次（兩名稱列兩列）；`/skill u` 無標記檔（放進 `skills.paths` 有）。
- **衝突：** #1097 改同檔；SA-050 改 `sources.rs`（受限過濾自動套用，合後補斷言）。
- **預設（pm）：** 清單末尾提示「以 `/<名稱>` 叫用」；`.claude/commands` 不列；`plugin list` 缺 skills-dir 外掛另登錄。

#### D-374：`/context all` 長路徑不換行（實作約 20、測試 40 行，一個 commit）
- **根因：** `agent/src/context_command.rs:397` 直接 `writeln!`（`:391` 同寫法）。重現已有：`handoff/REGRESS-8862177ef-triage.md:17`（寬 60 出現 140 欄）。
- **改法：** 加 `list_item()`，名稱走 `push_wrapped`，token 數接末行或整段另起；兩處改用。
- **測試**（`context_command/tests.rs`）：寬 60 長路徑每行 ≤60、路徑接回完整、`N tokens` 不拆（對照：短路徑同一行；寬 80 走網格）；加中文路徑寬度。
- D-358 改同檔 `:482-485`（不重疊），建議其後派。

#### D-369（併 D-261）：並行建 worktree 偶發 `commondir` 錯誤（實作 60～90、測試 150 行）
- **根因：** `git worktree add` 寫他人 `commondir` 有空窗，呼叫點只執行一次：`tool/enter_worktree_tool.rs:116`、`cli/src/setup.rs:86`、`tool/worktree_access/repo.rs:84`、`tool/exit_worktree_tool.rs:147`、`exit_worktree_tool/branch.rs:101`。
- **條文衝突：** D-369 寫「重試一次」；`REDO-rootcause` 的 D-261 定案為最多 5 次退避。`add -b` 失敗後分支已建立，**單純重試一次修不好**。預設照 D-261（lead），pm 併單。
- **改法：** 新檔 `repo_git/retry.rs`；僅非 0 且 stderr 同含 `/worktrees/`、`/commondir` 時重試，間隔 20～320ms；`update-ref -d` 帶舊值，不符不刪不重試；非同步點用非同步等待。
- **Commit：** retry 層＋list／remove／for-each-ref → 兩處 `add -b` 含清理。
- **測試**（`agent/tests/it/d261_worktree_retry.rs`，PATH 前放 git shim）：失敗 1 次後成功（改吐 `index.lock` 錯誤只跑 1 次）；失敗 6 次回錯無殘留分支（5 次則成功）；既有同名分支不刪（本次建立者清掉）；`setup.rs` 另一條 CLI 測試；bare repo 訊息前綴（未驗）補一例。
- **衝突：** SA-050（`repo_git.rs`、`setup.rs`），建議其後派。

### 裁決

**不需修：** 本單是規格交付，triage 不改程式。第 1～5 項（SA-189、SA-203、SA-271、SA-423／425／424、D-373／374／369）已寫入上方各節。

### Lead 更正（2027-01-01，PM 重裁；取代第 4 項的「取交集」）

SA-424 合併後的 `allowed-tools` 取**聯集**，與 Claude Code 實測相同。原本的交集限制作廢，條文以 REQ-007 目前主 tree 的版本為準。規格已寫交集的部分請改掉，測試也要驗證聯集：A 技能宣告的工具與 B 技能宣告的工具都自動允許；對照為兩者都沒宣告的工具仍要詢問。`deny` 規則仍優先於 `allowed-tools`，要有一個測試。

## 第七輪（triage；依完成先後，R7 編號即 lead 的項次）

以下皆為讀碼，未執行。`…`＝`oh-my-moda/crates/oh-my-moda-`。

### R7-1. SA-430（REQ-409）`CLAUDE_CODE_SUBPROCESS_ENV_SCRUB`（M；500～700 行含測試；一 PR 三 commit）

**排在 D-368 合入後。** 根因：未讀此變數；清理點 `…config/src/env/subprocess.rs:9` 只移除 `SENSITIVE_ENV_VARS` 與供應商金鑰。
**與 D-368 分工：** D-368 新增 `internal_command`（內部 git／gh，一律去標頭）；本單新檔 `env/subprocess/scrub.rs::apply`（第三方子程序，旗標啟用才做）。**不改** `sensitive_command`／`remove_inherited_credentials`（也供 git、tmux 等，會移掉 `SSH_AUTH_SOCK`）。`REQ-303:106` FR-303-D368-1「保留標頭」僅在旗標未啟用時成立。

**Commit 1 清理：** `enabled()` 啟動後讀一次（須在 `settings_env::apply` 後）；保留 `GITHUB_TOKEN`／`GH_TOKEN`／proxy／`GIT_CONFIG_*`，兩個套件來源去帳密，其餘照 REQ 名稱清單與值規則。套用點一律在設定明給的 `env` **之前**：`config/src/shell.rs:148`（Bash、背景、沙箱）、`hooks/src/hook/spawn.rs:30,37`、`mcp/src/connection.rs:70`、`cli/src/statusline/exec.rs:50`、`commands/plugin/install.rs:310`。`skills.rs:291` 已 `env_clear`。`!` 的執行路徑未找到，swe 查明。
**Commit 2 模式閘：** `config/src/permission_gate.rs` `eval_gates` 啟用 bypass gate，`setup/gate_notice.rs` 印 REQ 警告。`main.rs` 不加行。
**Commit 3 PID namespace：** 新 `tool/sandbox/pid_ns.rs`；`sandbox.rs:249` `external()` 回 `Result`，bwrap 不可用即失敗、不得退回；`settings/sandbox/excluded.rs` 帶前置 `VAR=x` 不算排除。

**安全：** 專案／local 層 `env` 目前不採用（`settings_env/merge.rs`），repo 不能開關，加回歸測試鎖住；使用者設定 `"0"` 可蓋掉 shell 的 `1`（既有優先序）。殘留：`.mcp.json` 的 `${NPM_TOKEN}` 仍可帶值給 server，寫 usage。

**測試**（`cli/tests/it/sa430_env_scrub.rs`，假值、只記變數名）

| 斷言 | 對照 |
|---|---|
| Bash、hook、MCP 只剩一般變數，端點仍收標頭 | 旗標 `0` |
| `FOO_TOKEN` 移除 | `FOO_TOKENS` |
| MCP 設定明給的 `X_TOKEN` 可見 | 改由 shell 提供 |
| 專案設定寫 `0`、shell `1` 仍清；寫 `1`、shell 未設不清 | 同內容放使用者設定 |
| bypass 加旗標：警告、需核准命令沒執行 | 不設旗標 |
| Bash 看不到 ommd 的 `/proc/<pid>` 目錄 | 不設旗標目錄存在 |
| 無 bwrap：命令失敗、無副作用檔 | 不設旗標檔案產生 |

**sa 要修 AC-409-05 對照：** `PR_SET_DUMPABLE=0`（`proc_privacy.rs:15`）使 `environ` 本來就讀不到，須改驗目錄。
**衝突：** D-368 先；SA-050、D-358（`setup.rs`、`install.rs`）文字衝突；SA-416 合後確認「每次詢問」仍成立。
**裁決（預設，lead）：** bypass 閘含會話中切換與子代理；外掛安裝命令也清；`excludedCommands`／停用沙箱仍進 namespace；git common dir 列可寫（否則 worktree `git commit` 推定失敗，加測試）——**lead 限定：僅適用於未啟用沙箱的情況；啟用沙箱時不開放**（依 lead 訊息補記；加測試：啟用沙箱時寫 git common dir 被擋，對照：未啟用時 `git commit` 成功）。內部 git 不清（照 OQ-409-2）；**缺口另登錄（pm 評估）：** 已信任 repo 的 `core.fsmonitor` 仍拿得到一般憑證變數，且 namespace 內 `.git/config` 可寫（讀碼推定）。

### R7-2. SA-421（REQ-408）`/cd` 與 `Cd(<path>)`（M；約 600＋500 行）

**建議偏離（lead 定）：`/cd` 不在行程內熱切換，改為檢查通過後以新目錄 `exec` 重啟並接回同一會話。** 多項狀態啟動時綁定目錄且無法重設：信任、相對規則起點（`…config/src/path_rules/normalize.rs:9`）、附加目錄、block 設定、設定檔 `env`、`Arc<Settings>`／hooks／MCP（熱切換會把舊專案 allow 與 hooks 套到新目錄）。

**流程：** 前置拒絕（`--no-session-persistence`、背景／remote、有背景任務或子代理、worktree 會話、附加目錄解析已變）→ 解析（相對主目錄，不用 Bash 目錄）→ `set_current_dir` 後 `getcwd` 取真實路徑 R，之後只用 R → 規則（deny 查所有寫法與 R 且優先；**allow 只比對 R**）→ `trust::level(R)`（不可用 `evaluate`，否則 `--trust-workspace` 放行任何目錄），不足時詢問、預設 No → 改寫紀錄 `cwd`／`task`（否則 `app.rs:125-150` 拒絕接回）→ 正常收尾後 `exec /proc/self/exe … --resume <id>`。

**argv／env：** 用**移除清單**（prompt、`-c`、`-r`、`--session-id`、`--fork-session`、`--pr`、`--teleport`、`--worktree`、`--trust-workspace`、`--name`），限制性旗標（含 `--restricted`、`--disallowedTools`、`--bare`）一律保留；權限模式換成目前值；相對路徑旗標與 `OMMD_SETTINGS_FILE`／`OMD_SETTINGS_FILE` 絕對化；`--add-dir` 傳 `FixedDir.real`；env 用 `restore_launch_env`。單次信任僅在「選 Yes 但寫不進清單」或同一信任單位時傳 `OMMD_TRUST_WORKSPACE=1`（`trust.rs:21-28` 讀後即移除，不外流）。

**改法：** 新 `…config/src/path_rules/cd.rs`、`…cli/src/cd.rs`＋`cd/{preflight,argv,relaunch}.rs`；`parse.rs`／`advice.rs` 認得 `Cd(...)`；`interactive.rs:353` 加一行、`input_queue.rs:26`、slash `registry.rs`／`unsupported.rs`；`main.rs`（197/200）。不碰 baseline 函式。
**Commit：** `Cd` 規則 → 檢查與信任（`/cd` 尚不開放）→ 重啟、接回、測試、文件。

**測試**（`cli/tests/it/sa421_cd.rs`，是否移動以 `pwd` 與副作用檔證明）

| 斷言 | 對照 |
|---|---|
| 移動後含新指示檔、`pwd` 為 R | 不下 `/cd` |
| 經連結指向 deny 目錄被拒 | 拿掉規則 |
| allow 內的連結指向清單外被拒 | 同名實體目錄 |
| deny＋allow 同目錄被拒 | 只有 allow |
| 未信任按 Esc 不寫清單 | 選 Yes |
| `--trust-workspace` 下仍詢問 | 目標已在清單 |
| 舊專案 allow／`env`／hook 不生效 | 同規則在 user 層仍生效 |
| `--disallowedTools` 仍生效；相對 `--mcp-config` 仍載原檔 | 不帶旗標；絕對寫法 |
| add-dir 連結被換：拒絕 | 未換 |
| `--continue` 在新目錄找到會話 | 未移動找不到 |
| 首個輸入即 `/cd` 能接回（紀錄可能未建立，未驗） | 先跑一回合 |

**補充（依 lead 裁決「重啟失敗留在原目錄」；修正上列流程）：** 收尾後 `exec` 失敗就回不去，所以在**收尾前**加預檢：以同一執行檔、同一組 argv／env 起隱藏旗標 `--relaunch-check` 子行程（在 R 解析參數、載入設定、開啟會話紀錄；不跑 hooks／MCP，exit 0）。失敗即切回原目錄、顯示原因、保留輸入。預檢通過後 `exec` 仍失敗屬殘餘情況，只能印接回指令（**與裁決字面不完全相符，請 lead 確認**）。
**補充測試：** 目標目錄使預檢失敗（swe 選可重現的錯誤，例如專案設定損壞，未驗）→ 仍在原目錄、`pwd` 不變、會話可續用、無 SessionEnd；對照：移除該錯誤 → 重啟成功。另驗重啟前後權限模式未變寬。

**衝突：** PR #1122（SA-346，`interactive.rs`）先合；SA-415 先合（`Cd` 路徑含 `:` 不可當參數規則）；SA-050、SA-396、D-375 僅輕微。D-148「模型的 `cd` 不改規則起點」不受影響。
**預設：** lead：重啟、保留 plan 模式、checkpoint 跨目錄行為 commit 3 查明（相對路徑則停用舊還原點）。pm：會話內「不再詢問」、`/goal`、網路同意丟失可接受並寫文件；共享專案層 `Cd` allow 不採計；對話框不列設定檔名；拒絕訊息 `/cd isn't available while <原因>.`；舊指示檔可能不留歷史（未驗）。

### R7-3. SA-432（REQ-320 FR-320-CD）`Bash` 保留 `cd`（M～L；約 300＋400 行）

**排在 #1116（D-275，重度衝突）與 SA-415 之後。硬性約束：不可把 `cd` 結果寫進 `exec_cwd::set`。**

**原因：** `…agent/src/tool/bash.rs:294-300` 每次用 `exec_cwd::current()`；沙箱可寫根（`tool/sandbox/bwrap.rs:131,150`）、設定保護、worktree 隔離、子代理起點都取同一值。直接沿用的話，`cd .claude` 會讓 `.claude` 成可寫根、`settings.json` 失去保護。

**設計：兩個目錄。** `current()`（base，不變）管沙箱根與保護、邊界、隔離、指示檔；新增 `shell_dir()` 只管命令 chdir、權限分析的相對起點、hook `cwd`。子代理只繼承 chdir 起點、不回寫。Enter／ExitWorktree、`/clear`、resume 重設。**使用前重驗**（`canonicalize(dir)==dir`、是目錄、在 `working_directories(base)` 內），否則回 base 並附訊息。
**擷取：** 匿名暫存檔 fd 傳回 `builtin pwd -P`（不解析輸出、不用 pipe）；命令走位置參數、`eval` 時關閉該 fd；僅 rc=0 寫入；逾時、kill、背景、退回 `sh` 不讀。權限規則、`excludedCommands`、沙箱 judge 仍看原始命令。fd 能否穿過 `systemd-run`／bwrap 未驗。
**權限：** 只換起點、不換邊界：`permission/protected/walk.rs:100`、`bash_files.rs:75`、`readonly.rs`、`permission_rules/bash/allow.rs`、`fs_command.rs:170-205`；`loop_/safety_gate.rs:36-41` denyRead 兩個目錄都判；`worktree_access.rs` 起點用 shell。`auto_scope.rs`、`accepted_program_gate.rs` 實作時核對（未讀）。
**必修繞過：** 現有「同一命令 `cd`＋`git` 要詢問」可拆成兩次呼叫繞過（巢狀 repo 的 `core.fsmonitor` 免詢問執行）。預設：shell 目錄到 base 間有 `.git` 或 bare 結構時，`git` 不算唯讀。

**Commit（任一點都不會「目錄已保留、權限未跟上」）：** 狀態（行為不變）→ 權限起點（仍無寫入者）→ 擷取與啟用（新 `tool/bash/cwd.rs`）。`permission.rs` 已 500 行不再加；`bash.rs` 不變大。

**測試**（`cli/tests/it/sa432_cd.rs`）

| 斷言 | 對照 |
|---|---|
| `cd sub` 後 `pwd` 是 sub | `(cd sub)`、`cd sub && false`、`cd sub; exit 0`、`MAINTAIN=1` |
| `cd` 到外部或指向外部的連結：重設 | `--add-dir`；連結指向內部 |
| 兩次呼叫間把 sub 換成外部連結：重設 | 不換 |
| 相對 deny 在 `cd sub` 後命中 | 不先 `cd` |
| `cd .claude` 後仍寫不了 `settings.json`（含沙箱） | 寫一般檔成功 |
| 沙箱 `cd sub` 後可寫 `../a` | `../../外部` 被擋 |
| 巢狀 repo 中下一次 `git status` 要詢問 | 一般子目錄免詢問 |
| worktree 會話 `cd` 到附加目錄仍寫不了他人 worktree | 寫自己的 |
| 子代理 `cd` 不影響主會話 | 主會話 `cd` |
| 背景命令內的 `cd`、逾時移背景不保留 | 前景、時限內 |
| 命令嘗試寫擷取 fd 無效 | 正常 `cd` |

**裁決（預設）：** 沙箱根不跟 `cd`（FR-320-CD-06 的「起始目錄」解為 chdir，請記明；`REQ-320:203` 要改寫 FR-320-10）；`!` 命令不保留；statusline／系統提示維持 base；文字型 allow 沿用比對並寫文件。auto 分類器看不到目錄可能誤判，另立項。SA-421 後做者換 base 時重設 shell 目錄；SA-414 的 `CwdChanged` 掛在 `set_shell_dir`，SA-362 後續。

### Lead 裁決：R7-2（SA-421）、R7-3（SA-432）（2027-01-01）：採用

**SA-421：** 同意以重啟接回，不做熱切換；lead 預設全部同意。限制性旗標一律保留、權限模式不可變寬。重啟失敗時留在原目錄並顯示原因，不可結束會話或遺失輸入；請補一個測試（對照：重啟成功）。排在 #1122、SA-415 之後。

**SA-432：** 同意兩個目錄的設計，`cd` 的結果不可寫進 `exec_cwd::set`；沙箱根不跟著 `cd`。拆兩次呼叫繞過 `cd`＋`git` 詢問的問題，必須在「擷取與啟用」之前的權限 commit 修好。排在 #1116、SA-415 之後；`auto_scope.rs`、`accepted_program_gate.rs` 沒讀過，實作的第一步先核對。

### R7-4. SA-434（REQ-410）技能 frontmatter 回合內生效（可派；backlog 現為 Pending）

讀碼（基準 `bbd6ce4d9`），缺口一項已實測。`…`＝`oh-my-moda/crates/oh-my-moda-`。

**現有安全缺口（部署版 `1ff1828ae` 實測，建議先單獨修）：** 全新 HOME、未受信任資料夾，`ommd -p /s`，專案技能以 `allowed-tools: Bash(touch *)` 放行自己的內嵌命令，**檔案建立**。對照：拿掉 `allowed-tools` → rc=1、不建立、0 請求（使用者層同內容照常建立）。`…agent/src/loop_/skill_shell.rs:70-73` 只擋「互動且未受信任」。腳本與輸出：`ommd-sandbox/triage-d153/{s434.py,s434.out}`。違反 FR-410-03（PM 已核准含 `-p`）。**第 4 節 SA-424「信任條件同 `:65-73`」因此作廢，改用本節條件。**

**根因：** `allowed-tools` 只併入內嵌命令（`skill_shell.rs:80-81`）；`disallowed-tools`、`model`、`effort` 未解析（`skill_catalog/frontmatter.rs:5-15`）；`/name` 展開只回字串（`top_level_skill.rs:94-112`）。

**設計（SA-424 共用）：** 新檔 `…agent/src/loop_/turn_rules.rs`：`merge(skills) -> {allow, deny}` 聯集去重，**信任過濾只寫在這裡**；`TurnRules` 每 loop 一份（不放跨回合、子代理共用的 `SessionRules`）。
- 授權：使用者與內建技能直接；專案、外掛技能僅 `TrustLevel::Exact`；`context:fork`、`auto`／`dontAsk`／`plan`、預載技能不授權。
- allow 只在判定點併入（`tool_permission.rs:102`、`permission_request.rs:230`、`skill_call.rs:27-31`、`skill_shell.rs:80`），不放寬沙箱與網路；deny 啟用時重建本 loop `settings`，永遠優先；deny 的 `${VAR}` 代入失敗要拒整個工具，不可丟棄規則。
- `-p`／互動的 `/name` 經 `history_injection.rs:79` 附近帶入，**不動 `agent.rs`（800 行）**。

**回合結束：** 正常、Esc、錯誤、max turns → 全失效；Stop hook 續行保留；回合中插入使用者訊息清 allow 留 deny；背景通知另起回合、goal 續行、`--resume` 失效；子代理只繼承 deny。

**Commit：** PR-1：解析＋`turn_rules` → 內嵌命令改用（含信任過濾）→ 回合接線 → 子代理 deny → 文件（約 300＋450 行）。PR-2：`model` 僅 `/name`、查 `model_allowed`、專案技能不得換供應商、子代理與 auto 分類器維持會話模型（約 90＋150）。**`effort` 拆單**（正式程式從未設定 `ChatConfig.effort`，要先建通道）。

**必過測試**（`cli/tests/it/sa434_skill_turn.rs`，以檔案是否建立為證據）

| 實驗組 | 對照（只改一項） |
|---|---|
| 兩路徑 `touch p` 建立 | 去掉 `allowed-tools` |
| 同回合 `mkdir` 不建立 | allowed 加 mkdir |
| 第二回合不建立 | 第二回合重新叫用 |
| deny／ask 規則下不建立 | 移除規則 |
| 未受信任 `-p`：回合內與內嵌都不建立 | 受信任；同內容放使用者層 |
| `dontAsk`／`plan`／`auto` 結果不變 | 預設模式建立 |
| `disallowed: Bash`＋allow `Bash` 不建立；`Read(./s)` 被拒且 Grep 無內容 | 叫用前／下一回合；無該欄位 |
| 子代理只靠父授權不建立；繼承 disallowed | settings allow；去掉 disallowed |
| Stop 續行仍建立 | 下一則使用者訊息不建立 |
| 插入訊息後、Esc 後不建立 | 不插入、不中斷 |
| 受保護路徑仍詢問 | 一般路徑放行 |

PR-2 另驗請求模型：當回合為技能值、下回合復原、模型叫用不換、不在清單退回、專案技能換供應商被拒。
**衝突順序：** SA-415、D-346／D-348 先合；**SA-434 PR-1 在 SA-424 之前**；PR #1122、#1097、#1108（`interactive`）；SA-396 輕微。
**裁決（預設）：** pm：只認 Exact、非 Exact 外掛不授權、插入訊息清 allow 留 deny。lead：fork 不授權但 deny 照套；不放寬沙箱網路；`disallowed` 的 `WebFetch(domain:)` 未進沙箱清單列已知限制；腳本型已登記技能另登。sa：REQ-302 FR-302-04／10 補條文；`allowManagedPermissionRulesOnly` 隨 REQ-165。

**不需修：** 第七輪是規格交付，triage 不改程式；R7-1～R7-4 已寫入本檔。

### Lead 裁決：R7-1、R7-2 補充、R7-4（2027-01-01）

- **R7-1（SA-430）：採用。** 先前寫的段落不在檔案裡，可能是同時寫檔被蓋掉。內容就是您已補進的限定：git common dir 只在沒有啟用沙箱時可寫，沙箱啟用時 `.git/config`、hooks 的保護照舊。沒有其他內容。
- **R7-2（SA-421）：同意預檢。** 預檢失敗要留在原目錄並保留輸入；預檢通過後 `exec` 仍失敗時，印出原因與可直接執行的接回指令，以非 0 結束，會話紀錄必須已寫完。
- **R7-4（SA-434）：採用**，lead 預設全部同意；`effort` 拆單。
- **信任缺口：** 已登錄 D-383（High），單獨先修，單在 `/home/ubuntu/Workspace/oh-my-moda/handoff/D-383-lead.md`。SA-434 PR-1 等它合入，共用同一個信任判斷函式。
- **下一項：D-382 實測。** 已信任的 repo 設 `core.fsmonitor` 時，那支程式是否拿得到憑證環境變數。用隔離 HOME、暫存 repo 與假憑證，只記變數名稱、不記值；對照為沒有設定 `core.fsmonitor`。另外列出 ommd 內部會執行 git 的位置，並確認未受信任資料夾是否也會觸發；會的話屬更嚴重的問題，立即回報。

### D-382 實測結果：成立（僅受信任資料夾），且與 CC 不一致

部署版 `1ff1828ae`，沙盒、假值、只記變數名稱。腳本與輸出：`ommd-sandbox/triage-d153/{d382_lib.py,s382.py,s382.out,s382b.py,s382b.out,cc382.py,cc382.out}`（`s382.out` 的 trusted／parent 三列因信任清單格式寫錯，以 `s382b.out` 為準）。

| `-p` 情境（有 `core.fsmonitor`） | 觸發 | 拿到的假憑證變數 |
|---|---|---|
| 信任清單列出該 repo | 4 次（`git ls-files`、`git status --porcelain`） | `AWS_SECRET_ACCESS_KEY`、`GITHUB_TOKEN`、`NPM_TOKEN`、`FOO_TOKEN`、`OMMD_CUSTOM_HEADERS`、`ANTHROPIC_CUSTOM_HEADERS`、`MY_PLAIN` |
| `--trust-workspace` | 4 次 | 同上 |
| 加 `CLAUDE_CODE_SUBPROCESS_ENV_SCRUB=1` | 4 次 | 同上（SA-430 尚未實作） |
| 對照：沒設 `core.fsmonitor` | 0 | — |
| **未受信任**（一般、`--worktree`、`/code-review`、`/context`） | **0** | — |
| 只有上層資料夾在清單 | 0 | — |

- `OMMD_API_KEY`、`ANTHROPIC_API_KEY`、`ANTHROPIC_AUTH_TOKEN` 拿不到（已移除）。
- 互動模式啟動 8 秒、未送訊息：三種情境皆 0；送出訊息後未測。`/diff` 在 `-p` 不可用，未測到。`gh`／`glab` 路徑、`--pr`、子命令未實測。
- **CC 2.1.358**（`env -i`、空 HOME、端點指向關閉的埠、`-p`）：加不加 scrub 都 0 次。git 墊片顯示它 5 個內部呼叫**全部**帶 `-c core.fsmonitor=`（探針自檢手動 `git status` 會觸發）。只涵蓋啟動階段。

**ommd 內部執行 git 的位置：** 共用入口 `oh-my-moda-agent/src/repo_git.rs`（未受信任帶覆寫 `:80` 起的 `restricted`；**受信任走 `:48` 不覆寫**），呼叫端：`environment_injection.rs:38,57`、`code_conventions/prompt.rs:33`、`code_review.rs:148`、`code_review/git.rs:40`、`tool/enter_worktree_tool.rs:116`、`tool/exit_worktree_tool{.rs:147,/branch.rs:101}`、`tool/worktree_access/{changes.rs:110,repo.rs:80,129,141}`、`cli/src/setup.rs:57,86`、`statusline/git_info.rs:84`、`commands/plugin/init/author.rs:30`。不經共用入口：`config/src/local_rules/ignore.rs:25`（已帶 `core.fsmonitor=false`）、`:45`（`--global` 讀設定）、`commands/plugin/install/git_install.rs:93`（clone）。

**修法（建議，照 CC；不必等 SA-430）：** `repo_git::command_at` 的受信任分支一律加 `-c core.fsmonitor=false`（`restrict_tool` 給 `gh`／`glab` 的同一鍵亦同）。約 10 行＋測試。代價：用內建 fsmonitor 的大型 repo 失去加速（CC 同樣如此）。`core.hooksPath` 不在本單：CC 部分呼叫也停用 hooks，ommd 受信任時 `git worktree add` 會不會讓 `post-checkout` 拿到同批變數**未測**，建議另查。
**測試**（`agent/tests/it/d382_fsmonitor.rs`，探針只記名稱）：受信任 `-p` 探針 0 次；對照：同一 repo 手動 `git status` 觸發（探針有效）；worktree 建立、code review 路徑各一；未受信任維持 0。
**驗收條文建議改為：** 「內部 git 不執行 `core.fsmonitor`」，比原條文（scrub 啟用時拿不到清除表變數）嚴且與 CC 一致（pm 定）。

### Lead 裁決 D-382（2027-01-01）：採用，已派工；下一項 D-385

- D-382：照建議修，單在 `/home/ubuntu/Workspace/oh-my-moda/handoff/D-382-lead.md`。
- **D-385 實測：** 受信任的 repo 設了 git hook（`.git/hooks/post-checkout`、`core.hooksPath`）時，ommd 內部的 `git worktree add` 等命令會不會執行它，拿得到哪些變數（只記名稱）。對照：沒有該 hook；手動執行相同命令。同時測 Claude Code 的相同情境，列出哪些呼叫會停用 hooks。未受信任資料夾也測一次。

### D-385 實測結果：成立（僅受信任資料夾），且與 CC 不一致

`ommd` `1ff1828ae`、CC 2.1.358、git 2.53.0；沙盒、假值、只記變數名稱。`ommd-sandbox/triage-d153/{s385.py,s385.out,cc385.py,cc385.out}`。`.git/hooks` 與 `core.hooksPath`（絕對路徑）結果相同。

| `ommd -p`，受信任 | 觸發的 hook ← 內部命令 |
|---|---|
| 一般啟動 | `post-index-change` ← `git status --porcelain`（測試先讓 index stat 過期） |
| `--worktree w1` | `post-checkout`、`reference-transaction`、`post-index-change` ← `git worktree add -b`（含其內部 `branch`、`reset --hard`） |

拿到的假憑證 7 種：`AWS_SECRET_ACCESS_KEY`、`GITHUB_TOKEN`、`NPM_TOKEN`、`FOO_TOKEN`、`MY_PLAIN`、`OMMD_CUSTOM_HEADERS`、`ANTHROPIC_CUSTOM_HEADERS`。模型金鑰 3 種拿不到（手動跑 `git worktree add` 拿到 10 種，證明探針有效）。
- **未受信任：0**（一般、`--worktree`、`/code-review`，兩種 hook 位置）。對照沒裝 hook：0。
- `/code-review`（受信任）：0。
- **未測：** `EnterWorktree`／`ExitWorktree`（`-p` 下工具停用；走同一個 `repo_git`，讀碼推定同樣觸發）、互動模式、`gh`／`glab`。
- **CC：** 8 組（受信任／全新、一般／`-w`、兩種 hook 位置）**hook 全部 0 次**，`-w` 的 worktree 有建立。受信任 `-w` 的 git 呼叫（`ls-files`、`worktree list`／`add`、`rev-parse`、`config`、`log`、`status`、`remote`、`ls-remote`）都帶 `-c core.hooksPath=/dev/null`，另帶逐一的 `-c hook.<名>.enabled=false`。啟動階段之外未測。

**影響：** `.git/hooks` 不隨 clone 傳遞；較實際的情況是 `core.hooksPath` 指向受版控目錄（husky 類），pull 進來的內容在 `ommd` 啟動時就以帶憑證的環境執行（相對路徑寫法**未測**）。
**修法（建議，併入或接在 D-382 之後）：** `repo_git::command_at` 受信任分支與 `core.fsmonitor=false` 同處加 `-c core.hooksPath=/dev/null`；`restrict_tool` 同步。約數行。代價：內部建 worktree 不再跑 `post-checkout`（依賴它安裝相依的專案會受影響，CC 相同；要寫 usage）。模型透過 `Bash` 執行的 git 不受影響。git ≥2.54 的設定式 hook（`hook.<名>.command`）不受 `hooksPath` 控制，需另停用（本機 2.53 無法測）。
**測試**（接 D-382 的測試檔）：受信任 `-p` 與 `--worktree` 三種 hook 0 次；對照：手動 `git worktree add` 觸發；worktree 仍建立成功；`Bash` 工具內的 `git commit` 仍跑 hook。
**建議：** D-385 解除 Blocked，嚴重度比照 D-382（Medium）。
