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
| release-plan.sh <X.Y.Z> [排除…] \| --clear | PM | 寫並 commit `docs/releases/next.md` | `PLAN OK v… 排除:… <commit> \| PLAN FAIL` |
| merge-guard.sh <分支> | platform | 合併前檢查（未編譯 .rs、crates 無改動、大量刪除） | `GUARD PASS\|FAIL <分支> …` |
| batch-done.sh <id> | platform | 批次合入 main（ff）＋背景出版（`BATCH_DONE_SYNC=1` 同步） | `BATCH-DONE PASS\|FAIL\|WAIT …` |
| deploy-ommd.sh <TaskID> \| --rollback | platform（手動重試） | 建置安裝 ommd；`DEPLOY_REF`（main 或 40 位 hash）、`SEMVER_SET` | `DEPLOY PASS <hash> \| DEPLOY FAIL <原因>` |
| swe-ommd-start.sh <worktree> <user\|auto> | lead | swe-ommd 開 tab／換任務 | — |
| qa-start.sh [程序單] | lead／推進器 | 開 qa tab | — |
| boot-sandbox.sh | qa | 建獨立沙盒（並清理舊沙盒） | — |

## 只由自動化呼叫（不要手動跑）
| 腳本 | 呼叫者 | 最後一行 |
|---|---|---|
| release.sh [--promote] | batch-done.sh、推進器規則 1／1b | `RELEASE PASS v…-rc.N <hash> \| FAIL \| SKIP`；`PROMOTE PASS\|WAIT\|SKIP\|FAIL` |
| regress-acceptance.sh | 推進器規則 6b | `REGRESS PASS <hash> \| FAIL <hash> <n> \| SKIP` |
| push-remote.sh | release.sh | `PUSH OK\|SKIP\|FAIL …` |
| swe-fix-start.sh／swe-redo-start.sh | 推進器規則 10／3 | — |
| swe-ommd-reload.sh／swe-ommd-ensure.sh | deploy／推進器 12、12b | — |
| done-audit.sh | patrol（每 24 小時） | — |
| coordinator-watch.sh（啟動 watch-files、event-watch、quota-watch、ommd-agent-report；patrol、pump 由其呼叫） | watchdog tab | — |

## 已退役
`integrate.sh`（印 SKIP）、`deploy-omd.sh`（舊名）、develop 分支流程、`deploy-*` tag。
