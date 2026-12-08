# 防護（hooks）

本檔為防護規則正本（原 AGENTS.md Git Worktree §6「git 端防護」「push 前預檢」、Git Worktree §7 禁止指令、§8 中斷時保存 WIP）。

被擋時：**讀擋下的理由照做，不要換寫法繞過**（繞過會被當成違規處理）。誤擋時寫 `handoff/` 交 coordinator 修 hook 的根因。擋下紀錄在 `docs/coordination/unexecuted-cmd.log`。

## Claude／moda hooks（`~/.claude/settings.json`，腳本在 `scripts/hooks/`）
只在 moda（`ANTHROPIC_BASE_URL=127.0.0.1:4000`）與 ommd-moda（`OMMD_BASE_URL`）工作階段生效；coordinator 不受限。

| hook | 時機 | 擋什麼 | 正確做法 |
|---|---|---|---|
| git-guard.sh | Bash 前 | clean／stash／reset --hard／整目錄還原／fetch・pull・push・origin/／branch -f・update-ref／刪改 tag／主 tree 切分支・rebase・amend・merge（PM `changelog-*` ff-only 除外）／從 develop 開分支／寫 release・develop worktree／自行建立 `*-backport-v*` 分支（只能 `backport-register.sh`）／main 非批次合入／設定 OMMD_RELEASE_TAG・OMMD_PUSH_OK・OMMD_RELEASE_PUSH・hooksPath・--no-verify／agent 直接 `gh pr merge・create・close・edit・review` 或 `gh api` 寫入；review tab（`OMMD_AGENT_ROLE=review`，本身沒有 Bash）只放行唯讀 git、不得執行 gh | 在自己的 worktree 工作；需要的動作交給對應腳本或角色 |
| edit-guard.sh | Edit/Write 前 | 改主 tree 的程式碼（`oh-my-moda/crates`、`Cargo.*`）；Edit 的 old_string 不在檔案中；非 PM 改 changelog；非 PM 改出版計畫 `docs/releases/next.md`；寫 `~/.local/state/oh-my-moda/release/`（hold、manifest、backport 登記）；review tab 寫開工紀錄那個 PR 的 review 單以外的檔案；非 review 角色寫 `handoff/PR-<n>-review.md` | 用 worktree 絕對路徑；先 Read 再逐字複製 |
| path-typo-guard.sh | Edit/Write/Bash 前 | 拼錯的目錄（oh-my-odda…）、放錯層（`oh-my-moda/handoff/`、`oh-my-moda/docs/coordination/`、根目錄 `docs/requirements/`）、`oh-my-moda/main.rs`、**用 sed／重導向／tee／cp／python 寫 backlog.md**、以 shell 寫 `docs/releases/next.md`（只能 `release-plan.sh`）或 `~/.local/state/oh-my-moda/release/`、非 review 角色以 shell 寫入／複製／刪除 `handoff/PR-<n>-review.md` | 交接單寫根目錄 `handoff/`；backlog 用 Read＋Edit |
| herdr-prompt-guard.sh | Bash 前 | prompt 自己、交接單相對路徑或不存在、送 coordinator 非三種標頭、在 swe-ommd 左 pane 啟動 moda／claude／codex、開非 `swe-<數字>` 命名的 swe tab 或 swe 已達上限 3 時開 tab | 絕對路徑＋先 `ls`；只送允許的標頭；swe 用 `next_n swe` 取號、達上限排隊 |
| ommd-run-guard.sh | Bash 前 | 執行 ommd 沒有 timeout、沒限制輸出量、背景執行 | `timeout 60 ommd -p "…" 2>&1 \| head -200`，只在沙盒 |
| unexecuted-cmd-guard.sh | Stop | 回覆列出指令卻沒用 Bash tool 執行 | 真的執行並貼輸出 |

