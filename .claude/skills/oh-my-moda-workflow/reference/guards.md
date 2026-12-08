# 防護（hooks）

本檔為防護規則正本（原 AGENTS.md Git Worktree §6「git 端防護」「push 前預檢」、Git Worktree §7 禁止指令、§8 中斷時保存 WIP）。

被擋時：**讀擋下的理由照做，不要換寫法繞過**（繞過會被當成違規處理）。誤擋時寫 `handoff/` 交 coordinator 修 hook 的根因。擋下紀錄在 `docs/coordination/unexecuted-cmd.log`（每次擋下一行，含 git-guard 的 gh／cargo／backport／出版旗標）。

## Claude／moda hooks（`~/.claude/settings.json`，腳本在 `scripts/hooks/`）
只在 moda（`ANTHROPIC_BASE_URL=127.0.0.1:4000`）與 ommd-moda（`OMMD_BASE_URL`）工作階段生效；coordinator 不受限。

| hook | 時機 | 擋什麼 | 正確做法 |
|---|---|---|---|
| git-guard.sh | Bash 前 | clean／stash／reset --hard／整目錄還原／fetch・pull・push・origin/／branch -f・update-ref／刪改 tag／主 tree 切分支・rebase・reset・amend・merge（PM `changelog-*` ff-only 除外）／從 develop 開分支／寫 release・develop worktree／自行建立 `*-backport-v*` 分支（只能 `backport-register.sh`）／main 非批次合入／停用 git hooks（`core.hooksPath`、`include.path`／`includeIf`，大小寫不分，經 `-c`、`--config-env`、`git config`；`--no-verify` 與其縮寫 `--no-v…`；`commit -n`；`commit-tree`）／設定或匯出出版旗標 OMMD_RELEASE_TAG・OMMD_PUSH_OK・OMMD_BATCH_MERGE・RELEASE_WRITER 與 GIT_CONFIG_COUNT／KEY_n／VALUE_n／PARAMETERS／GLOBAL／SYSTEM／NOSYSTEM（任一個字以 `NAME=` 開頭，含引號拆字與 `env 'NAME=1'`；純資料指令（sed／grep／rg／echo／printf／cat／jq 等）以外的指令參數裡任何位置的 `NAME=`，含 `bash -c`、`eval`、`env -S "…"`；sed／grep 樣式、echo 文字內的旗標字樣不算設定（2026-12-08 重播）；或 export／declare／typeset／readonly／local／read／mapfile／unset 當指令時的參數、`for` 迴圈變數、`printf -v` 目標。不論指令是否含 git。只提到名稱不擋，例：`rg OMMD_PUSH_OK`、`git log -S OMMD_PUSH_OK`、`[ $RELEASE_WRITER = 1 ]`；但以名稱緊接 `=` 開頭的字（例：`grep 'OMMD_PUSH_OK=1'`）仍視為設定。例外：`GIT_CONFIG_GLOBAL=/dev/null`、`GIT_CONFIG_NOSYSTEM=1`）／`gh` 只放行唯讀白名單：`pr view・list・status・diff・checks`、`issue view・list・status`、`run view・list・download・watch`、`repo view・list`、`release view・list・download`、`workflow view・list`、`label・cache list`、`auth status`、`search`、`status`；`gh api` 只放行 GET（`-X`／`-XPOST`／`--method=` 各種寫法都認）且不帶 `-f`／`-F`／`--field`／`--raw-field`／`--input`、不得 `graphql`、不得以 header 覆寫方法；其餘（`pr merge・create・comment・ready・edit・close・reopen`、`workflow run`、`run cancel・rerun・delete`、`secret`、`release create・upload・edit・delete`、`repo edit・delete`、`ruleset`、`auth token`、`alias`…）一律擋；review tab（`OMMD_AGENT_ROLE=review`，本身沒有 Bash）只放行唯讀 git、不得執行 gh。判斷前先以 `lib-hook.sh` 依 shell 詞法正規化（`"git"`、`g\it`、`gi""t`、`$'git'`、續行、註解、heredoc 本文），逐個簡單指令判斷並略過 env／sudo／xargs／timeout 等包裝；`cd`／`pushd`、`-C`、`--git-dir`、`--work-tree`、`GIT_DIR=`、`GIT_WORK_TREE=`（含 export）決定作用目錄；擋下紀錄類別 `DENY git/<gh|cargo|backport|flag|git>`，`*_TOKEN=`、`*KEY=`、`Bearer` 值遮成 `***`。指令內的 `$( )`／反引號不切斷外層指令（內容另行檢查）；`case … in` 的模式清單（`a|swe-*)`、`*)`）不算指令（ommd-run-guard 同）；git 的子指令由 `$( )` 產生時擋下，`-C`／`--git-dir` 目標含 `$( )` 時視為主 tree。受保護路徑（2026-12-08 安全審查，`lib-hook.sh` `hook_pathclass`）：憑證 `~/.config/gh`、`~/.config/claude-oauth`、`~/.config/litellm-moda/master_key` 任何指令的參數或重導向碰到就擋（cat／less／head／cp／base64、`bash -c` 字串）；主 tree 的 `scripts/hooks`、`scripts/git-hooks`、`.github`、`oh-my-moda/rust-toolchain.toml`、`oh-my-moda/.cargo` 與 `~/.local/state/oh-my-moda/pr-approved/` 寫入就擋（重導向 `>`／`>>` 目標，tee／cp／mv／rm／ln／install／rsync／touch／truncate／chmod／mkdir／dd 等的參數，`sed -i`／`perl -i`，`bash -c` 字串含路徑與寫入字樣）；路徑以 `~`／`$HOME`／cd 追蹤後的相對路徑展開並 `realpath -m` 正規化；拋棄式 worktree（`oh-my-moda-wt/*`、`/tmp`）不受限。`gh pr create／edit／merge` agent 一律不得直接下，只由 `scripts/pr-open.sh`、`scripts/pr-land.sh` 等腳本內部呼叫（腳本內的 gh 不經 hook） | 在自己的 worktree 工作；需要的動作交給對應腳本或角色 |
| edit-guard.sh | Edit/Write（工具 Read／NotebookEdit 也處理，需 settings.json matcher 含這兩個才生效） 前 | 讀寫憑證檔（`~/.config/gh`、`claude-oauth`、`litellm-moda/master_key`）；寫主 tree 的 `scripts/hooks/**`、`scripts/git-hooks/**`、`.github/**`、`oh-my-moda/rust-toolchain.toml`、`oh-my-moda/.cargo/**`（拋棄式 worktree 不受限）；寫 `~/.local/state/oh-my-moda/pr-approved/`；改主 tree 的程式碼（`oh-my-moda/crates`、`Cargo.*`）；Edit 的 old_string 不在檔案中；非 PM 改 changelog；非 PM 改出版計畫 `docs/releases/next.md`；寫 `~/.local/state/oh-my-moda/release/`（hold、manifest、backport 登記）；review tab 寫開工紀錄那個 PR 的 review 單以外的檔案；非 review 角色寫 `handoff/PR-<n>-review.md` | 用 worktree 絕對路徑；先 Read 再逐字複製 |
| path-typo-guard.sh | Edit/Write/Bash 前 | 拼錯的目錄（oh-my-odda…）、放錯層（`oh-my-moda/handoff/`、`oh-my-moda/docs/coordination/`、根目錄 `docs/requirements/`）、`oh-my-moda/main.rs`、**用 sed／重導向／tee／cp／python 寫 backlog.md**、以 shell 寫 `docs/releases/next.md`（只能 `release-plan.sh`）或 `~/.local/state/oh-my-moda/release/`、非 review 角色以 shell 寫入／複製／刪除 `handoff/PR-<n>-review.md` | 交接單寫根目錄 `handoff/`；backlog 用 Read＋Edit |
| herdr-prompt-guard.sh | Bash 前 | prompt 自己、交接單相對路徑或不存在、送 coordinator 非三種標頭、在 swe-ommd 左 pane 啟動 moda／claude／codex、建立（`tab create`）或改名（`tab rename`）tab 時 label 不是 `swe-<數字>`、`swe-ommd` 或常駐角色（lib-roles.sh RESIDENT 與 platform、review、qa、watchdog；未指定 `--label` 也擋）、`workspace create`、在 label 不符的 tab 內以 `pane run`／`send-text` 啟動 moda／claude／codex／ommd 或 `agent start`（2026-12-09）、swe 已達上限 3 時開或改名成 swe tab、關閉未完工的 swe tab（swe_facts 非 done／start／unknown；例外：階段 dev 且 `handoff/backup/<TaskID>/` 已有比工作樹內最新修改還新的 `*.diff`／`*.patch` 時放行，供出版阻斷單搶佔與中斷 swe 使用，2026-12-08） | 絕對路徑＋先 `ls`；只送允許的標頭；swe 用 `next_n swe` 取號、達上限排隊；中斷或搶佔 swe 時先 `git -C <worktree> diff > handoff/backup/<TaskID>/<TaskID>-swe-N.diff` 再關 tab |
| ommd-run-guard.sh | Bash 前 | 每個 ommd／omd 呼叫各自要被同一個簡單指令中的 `timeout [選項] <時長>` 直接包住（可夾 env／nice 等包裝；時長 >0 且 ≤600 秒；`-s` 只能 TERM／KILL／INT／HUP（15／9／2／1）；不得 `--foreground`）；輸出上限逐條管線：ommd 所在管線要接到 `head`／`tail`（`grep -m N`、`wc` 也可），ommd 那一段的 stdout／stderr 不得導向檔案（`/dev/null` 除外；兩者都丟 `/dev/null` 時不需上限），`( )`／`{ }` 群組看群組之後，`$( )` 內的輸出要在裡面就限制；不得背景或分離執行（run_in_background、shell `&`、nohup／setsid／coproc／systemd-run 包住；指令含 ommd 字樣且用 disown／tmux／screen／at／batch／script）。正規化同 git-guard，另檢查雙引號內的 `$( )`、反引號、`$'ommd'`、brace／glob 指令名（`{ommd,}`、`om{m,}d`、`omm?`、`omm[d]`）；heredoc 本文與註解不算指令 | `timeout 60 ommd -p "…" </dev/null 2>&1 \| head -200`，只在沙盒、前景 |
| unexecuted-cmd-guard.sh | Stop | 回覆列出指令卻沒用 Bash tool 執行（只判斷最後一輪；2026-12-09 起只解析 transcript 尾端：2 MB 起，找不到最後一輪起點就 ×4，上限 32 MB，該輪超過上限時放行；`--audit` 全檔解析） | 真的執行並貼輸出 |

