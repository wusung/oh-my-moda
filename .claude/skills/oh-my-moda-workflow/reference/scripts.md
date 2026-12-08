# 腳本目錄（`/home/ubuntu/Workspace/oh-my-moda/scripts/`）

判讀一律看**最後一行**。

## 唯讀查詢（任何角色可跑）
| 腳本 | 用途 | 最後一行 |
|---|---|---|
| release-status.sh | 正式版條件逐項現況、本版任務狀態、阻斷單 | `STATUS READY v… \| WAIT <n> \| NONE <說明>` |
| backlog-check.sh [檔\|--staged] | backlog 完整性 | `BACKLOG OK <列數> \| FAIL <原因>` |
| push-preflight.sh | 未推送範圍憑證／大檔（失敗會開 triage 單） | `PREPUSH OK\|FAIL\|SKIP …` |
| deploy-ommd.sh --status | 目前部署 | — |
| release.sh --dry-check | 出版預檢（不出版） | `RELEASE SKIP <原因> \| RELEASE WOULD-RUN <說明>` |
| ci-result.sh (--pr <n> \| --sha <commit\|分支>) [--timeout <秒>] [--baseline <commit>\|main] [--require <job,…>] [--download-bin <dir>] | GitHub Actions `ci` workflow 結果（只讀：gh auth／repo view／pr view／api GET／run view／run download）。只認本 repo 的 run（`--pr`：pull_request、head 分支＝PR 分支，fork PR → ERROR；`--sha 分支`：優先 push 且 head 分支相符）；任一 run 可判定即判定，queued 超過 `CI_STALE`（1800 秒）標 STALE 略過；等待上限 `--timeout`（預設 5400、`0`＝不等，每 `CI_POLL` 60 秒查）；gh 連續失敗 3 次才 ERROR。判定看 `build-test` job 的 `cargo build`／`cargo test` 步驟（步驟名不可覆寫）與 `--require`（預設 `scripts-e2e,lint`，failure 才算，skipped 不算）。失敗測試鍵 `<執行檔>::<測試>`（doctest `<crate>-doc::<名稱>`），白名單外記 `<invalid>`；執行檔被中止（區塊無 `test result:`，或 `N targets failed` 多於可歸因目標）→ abort。`--baseline <c>`＝main push run 中 headSha 為 `<c>` 祖先或本身的最新一個（未完成就等）。`--download-bin` 下載 `ommd-bin` artifact。資訊行 `RUN`／`SKIPRUN`／`JOB`／`FAILED`／`ABORT`／`BASE`／`BASEFAIL`／`FIXED`／`BIN OK <路徑>\|BIN FAIL <原因>`。exit：PASS／NOREGRESS 0、FAIL／NEWFAIL 1、PENDING 2、ERROR 3。離線測試 `tests/ci-result-test.sh` | `CI PASS <run> \| CI FAIL <run> build <說明> \| CI FAIL <run> abort=<目標,…> \| CI FAIL <run> job=<job,…> \| CI FAIL <run> tests=<n> <鍵,…> \| CI PENDING <原因> \| CI ERROR <原因>`；加 `--baseline`：`CI NOREGRESS run=<run> base=<run> known=<n> \| CI NEWFAIL <n> <鍵,…> run=<run> base=<run>` |