## git hooks（`scripts/git-hooks/`，`install.sh` 以符號連結裝到 `.git/hooks`，所有 worktree 與所有程序都生效）
| hook | 擋什麼 |
|---|---|
| pre-commit | ①暫存了 backlog.md 時跑 `backlog-check.sh --staged`（缺 `\|`、KEY=VALUE 行、ANSI、列數驟減）②超過 50MB 或 `target`／`target-*` 建置目錄 ③gitleaks 疑似憑證。誤判：改寫該行內容，不得 `--no-verify` |
| commit-msg | 目前分支 `batch-*` 時：合併 commit 只限 `OMMD_BATCH_MERGE=1`（batch-merge.sh／batch-done.sh）且訊息為 `Merge branch '<分支>' into batch-<id>` 或 `Merge main into batch-<id>…`（手動解衝突後 commit 也擋）；一般 commit 只能改 `docs/test-reports/`、`docs/qa/`、`docs/batches/`、`docs/usage.md`（白名單，`scripts/lib-batch.sh`）。擋不到 cherry-pick／rebase／fast-forward／detached HEAD；`commit -n`、`commit-tree` 由 git-guard 擋；最後一道是 batch-done.sh 開 PR 前的 `batch_history_check`（合併內容＝`git merge-tree` 乾淨合併、來源分支在批次單表格且只合一次） |
| pre-push | 只有 `push-remote.sh`（`OMMD_PUSH_OK=1`）能 push。agent 不得 push；唯一例外是 platform 依批次交接單步驟 3 執行 `push-remote.sh --branch batch-<id> --quiet`（腳本內 gitleaks 後只推批次分支；遠端舊批次分支不是本機祖先時由腳本先刪遠端 `refs/heads/batch-*` 再推，不 force；lifecycle.md §3.4，使用者 2026-12-08 裁決）。release.sh（推進器背景執行，非 agent）出 rc 時以 `OMMD_RELEASE_PUSH=1 push-remote.sh --branch release/vX.Y.Z\|hotfix/vX.Y.Z --quiet` 推出版分支跑 CI（同樣 gitleaks、非祖先先刪再推、不 force；release.md「候選版」第 3 點，使用者 2026-12-08 裁決「出版 rc 的 build/test 改到 runner 跑」與「release／hotfix 分支先刪遠端再推」）；push-remote.sh 收到出版分支但沒有 `OMMD_RELEASE_PUSH=1` 即拒絕，agent 不得自行推出版分支 |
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
- **CI runner 持久化**：mxl self-hosted runner 為持久（非一次性），3 個 runner 共用 runner 帳號 HOME；有缺陷或惡意的批次任務可在 `~/.cargo`／HOME 留下狀態，影響後續 CI 判定。使用者 2026-12-08 裁決暫不改一次性 runner。緩解：fork PR 全部需核准（已生效）、CI 工具固定版本驗 sha256（`scripts/ci-install-tools.sh`）、toolchain proxy 驗證（`scripts/ci-rust-toolchain.sh`）、`GIT_CONFIG_GLOBAL=/dev/null`；出版分支（`release/*`、`hotfix/*`）的 build-test 用每次全新的 `$RUNNER_TEMP/target`，不用持久 target（coordinator 審查 M1）；release.sh 對 CI FAIL 以本機 cargo 最終判定（H2）。
- **部署執行檔的建置環境**（審查第二輪，2026-12-08）：部署用的 ommd 只能來自 GitHub-hosted 一次性 runner（`ubuntu-latest`）上的 `release-bin` job，該 job 以 `actions/attest-build-provenance` 簽 build provenance；deploy-ommd.sh 以 `gh attestation verify … --signer-workflow …/ci.yml --source-digest <commit> --source-ref refs/heads/<分支> --deny-self-hosted-runners` 驗證，不過就本機建置。mxl 持久 runner 的產物（例：build-test 的 `ommd-bin` debug artifact）不得用於部署——上一條的持久化風險只影響 CI 判定，不得延伸到部署的執行檔。`.github/` 列入出版受保護路徑（`SENSITIVE_RE`），backport 改 workflow 須 `--allow-sensitive`。