hook 自身失效與環境（2026-12-08）：所有 hook 以 `#!/bin/bash` 執行並載入 `scripts/hooks/lib-hook.sh`，PATH 固定 `/usr/bin:/bin` 在最前（只追加 herdr 所在的 `~/.local/bin`），jq 固定 `/usr/bin/jq`；`OMMD_HOOK_JQ`／`OMMD_HOOK_BIN` 只給 hooks-test 覆寫（hook 的環境來自 moda 啟動程序，agent 無法改）。載入失敗時 PreToolUse hook 擋下、Stop hook 可見地報錯。Bash／Edit／Write 前的五支 hook 在 jq 缺少、損壞或輸入非 JSON 時 **fail-closed**（exit 2 擋下，stderr 說明「jq 無法解析 hook 輸入」）；Stop hook（unexecuted-cmd-guard）是提醒性防護，jq 編譯／執行失敗時 **fail-open 但可見**：stderr 印「jq 失敗」、擋下紀錄寫一行 `HOOKERR unexecuted-cmd-guard …`、exit 1（不阻擋，避免 agent 每輪被擋卻無法自修）；transcript 寫到一半的行逐行略過，不算失敗。五支 PreToolUse hook 對**非預期錯誤**一律 fail-closed：載入 lib 後先呼叫 `hook_failclosed`，外層以 `--hook-inner` 重跑同一支 hook，內層結束碼不是 0／2（`set -u` 的 unbound、語法錯、指令崩潰——Claude Code 把 rc=1 當非阻擋錯誤＝放行）時改為 exit 2，stderr 印「hook 內部錯誤：<檔名: line N>」，擋下紀錄寫 `DENY <hook>/HOOKERR`；hooks-test 以測試掛點 `OMMD_HOOK_TEST_CRASH=1` 斷言 rc=2，並以數十種指令前綴／語法情境（`command -v`、`\command`、`builtin`、`exec`、`type`、`hash`、空指令、只有賦值或重導向、`;;`、`!`、`time`、`coproc`、函式、`case`、`[[ ]]`、陣列賦值…）斷言五支 hook 都不崩潰。hook 內 jq 程式須相容 jq 1.7.1（CI 以 `ci-install-tools.sh` 固定的版本；例：物件值含二元 `+` 要加括號 `{k: (a + b)}`），hooks-test 須在 jq 1.7.1 與系統 jq 下都通過。