## 角色專用
| 腳本 | 誰 | 用途 | 最後一行 |
|---|---|---|---|
| lib-release.sh | release.sh、release-plan.sh、release-status.sh、regress-acceptance.sh、pump.sh、backport-register.sh source；lib-roles.sh `is_deployed` 在子 shell 載入 | 計畫欄位解析（設 `PLAN_TEXT` 時讀它，release.sh 放 main 上的計畫）、版號比較、task_status、部署紀錄驗證 stamp_ok、批次合併 `batch_merges`／`task_merges_of`、合併清單 `tag_manifest`／`tag_merges <tag>`／`contains <main 合併> <tag>`／`task_in_tag <TaskID> <tag> [all]`、`release_cut`（含切點紀錄）、切點紀錄 `cut_record`／`cut_check`／`cut_invalid`／`cut_main`／`cut_tasks`／`cut_manifest`（以 replay 重算）／`cut_versions`／`open_line_tasks`／`write_cut`（只 release.sh 寫，原子換入）／`known_versions`、backport 登記 `bp_entry`；狀態目錄 `~/.local/state/oh-my-moda/release/`（hold、hotfix-lines、manifest/、cut/、backports） | — |
| release-plan.sh <X.Y.0\|-> [排除…] \| --hotfix v<正式版> [TaskID…] \| --abandon [-]X.Y.Z \| --skip [<合併 sha…>] \| --include [<TaskID>[@X.Y.Z] \| <合併 sha>@X.Y.Z …] \| --clear | PM（唯一能改計畫的途徑） | 寫並 commit `docs/releases/next.md`（其他欄位保留）；`--skip` 的 sha 不是批次合併時印「（注意：…）」警告 | `PLAN OK <摘要> <commit> \| PLAN FAIL <原因>` |
| backport-register.sh <TaskID\|合併 sha> <X.Y.Z> \| --seal <分支> [--allow-sensitive] | lead／triage（RELEASE-fail 單指示） | 建 `<TaskID>-backport-v<X.Y.Z>` 分支＋worktree 並登記；swe commit 後封存（記 head） | `BACKPORT OK <分支> <基底 tag\|head12> \| BACKPORT FAIL <原因>` |
| batch-merge.sh <id> [--exclude <TaskID…>] \| <id> --empty | platform 批次步驟 1、2、5 | 依批次單表格（修正分支先）建／重設批次 worktree、merge-guard、標準訊息合併；只認第一個 `| Task ID |` 表格；Task ID／分支／合併單路徑須相符；同一分支或 Task ID 只合一次；衝突或 guard FAIL 自動 merge --abort＋寫／追加 verify-fail；已在 main → SKIP；非衝突的合併錯誤 → 停止交 triage；已開 PR 拒絕重建；`--empty` 記下基準 main，合併時 main 變了印 WARN。`MERGED\|FAIL\|SKIP …`，最後一行 `BATCH-MERGE OK <id> merged=… failed=… skipped=…` 或 `BATCH-MERGE FAIL <原因>` |
| merge-guard.sh <分支> | platform | 合併前檢查（未編譯 .rs、crates 無改動、大量刪除） | `GUARD PASS\|FAIL <分支> …` |
| batch-done.sh <id> | platform、推進器規則 10b（review 通過後背景執行） | 批次開 GitHub PR，review 通過才合入 main（pr-merge.sh，merge commit；等 review 回 WAIT）→ 本機 main ff → 背景出版（`BATCH_DONE_SYNC=1` 同步）；同一批次 flock 序列化；已合入後重跑回報 PASS（已合入） | `BATCH-DONE PASS <hash>（PR #n；…）\|FAIL\|WAIT …` |
| pr-merge.sh [--check\|--status] batch-<id> | batch-done.sh（一般）、推進器規則 10b（--check）、batch-done.sh 已合入判斷（--status） | 只認 head 屬於本機批次的 PR（`pr_pick`）；過期 OPEN PR 留言關閉、過期 MERGED → 持續性 FAIL；一般模式：遠端批次分支不屬於本機批次先刪、推 main＋批次分支、開 PR、review 通過合併；--check：不推不開不合併，只做冪等整理（關過期 PR、套用 review FAIL：label、結構化留言、verify-fail）；--status：完全唯讀。使用者退回優先 → PM 裁決單；review FAIL 清單無法解析 → PM 裁決單。失敗標持續性／暫時性，暫時性連續 3 次寫 `BATCH-<id>-pr-fail-triage.md` | `PR MERGED #<n> <commit> \| PR APPROVED #<n> \| PR WAIT #<n> <url> <head> \| PR REJECTED #<n> <原因> <PR-<n>-review.md\|PR-<n>-review-fail-pm.md> \| PR NONE \| PR FAIL <原因>（持續性…\|暫時性…）` |
| review-start.sh <batch id> <PR 編號> <PR head> | 推進器規則 10b | 先寫開工紀錄 `docs/coordination/.review-started`，產生審查資料 `docs/coordination/.review/PR-<n>/`（files.txt、checks.md、各任務完整 diff）與 `handoff/PR-<n>-review.md`，以該目錄為 cwd 開 `review` tab（`env OMMD_AGENT_ROLE=review moda --setting-sources user --disallowedTools Bash,…`）並派工；單一實例、不佔 swe 名額 | `REVIEW STARTED <pane> PR #<n> \| REVIEW SKIP <原因>` |
| batch-abandon.sh <id> [--reason "<原因>"] \| <id> --cleanup-only | 推進器規則 10b（review agent 逐任務退回時直接呼叫；使用者退回時等 PM 裁決單有 `**裁決完成：**`）；triage（逾時／卡住）；巡邏（`--cleanup-only`） | 關 PR、刪批次分支／worktree、寫並 commit `docs/batches/<id>.md`；任務分支保留。冪等：「已合入」以 main 歷史的批次合併判斷；報告已在 main 只清殘留（PR 仍開著不清）；遠端批次分支（跑 CI 或開 PR 時推上）在沒有開著的 PR 時刪除，`--cleanup-only` 亦同。與 batch-merge／batch-done 共用鎖 `.batch-<id>.lock` | `BATCH-ABANDON OK <id> \| SKIP <id> … \| FAIL <原因>` |
| deploy-ommd.sh <TaskID> \| --rollback | platform（手動重試） | 建置安裝 ommd；`DEPLOY_REF`（main 或 40 位 hash）、`SEMVER_SET`、`DEPLOY_LINE=X.Y.Z`（並行槽 `~/.local/state/oh-my-moda/lines/vX.Y.Z/`，不支援 --rollback） | `DEPLOY PASS <hash> \| DEPLOY FAIL <原因>` |
| swe-ommd-start.sh <worktree> <user\|auto> | lead | swe-ommd 開 tab／換任務 | — |
| qa-start.sh [程序單] | lead／推進器 | 開 qa tab | — |
| boot-sandbox.sh | qa | 建獨立沙盒（並清理舊沙盒） | — |
| sccache-install.sh [目錄] | coordinator（一次性安裝） | 下載固定版本 sccache（官方 release x86_64 musl 靜態檔，封包與執行檔 sha256 寫死）裝到 `${1:-~/.local/bin}/sccache`；已存在且 sha256 相符就略過 | `SCCACHE OK <版本> <路徑> \| SCCACHE FAIL <原因>` |
| wt-cleanup.sh [--apply] | coordinator（先 dry-run 審查再 `--apply`） | 依 lifecycle.md §7 分類 `oh-my-moda-wt/*`：每個一行 `<類別> <路徑> <分支> <大小> <理由>`（ACTIVE／MERGED／STALE／ORPHAN／KEEP）；預設唯讀，`--apply` 才 `git worktree remove`（不加 --force）＋`branch -d`、刪 STALE 的 `oh-my-moda/target`、`git worktree prune`；herdr／gh 查詢失敗時拒絕 `--apply`。離線測試 `tests/wt-cleanup-test.sh` | `WT-CLEANUP DRY\|DONE merged=<n> stale=<n> active=<n> orphan=<n> freed=<GB>GB \| WT-CLEANUP FAIL <原因>` |

