# 防護（hooks）

本檔為防護規則正本（原 AGENTS.md Git Worktree §6「git 端防護」「push 前預檢」、Git Worktree §7 禁止指令、§8 中斷時保存 WIP）。

被擋時：**讀擋下的理由照做，不要換寫法繞過**（繞過會被當成違規處理）。誤擋時寫 `handoff/` 交 coordinator 修 hook 的根因。擋下紀錄在 `docs/coordination/unexecuted-cmd.log`（每次擋下一行，含 git-guard 的 gh／cargo／backport／出版旗標）。

## Claude／moda hooks（`~/.claude/settings.json`，腳本在 `scripts/hooks/`）
只在 moda（`ANTHROPIC_BASE_URL=127.0.0.1:4000`）與 ommd-moda（`OMMD_BASE_URL`）工作階段生效；coordinator 不受限。

| hook | 時機 | 擋什麼 | 正確做法 |
|---|---|---|---|
| git-guard.sh | Bash 前 | clean／stash／reset --hard／整目錄還原／fetch・pull・push・origin/／branch -f・update-ref／刪改 tag／主 tree 切分支・rebase・amend・merge（PM `changelog-*` ff-only 除外）／從 develop 開分支／寫 release・develop worktree／自行建立 `*-backport-v*` 分支（只能 `backport-register.sh`）／main 非批次合入／設定或匯出出版旗標 OMMD_RELEASE_TAG・OMMD_PUSH_OK・OMMD_BATCH_MERGE・RELEASE_WRITER（`NAME=`、`env`、`export`／`declare`／`read`／`printf -v` 等，不論指令是否含 git；只搜尋名稱不擋）・以 GIT_CONFIG_COUNT／KEY_n／VALUE_n／PARAMETERS 注入設定・hooksPath・--no-verify／agent 直接 `gh pr merge・create・close・edit・review` 或 `gh api` 寫入；review tab（`OMMD_AGENT_ROLE=review`，本身沒有 Bash）只放行唯讀 git、不得執行 gh | 在自己的 worktree 工作；需要的動作交給對應腳本或角色 |
| edit-guard.sh | Edit/Write 前 | 改主 tree 的程式碼（`oh-my-moda/crates`、`Cargo.*`）；Edit 的 old_string 不在檔案中；非 PM 改 changelog；非 PM 改出版計畫 `docs/releases/next.md`；寫 `~/.local/state/oh-my-moda/release/`（hold、manifest、backport 登記）；review tab 寫開工紀錄那個 PR 的 review 單以外的檔案；非 review 角色寫 `handoff/PR-<n>-review.md` | 用 worktree 絕對路徑；先 Read 再逐字複製 |
| path-typo-guard.sh | Edit/Write/Bash 前 | 拼錯的目錄（oh-my-odda…）、放錯層（`oh-my-moda/handoff/`、`oh-my-moda/docs/coordination/`、根目錄 `docs/requirements/`）、`oh-my-moda/main.rs`、**用 sed／重導向／tee／cp／python 寫 backlog.md**、以 shell 寫 `docs/releases/next.md`（只能 `release-plan.sh`）或 `~/.local/state/oh-my-moda/release/`、非 review 角色以 shell 寫入／複製／刪除 `handoff/PR-<n>-review.md` | 交接單寫根目錄 `handoff/`；backlog 用 Read＋Edit |
| herdr-prompt-guard.sh | Bash 前 | prompt 自己、交接單相對路徑或不存在、送 coordinator 非三種標頭、在 swe-ommd 左 pane 啟動 moda／claude／codex、開非 `swe-<數字>` 命名的 swe tab 或 swe 已達上限 3 時開 tab | 絕對路徑＋先 `ls`；只送允許的標頭；swe 用 `next_n swe` 取號、達上限排隊 |
| ommd-run-guard.sh | Bash 前 | 執行 ommd 沒有 timeout（每個 ommd 呼叫各自要被同一個簡單指令中的 `timeout [選項] <時長>` 直接包住，可夾 env／nice 等包裝；時長 >0 且 ≤600 秒；複合指令逐段判斷）、沒限制輸出量、背景執行（run_in_background、shell `&`、nohup／setsid／disown／coproc） | `timeout 60 ommd -p "…" 2>&1 \| head -200`，只在沙盒、前景 |
| unexecuted-cmd-guard.sh | Stop | 回覆列出指令卻沒用 Bash tool 執行 | 真的執行並貼輸出 |

hook 自身失效（2026-12-08）：Bash／Edit／Write 前的五支 hook 在 jq 缺少、損壞或輸入非 JSON 時 **fail-closed**（exit 2 擋下，stderr 說明「jq 無法解析 hook 輸入」）；Stop hook（unexecuted-cmd-guard）是提醒性防護，jq 編譯／執行失敗時 **fail-open 但可見**：stderr 印「jq 失敗」、擋下紀錄寫一行 `HOOKERR unexecuted-cmd-guard …`、exit 1（不阻擋，避免 agent 每輪被擋卻無法自修）；transcript 寫到一半的行逐行略過，不算失敗。hook 內 jq 程式須相容 jq 1.7.1（CI 以 `ci-install-tools.sh` 固定的版本；例：物件值含二元 `+` 要加括號 `{k: (a + b)}`），hooks-test 須在 jq 1.7.1 與系統 jq 下都通過。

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
- **PreToolUse hook 是字面比對，不是沙盒**（2026-12-08 修正 git-guard 旗標前置檢查、ommd-run-guard 逐段 timeout／背景後仍存在）：以變數間接或字串拼接組名稱（`v=OMMD_PUSH; export ${v}_OK=1`、`eval`、base64）、寫一支腳本檔再執行（腳本內容不經 hook）、`bash -c "…"`／`sh -c` 引號內的 ommd、`$(command -v ommd)` 或變數當指令名、`cargo run` 直接跑 ommd、`find -exec ommd` 等不在包裝清單（env／nice／xargs／sudo…）的間接執行都擋不到；`OMMD_PUSH_OK` 等旗標本質上是環境變數閘門，任何能執行任意程式的程序都能設定。「只在沙盒」無法由 hook 判斷。最後防線是 pre-push／reference-transaction／commit-msg git hooks、batch-done.sh 的 `batch_history_check`、GitHub 端分支保護與事後稽核（推進器規則 1c、7b）。