## git hooks（`scripts/git-hooks/`，`install.sh` 以符號連結裝到 `.git/hooks`，所有 worktree 與所有程序都生效）
| hook | 擋什麼 |
|---|---|
| pre-commit | ①暫存了 backlog.md 時跑 `backlog-check.sh --staged`（缺 `\|`、KEY=VALUE 行、ANSI、列數驟減）②超過 50MB 或 `target`／`target-*` 建置目錄 ③gitleaks 疑似憑證。誤判：改寫該行內容，不得 `--no-verify` |
| commit-msg | 目前分支 `batch-*` 時：合併 commit 只限 `OMMD_BATCH_MERGE=1`（batch-merge.sh／batch-done.sh）且訊息為 `Merge branch '<分支>' into batch-<id>` 或 `Merge main into batch-<id>…`（手動解衝突後 commit 也擋）；一般 commit 只能改 `docs/test-reports/`、`docs/qa/`、`docs/batches/`、`docs/usage.md`（白名單，`scripts/lib-batch.sh`）。擋不到 cherry-pick／rebase／fast-forward／detached HEAD；`commit -n`、`commit-tree` 由 git-guard 擋；最後一道是 batch-done.sh 開 PR 前的 `batch_history_check`（合併內容＝`git merge-tree` 乾淨合併、來源分支在批次單表格且只合一次） |
| pre-push | 只有 `push-remote.sh`（`OMMD_PUSH_OK=1`）能 push。agent 不得 push；唯一例外是 platform 依批次交接單步驟 3 執行 `push-remote.sh --branch batch-<id> --quiet`（腳本內 gitleaks 後只推批次分支；遠端舊批次分支不是本機祖先時由腳本先刪遠端 `refs/heads/batch-*` 再推，不 force；lifecycle.md §3.4，使用者 2026-12-08 裁決） |
| reference-transaction | `v*`／`deploy-*` tag 不能覆寫或刪除；`v*` 只能由 release.sh／deploy-ommd.sh（`OMMD_RELEASE_TAG=1`）建立 |