## 只由自動化呼叫（不要手動跑）
| 腳本 | 呼叫者 | 最後一行 |
|---|---|---|
| release.sh [--dry-check \| --lines \| --plan-picks [X.Y.Z] \| --promote-check \| --promote [--now]] | batch-done.sh、推進器規則 1／1b；`--lines`／`--plan-picks`／`--promote-check` 唯讀（release-status.sh、dashboard；`--plan-picks` 供 triage／lead 預覽下一個 rc 會 cherry-pick／revert 哪些合併） | 每條線一行，最後一行總結 `RELEASE PASS <rc…> \| FAIL <rc…> \| SKIP <原因> \| WOULD-RUN <rc…> main <hash>`。`--lines`：`LINE <版號> mainline last=<rc\|-> slot=primary\|side deployed=primary\|side\|no tasks=<id,…> prior=<n> deferred=<id,…> base=<rc tag\|cut/v<版號>> cut=<hash7> picks=<n> reverts=<n> rc1=ok\|pending`（凍結但 rc.1 尚未成功：`last=-`、`slot=pending`、`base=cut/v<版號>`、`rc1=pending`；slot＝primary 只有一條：最新一條已出 rc 的主線）；開放線 `LINE <版號> open last=- … base=main cut=<main> picks=0 reverts=<n>`；hotfix `LINE <版號> hotfix last=<rc\|-> slot=side deployed=side\|no tasks=<id,…> prior=0 deferred= base=v<正式版>\|- cut=<hash7>\|- picks=<n>\|- reverts=0`（計畫有 Hotfix 行、尚未出 rc 的也列）；最後 `LINES pending=… open=v… hotfix=… lastfinal=… abandoned=…`。`--plan-picks`：首行 `PLAN-SOURCE <計畫來源>`（不合格的 sha 另列 `⚠ 計畫 sha 不合格…`）；每條待正式線 `PLAN-PICKS v<下一個 rc> 基底=… 切點=…`（凍結線 rc.1 未成功：`基底=cut/v<版號>@<切點7> 切點=main@<切點7>（切點紀錄…）`）＋明細 `REVERT <c7> <標籤>｜<原因>｜<主旨>`／`PICK <c7> <標籤>｜<主旨>`／`MERGE <分支>@<head7> <鍵>｜backport，取代 <c7…>`／`SKIP <c7> <標籤>｜<原因>｜<主旨>`／`BACKPORT-REJECT <原因>`＋總結 `PLAN-PICKS v<版號> picks=<n> reverts=<n> skipped=<n>`；開放線總結 `PLAN-PICKS v<版號> picks=0 reverts=<n> skipped=0（開放線 rc.1 從 main 切；計畫略過不適用）`；hotfix 線 `PLAN-PICKS v<下一個 rc> hotfix 基底=v<正式版>@…`＋明細＋`PLAN-PICKS v<版號> picks=<n> reverts=0 skipped=<n>`，計畫不合格的 hotfix 行 `PLAN-PICKS hotfix SKIP <原因>`；`PCHECK <版號> <kind> OK\|WAIT\|SKIP …`；`PROMOTE PASS\|WAIT\|SKIP\|FAIL` |
| regress-acceptance.sh | 推進器規則 6b（`REGRESS_STAMP=<並行槽 deployed.json>` 回歸較舊線／hotfix；紀錄須通過 stamp_ok 驗證） | `REGRESS PASS <hash> \| FAIL <hash> <n> \| SKIP`；rc 部署以該 tag 的合併清單判斷，不含的任務（含計畫排除、分支上已 revert）記「不在此版」 |
| push-remote.sh [--branch batch-<id> [--quiet]] | release.sh、pr-merge.sh；`--branch … --quiet` 另由 platform 批次步驟 3 在每次合併／重建後呼叫（跑 CI，lifecycle.md §3.4；`--quiet` 失敗不通知 triage，gitleaks 發現除外）。`--branch` 只接受 `batch-<YYYYMMDD-HHMM>`；遠端分支不是本機祖先時先 `gh api DELETE` 刪遠端再一般推送，不 force。沙盒測試 `tests/push-remote-branch-test.sh` | `PUSH OK\|SKIP\|FAIL …` |
| cargo-limit.sh（裝為 `~/.local/bin/cargo`） | 所有 cargo 呼叫（agent、release.sh、deploy、批次） | 編譯類子命令先取名額（同時最多 2 個，`CARGO_LIMIT`），滿了 stderr 印「排隊等待名額」後等待；git-guard 擋直接呼叫 `~/.cargo/bin/cargo`。cargo 以子程序執行（鎖 fd 不傳給子孫，TERM／INT／HUP 轉送，結束碼透傳）。取得名額後若 `RUSTC_WRAPPER` 未設且 `${SCCACHE_BIN:-~/.local/bin/sccache}` 可執行，設 `RUSTC_WRAPPER`＝sccache、`SCCACHE_DIR`（預設 `~/.cache/sccache`）、`SCCACHE_CACHE_SIZE`（預設 30G）；沒有 sccache 行為不變，`RUSTC_WRAPPER=`（空字串）停用。離線測試 `tests/cargo-limit-test.sh` |
| swe-fix-start.sh／swe-redo-start.sh | 推進器規則 10／3 | — |
| swe-ommd-reload.sh／swe-ommd-ensure.sh | deploy／推進器 12、12b | — |
| done-audit.sh | patrol（每 24 小時） | — |
| coordinator-watch.sh（啟動 watch-files、event-watch、quota-watch、ommd-agent-report；patrol、pump 由其呼叫） | watchdog tab | — |

