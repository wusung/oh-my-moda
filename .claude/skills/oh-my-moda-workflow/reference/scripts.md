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
| lib-release.sh | release.sh、release-plan.sh、release-status.sh、regress-acceptance.sh、pump.sh source | 計畫欄位解析、版號比較、task_status、部署紀錄驗證 stamp_ok、旗標目錄 `~/.local/state/oh-my-moda/release/`（hold、rebase、hotfix-lines） | — |
| release-plan.sh <X.Y.0\|-> [排除…] \| --hotfix v<正式版> [TaskID…] \| --abandon [-]X.Y.Z \| --clear | PM | 寫並 commit `docs/releases/next.md`（其他欄位保留） | `PLAN OK <摘要> <commit> \| PLAN FAIL <原因>` |
| merge-guard.sh <分支> | platform | 合併前檢查（未編譯 .rs、crates 無改動、大量刪除） | `GUARD PASS\|FAIL <分支> …` |
| batch-done.sh <id> | platform、推進器規則 10b（review 通過後背景執行） | 批次開 GitHub PR，review 通過才合入 main（pr-merge.sh，merge commit；等 review 回 WAIT）→ 本機 main ff → 背景出版（`BATCH_DONE_SYNC=1` 同步）；同一批次 flock 序列化；已合入後重跑回報 PASS（已合入） | `BATCH-DONE PASS <hash>（PR #n；…）\|FAIL\|WAIT …` |
| pr-merge.sh [--check\|--status] batch-<id> | batch-done.sh（一般）、推進器規則 10b（--check）、batch-done.sh 已合入判斷（--status） | 只認 head 屬於本機批次的 PR（`pr_pick`）；過期 OPEN PR 留言關閉、過期 MERGED → 持續性 FAIL；一般模式：遠端批次分支不屬於本機批次先刪、推 main＋批次分支、開 PR、review 通過合併；--check：不推不開不合併，只做冪等整理（關過期 PR、套用 review FAIL：label、結構化留言、verify-fail）；--status：完全唯讀。使用者退回優先 → PM 裁決單；review FAIL 清單無法解析 → PM 裁決單。失敗標持續性／暫時性，暫時性連續 3 次寫 `BATCH-<id>-pr-fail-triage.md` | `PR MERGED #<n> <commit> \| PR APPROVED #<n> \| PR WAIT #<n> <url> <head> \| PR REJECTED #<n> <原因> <PR-<n>-review.md\|PR-<n>-review-fail-pm.md> \| PR NONE \| PR FAIL <原因>（持續性…\|暫時性…）` |
| review-start.sh <batch id> <PR 編號> <PR head> | 推進器規則 10b | 先寫開工紀錄 `docs/coordination/.review-started`，產生審查資料 `docs/coordination/.review/PR-<n>/`（files.txt、checks.md、各任務完整 diff）與 `handoff/PR-<n>-review.md`，以該目錄為 cwd 開 `review` tab（`env OMMD_AGENT_ROLE=review moda --setting-sources user --disallowedTools Bash,…`）並派工；單一實例、不佔 swe 名額 | `REVIEW STARTED <pane> PR #<n> \| REVIEW SKIP <原因>` |
| batch-abandon.sh <id> | 推進器規則 10b（review agent 逐任務退回時直接呼叫；使用者退回時等 PM 裁決單有 `**裁決完成：**`） | 關 PR、刪批次分支／worktree、寫並 commit `docs/batches/<id>.md`（REVIEW FAIL）；任務分支保留 | `BATCH-ABANDON OK <id> \| FAIL <原因>` |
| deploy-ommd.sh <TaskID> \| --rollback | platform（手動重試） | 建置安裝 ommd；`DEPLOY_REF`（main 或 40 位 hash）、`SEMVER_SET`、`DEPLOY_LINE=X.Y.Z`（並行槽 `~/.local/state/oh-my-moda/lines/vX.Y.Z/`，不支援 --rollback） | `DEPLOY PASS <hash> \| DEPLOY FAIL <原因>` |
| swe-ommd-start.sh <worktree> <user\|auto> | lead | swe-ommd 開 tab／換任務 | — |
| qa-start.sh [程序單] | lead／推進器 | 開 qa tab | — |
| boot-sandbox.sh | qa | 建獨立沙盒（並清理舊沙盒） | — |

## 只由自動化呼叫（不要手動跑）
| 腳本 | 呼叫者 | 最後一行 |
|---|---|---|
| release.sh [--dry-check \| --lines \| --promote-check \| --promote [--now]] | batch-done.sh、推進器規則 1／1b；`--lines`／`--promote-check` 唯讀（release-status.sh、dashboard） | 每條線一行，最後一行總結 `RELEASE PASS <rc…> \| FAIL <rc…> \| SKIP <原因> \| WOULD-RUN <rc…> main <hash>`；`LINE <版號> mainline\|open\|hotfix …`；`PCHECK <版號> <kind> OK\|WAIT\|SKIP …`；`PROMOTE PASS\|WAIT\|SKIP\|FAIL` |
| regress-acceptance.sh | 推進器規則 6b（`REGRESS_STAMP=<並行槽 deployed.json>` 回歸較舊線／hotfix；紀錄須通過 stamp_ok 驗證） | `REGRESS PASS <hash> \| FAIL <hash> <n> \| SKIP`；不在該版的任務記「不在此版」 |
| push-remote.sh [--branch batch-<id>] | release.sh、pr-merge.sh | `PUSH OK\|SKIP\|FAIL …` |
| swe-fix-start.sh／swe-redo-start.sh | 推進器規則 10／3 | — |
| swe-ommd-reload.sh／swe-ommd-ensure.sh | deploy／推進器 12、12b | — |
| done-audit.sh | patrol（每 24 小時） | — |
| coordinator-watch.sh（啟動 watch-files、event-watch、quota-watch、ommd-agent-report；patrol、pump 由其呼叫） | watchdog tab | — |

## 已退役
`integrate.sh`（印 SKIP）、`deploy-omd.sh`（舊名）、develop 分支流程、`deploy-*` tag。