**不得把 `env` 輸出、金鑰、token 寫進任何檔案。**

## 禁止指令（原 Git Worktree §7、§8）
moda 工作階段由 PreToolUse hook `scripts/hooks/git-guard.sh` 強制擋下。
- **任何 worktree 禁止**：`git clean`、`git stash`、還原整個目錄（`git checkout -- .`／`git restore <目錄>`）、`git reset --hard`、碰遠端（`git fetch/pull/push`、`origin/…`）、改 main 參照（`branch -f`、`update-ref`）、刪除或覆寫 tag。
  - 腳本例外：batch-merge.sh 在批次 worktree 以 `reset --hard main`＋`clean -fd` 重設；release.sh 管理 release worktree。
- **主 working tree 另禁止**：切分支、rebase、reset、`commit --amend`、`merge`（PM 的 `changelog-*` 分支 `--ff-only` 除外）。
- **develop 與 release worktree**：只允許唯讀指令。
- **中斷或關 tab 前未完成的 worktree**（§8）：§8.3 的「保存半成品」改為保留該分支並 commit WIP，交接單註明分支名供新實例接續。

## 推進器的事後檢查
- 規則 1d：working copy 的 backlog 損壞 → 推 PM 還原（`git restore --source=HEAD -- oh-my-moda/docs/requirements/backlog.md` 後用 Edit 重做）。
- 規則 1c（push 前預檢）：每輪以 `scripts/push-preflight.sh` 檢查未推送範圍（憑證、大檔），有問題寫 `handoff/PREPUSH-<hash>-triage.md`；改寫歷史屬破壞性操作，一律上報使用者。
- 規則 7b：main 出現非批次的程式碼變動 → triage。
- 規則 8／13：主 tree 有程式碼改動或未追蹤檔 → 交 triage／lead。