## CI（`.github/workflows/ci.yml`，self-hosted mxl runner；Windows 編譯檢查用 x1 runner）
觸發：push `main`／`batch-*`、pull_request（base main）、workflow_dispatch、每日排程（02:00，只跑 runner-check、lint、deps）。fork PR 只在 runner-check 擋，其他 job 都 needs 它。workflow 設 `GIT_CONFIG_GLOBAL=/dev/null`；cargo 的 target 放 `~/.cache/ommd-ci/target-{build,clippy}-<runner>`（持久，`CARGO_INCREMENTAL=0`）。`windows-build` job（x1：`[self-hosted, Windows, X64, x1]`，使用者 2026-12-08）只跑 `cargo build --workspace`、不跑測試，不在 ci-result.sh `--require` 預設清單（不擋批次）；rustup 需在 x1 以 runner 服務帳號預先安裝。自訂 runner 標籤登記在 `.github/actionlint.yaml`。

| 腳本／job | 用途 | 最後一行 |
|---|---|---|
| ci-install-tools.sh <jq\|shellcheck\|gitleaks\|cargo-audit\|cargo-deny…> | 固定版本官方靜態檔安裝到 `${CI_TOOLS_DIR:-~/.cache/ommd-ci/tools}/<tool>-<版本>/`（不重用 PATH 上的同名工具、不用 sudo）；驗封包與執行檔 sha256，已存在時重驗；設了 `GITHUB_PATH` 時加進 PATH 最前 | `TOOLS OK <tool=路徑…> \| TOOLS FAIL <原因>` |
| ci-rust-toolchain.sh | 不自動安裝 rustup（沒有就 FAIL，需在 runner 主機手動裝）；驗證 `~/.cargo/bin/{cargo,rustc}` 是 rustup proxy、`rustup which cargo` 在 toolchains 目錄；依 `oh-my-moda/rust-toolchain.toml` `rustup toolchain install`（含 rustfmt、clippy） | `TOOLCHAIN OK <rustc 版本> \| TOOLCHAIN FAIL <原因>` |
| ci-diff-base.sh（env `EVENT`／`REF`／`BEFORE`） | 比較基準：workflow_dispatch／schedule → 空（全部）；push main → before；其他（push batch-*、PR）→ `merge-base HEAD origin/main` | 40 位 hash 或空 |
| tests/ci-result-test.sh | ci-result.sh 離線測試（假 gh＋拋棄式 repo：PASS、同名跨執行檔、基準祖先／等待、abort、doctest、STALE、fork run、注入名稱、job=、build、無 run、cancelled、fork PR、gh 連續失敗、download-bin） | `E2E PASS <n> \| E2E FAIL <失敗>/<總>` |
| tests/release-e2e.sh | 出版腳本 e2e（release.sh／release-plan.sh／deploy-ommd.sh／regress…）：mktemp 沙盒（假 repo、假 HOME、`tests/fake-bin/` 的假 cargo／herdr／rg），被測腳本複製後改指向假 repo；結束比對真 repo／真 HOME 未被觸碰（SAFE）。`SRC=<repo>` 覆寫被測版本，`E2E_KEEP=1` 保留沙盒 | `E2E PASS <n> \| E2E FAIL <失敗>/<總>`；相依缺少 ABORT exit 2 |
| tests/release-golive-e2e.sh [--monitor] | 出版上線流程 e2e；預設只跑沙盒段（CI 只跑這段）；`--monitor` 對真系統唯讀檢查，只在本機手動用 | 同上 |
| tests/push-remote-branch-test.sh | push-remote.sh `--branch` 沙盒測試（假 repo＋本機 bare repo 當 origin＋假 gh／gitleaks／herdr）：遠端無分支 → 推；遠端是祖先 → 直接推不刪；非祖先（重建）→ 先刪再推、不 force；非 `batch-*`（含 main）→ 拒絕；`--quiet` 不通知 triage；刪除失敗 → FAIL 且遠端不變 | `E2E PASS <n> \| E2E FAIL <失敗>/<總>` |
| tests/hooks-test.sh | `scripts/hooks/` 全部 hook（edit-guard、git-guard、herdr-prompt-guard、ommd-run-guard、path-typo-guard、unexecuted-cmd-guard）以假 hook JSON（stdin）逐一斷言 allow／deny；hook 複製到暫存假 repo 執行，不寫真 repo 的 log | `E2E PASS <n> \| E2E FAIL <失敗>/<總>` |
| tests/smoke-test.sh | 流程腳本煙霧測試：假 repo／假 HOME 跑 dashboard-data.sh（JSON 可解析、關鍵欄位）；patrol.sh／pump.sh 沒有 dry 模式 → `bash -n`＋lib-roles／lib-batch／lib-release 函式單測（假 herdr 只記錄）；SAFE 比對。`SMOKE_SRC_IGNORE=<PCRE>` 可多排除 SRC status 路徑 | 同上 |
| tests/doc-refs-test.sh | 文件交叉引用：AGENTS.md 索引表的 reference 檔存在、引用的 `reference/<x>.md` 存在、「原 §N／原 <章名>」可對到索引表、腳本註解中的 `scripts/<name>.sh` 存在；斷鏈印 `BROKEN <類型> <檔>:<行> <引用>` | 同上 |
| tests/lib-e2e.sh、tests/fake-bin/{cargo,herdr,rg} | 兩支出版 e2e 的共用函式庫（相依檢查、mktemp 沙盒與清理、斷言、SAFE 比對、最後一行輸出）與假工具實體檔（納入 lint） | — |
| job `build-test` | `cargo build --workspace`、`cargo test --workspace --no-fail-fast`；build 成功就上傳 `ommd-bin` artifact（保留 3 天，`ci-result.sh --download-bin` 取用）；排程不跑 | — |
| job `scripts-e2e` | ci-result-test、push-remote-branch-test、hooks-test、smoke-test、release-e2e、release-golive-e2e 沙盒段；只在 `scripts/`、`.github/workflows/`、`.claude/skills/` 相對 ci-diff-base.sh 基準有變動時跑（workflow_dispatch 一律跑）；失敗時印 FAIL 細節並上傳 log | — |
| job `lint` | 檔案＝`git ls-files '*.sh'`＋`scripts/git-hooks/*`＋`scripts/tests/fake-bin/*`。阻擋：`bash -n`、shellcheck error（`-S warning -f gcc` 跑一次，error 計數阻擋）、gitleaks（push／PR 掃 ci-diff-base.sh 基準以來的增量，排程／手動掃全歷史；`--redact`，只印規則／檔案／行／commit）、`cargo clippy --workspace`（exit≠0，即 error 等級；warning 不擋）、`tests/doc-refs-test.sh`（文件交叉引用）。不阻擋（數量列在 job 摘要）：shellcheck warning、`cargo fmt --check`（整批格式化後再改阻擋） | — |
| job `deps` | 依賴稽核：每日排程、手動，或 `Cargo.toml`／`Cargo.lock` 相對 ci-diff-base.sh 基準有變動時跑。`cargo generate-lockfile`（Cargo.lock 被 gitignore）後：`cargo-audit audit`、`cargo-deny check advisories`（不阻擋，結果列在摘要）；`cargo-deny check licenses bans`（阻擋；設定 `oh-my-moda/deny.toml`：MIT 相容授權白名單，工作區 crate 以 clarify 標 MIT） | — |

## 已退役
`integrate.sh`（印 SKIP）、`deploy-omd.sh`（舊名）、develop 分支流程、`deploy-*` tag。
