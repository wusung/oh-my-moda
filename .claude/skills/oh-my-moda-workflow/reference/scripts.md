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
| batch-abandon.sh <id> [--reason "<原因>"] \| <id> --cleanup-only | 推進器規則 10b（review agent 逐任務退回時直接呼叫；使用者退回時等 PM 裁決單有 `**裁決完成：**`）；triage（逾時／卡住）；巡邏（`--cleanup-only`） | 關 PR、刪批次分支／worktree、寫並 commit `docs/batches/<id>.md`；任務分支保留。冪等：「已合入」以 main 歷史的批次合併判斷；報告已在 main 只清殘留（PR 仍開著不清）。與 batch-merge／batch-done 共用鎖 `.batch-<id>.lock` | `BATCH-ABANDON OK <id> \| SKIP <id> … \| FAIL <原因>` |
| deploy-ommd.sh <TaskID> \| --rollback | platform（手動重試） | 建置安裝 ommd；`DEPLOY_REF`（main 或 40 位 hash）、`SEMVER_SET`、`DEPLOY_LINE=X.Y.Z`（並行槽 `~/.local/state/oh-my-moda/lines/vX.Y.Z/`，不支援 --rollback） | `DEPLOY PASS <hash> \| DEPLOY FAIL <原因>` |
| swe-ommd-start.sh <worktree> <user\|auto> | lead | swe-ommd 開 tab／換任務 | — |
| qa-start.sh [程序單] | lead／推進器 | 開 qa tab | — |
| boot-sandbox.sh | qa | 建獨立沙盒（並清理舊沙盒） | — |

## 只由自動化呼叫（不要手動跑）
| 腳本 | 呼叫者 | 最後一行 |
|---|---|---|
| release.sh [--dry-check \| --lines \| --plan-picks [X.Y.Z] \| --promote-check \| --promote [--now]] | batch-done.sh、推進器規則 1／1b；`--lines`／`--plan-picks`／`--promote-check` 唯讀（release-status.sh、dashboard；`--plan-picks` 供 triage／lead 預覽下一個 rc 會 cherry-pick／revert 哪些合併） | 每條線一行，最後一行總結 `RELEASE PASS <rc…> \| FAIL <rc…> \| SKIP <原因> \| WOULD-RUN <rc…> main <hash>`。`--lines`：`LINE <版號> mainline last=<rc\|-> slot=primary\|side deployed=primary\|side\|no tasks=<id,…> prior=<n> deferred=<id,…> base=<rc tag\|cut/v<版號>> cut=<hash7> picks=<n> reverts=<n> rc1=ok\|pending`（凍結但 rc.1 尚未成功：`last=-`、`slot=pending`、`base=cut/v<版號>`、`rc1=pending`；slot＝primary 只有一條：最新一條已出 rc 的主線）；開放線 `LINE <版號> open last=- … base=main cut=<main> picks=0 reverts=<n>`；hotfix `LINE <版號> hotfix last=<rc\|-> slot=side deployed=side\|no tasks=<id,…> prior=0 deferred= base=v<正式版>\|- cut=<hash7>\|- picks=<n>\|- reverts=0`（計畫有 Hotfix 行、尚未出 rc 的也列）；最後 `LINES pending=… open=v… hotfix=… lastfinal=… abandoned=…`。`--plan-picks`：首行 `PLAN-SOURCE <計畫來源>`（不合格的 sha 另列 `⚠ 計畫 sha 不合格…`）；每條待正式線 `PLAN-PICKS v<下一個 rc> 基底=… 切點=…`（凍結線 rc.1 未成功：`基底=cut/v<版號>@<切點7> 切點=main@<切點7>（切點紀錄…）`）＋明細 `REVERT <c7> <標籤>｜<原因>｜<主旨>`／`PICK <c7> <標籤>｜<主旨>`／`MERGE <分支>@<head7> <鍵>｜backport，取代 <c7…>`／`SKIP <c7> <標籤>｜<原因>｜<主旨>`／`BACKPORT-REJECT <原因>`＋總結 `PLAN-PICKS v<版號> picks=<n> reverts=<n> skipped=<n>`；開放線總結 `PLAN-PICKS v<版號> picks=0 reverts=<n> skipped=0（開放線 rc.1 從 main 切；計畫略過不適用）`；hotfix 線 `PLAN-PICKS v<下一個 rc> hotfix 基底=v<正式版>@…`＋明細＋`PLAN-PICKS v<版號> picks=<n> reverts=0 skipped=<n>`，計畫不合格的 hotfix 行 `PLAN-PICKS hotfix SKIP <原因>`；`PCHECK <版號> <kind> OK\|WAIT\|SKIP …`；`PROMOTE PASS\|WAIT\|SKIP\|FAIL` |
| regress-acceptance.sh | 推進器規則 6b（`REGRESS_STAMP=<並行槽 deployed.json>` 回歸較舊線／hotfix；紀錄須通過 stamp_ok 驗證） | `REGRESS PASS <hash> \| FAIL <hash> <n> \| SKIP`；rc 部署以該 tag 的合併清單判斷，不含的任務（含計畫排除、分支上已 revert）記「不在此版」 |
| push-remote.sh [--branch batch-<id>] | release.sh、pr-merge.sh | `PUSH OK\|SKIP\|FAIL …` |
| cargo-limit.sh（裝為 `~/.local/bin/cargo`） | 所有 cargo 呼叫（agent、release.sh、deploy、批次） | 編譯類子命令先取名額（同時最多 2 個，`CARGO_LIMIT`），滿了 stderr 印「排隊等待名額」後等待；git-guard 擋直接呼叫 `~/.cargo/bin/cargo` |
| swe-fix-start.sh／swe-redo-start.sh | 推進器規則 10／3 | — |
| swe-ommd-reload.sh／swe-ommd-ensure.sh | deploy／推進器 12、12b | — |
| done-audit.sh | patrol（每 24 小時） | — |
| coordinator-watch.sh（啟動 watch-files、event-watch、quota-watch、ommd-agent-report；patrol、pump 由其呼叫） | watchdog tab | — |

## 已退役
`integrate.sh`（印 SKIP）、`deploy-omd.sh`（舊名）、develop 分支流程、`deploy-*` tag。