## 殘餘風險（已知、接受）
- **CI runner 持久化**：mxl self-hosted runner 為持久（非一次性），3 個 runner 共用 runner 帳號 HOME；有缺陷或惡意的批次任務可在 `~/.cargo`／HOME 留下狀態，影響後續 CI 判定。使用者 2026-12-08 裁決暫不改一次性 runner。緩解：fork PR 全部需核准（已生效）、CI 工具固定版本驗 sha256（`scripts/ci-install-tools.sh`）、toolchain proxy 驗證（`scripts/ci-rust-toolchain.sh`）、`GIT_CONFIG_GLOBAL=/dev/null`。
- **hooks 只防出錯的 agent，擋不住惡意 agent。PreToolUse hook 是詞法比對，不是沙盒**（2026-12-08 審查後）：引號拆字（`"git"`、`gi""t`、`g\it`）、`$'…'`、續行、brace／glob 指令名已由 `lib-hook.sh` 正規化後擋下；仍擋不到：
  - 先寫腳本檔再執行（腳本內容不經 hook）；`bash -c "…"`／`sh -c`／`eval`／`source` 引號或檔案內的指令；`env -S "…"` 內的指令（旗標的 `NAME=` 仍會擋）；純資料指令（sed／grep／echo…）參數內的旗標字樣不算設定，GNU sed 的 `e` 指令可執行 shell；
  - 變數或命令替換當指令名（`$X -p`、`$(command -v ommd) -p`、`${v}_OK=1` 組名稱、base64）；
  - 不在包裝清單的間接執行（`find -exec`、`cargo run` 直接跑 ommd、`watch`／`parallel` 以外的排程器）；
  - 受保護路徑（憑證、主 tree 防護檔、pr-approved）：變數組路徑（`d=~/.config; cat $d/gh/hosts.yml`）、整個上層目錄（`cp -r ~/.config x`、`tar ~/.config`）、腳本檔或 python／node 程式內讀寫、`git checkout -- scripts/hooks/…` 等 git 子指令改寫主 tree 檔案都擋不到；Read 工具要在 `~/.claude/settings.json` 的 edit-guard matcher 加上 `Read|NotebookEdit` 才會檢查（目前 matcher 為 `Edit|Write|MultiEdit`，設定檔由使用者決定）；
  - hook 檔、`lib-hook.sh` 與 `.git/hooks` 和 agent 同一個 UID，可被直接改寫（edit-guard 只擋 Edit／Write 部分路徑，shell 寫檔擋不全）；`OMMD_PUSH_OK` 等旗標本質是環境變數閘門，任何能執行任意程式的程序都能設定；
  - 「只在沙盒」無法由 hook 判斷。
  根本解是 agent 以不同 UID 執行、且該 UID 沒有 gh 憑證與 repo hooks 的寫入權（需使用者決定，未實作）。現行最後防線：pre-push／reference-transaction／commit-msg git hooks、batch-done.sh 的 `batch_history_check`、GitHub 端分支保護與事後稽核（推進器規則 1c、7b）。
