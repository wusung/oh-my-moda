**Task ID:** CC-ALLTOOLS
**PR:** #105 https://github.com/wusung/oh-my-moda/pull/105
**分支：** CC-ALLTOOLS-swe-20261300
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/CC-ALLTOOLS-swe-20261300
**Head：** 62b9806e8944edfbc640c8eeccd405f6f58d225c
**標題：** CC-ALLTOOLS: Claude Code 全部內建工具對齊需求 REQ-250（總表＋每缺口 FR/AC）
**開立：** task_pr.py 2026-12-13 22:56:53（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
**Task ID:** CC-ALLTOOLS
**PR:** #105 https://github.com/wusung/oh-my-moda/pull/105
**分支：** CC-ALLTOOLS-swe-20261300
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/CC-ALLTOOLS-swe-20261300
**Head：** 62b9806e8944edfbc640c8eeccd405f6f58d225c
**標題：** CC-ALLTOOLS: Claude Code 全部內建工具對齊需求 REQ-250（總表＋每缺口 FR/AC）
**開立：** task_pr.py 2026-12-13 22:44:01（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
**Task ID:** CC-ALLTOOLS
**From:** 推進器（巡檢，自動）
**To:** swe-20261300
**Background:** backlog CC-ALLTOOLS 彙總列（Pending、High）：盤點 Claude Code 全部內建工具（名稱／參數 schema／權限分類／`--tools` 歸屬／平台限制；對照 REQ-001／REQ-013／REQ-016／REQ-070 與 qa TOOLS-PARITY 實測 handoff/TOOLS-PARITY-gaps-sa-pm-lead.md），產出 `docs/requirements/sa/REQ-<新號>-cc-all-tools.md`（總表＋每缺口 FR／AC，可再拆子 REQ）。本列為彙總列，SA 交付後 PM 拆列。範圍依 REQ-204 裁決：工具齊全且行為對齊，非預設啟用（受 `--tools`／settings tools 管轄）。需寫 code，由 moda swe 執行，不派 swe-ommd；不需通知 coordinator。
**分支／worktree（沿用，不另開）：** CC-ALLTOOLS-swe-20261300 ／ /home/ubuntu/Workspace/oh-my-moda-wt/CC-ALLTOOLS-swe-20261300
**需求釐清結論（PM，有則以此為準）：** 依 REQ-204 裁決，工具齊全且行為對齊，非預設啟用（受 `--tools`／settings tools 管轄）；拆列時 swe 日常必需六件套（Read／Edit／Write／Grep／Glob／Bash 行為對齊）優先拆列。
**範圍規則：** 只修本任務的問題；不改 `.github/`、`scripts/`（受保護路徑）；不寫測試報告／QA；不合併；不移除 worktree（推進器開 review tab 審查，merge-guard、CI、review 都通過由 pr-merge.sh 以 gh pr merge 合入 main）。
**Steps:**
1. Read /home/ubuntu/Workspace/oh-my-moda/AGENTS.md，回覆 hash 與行數（`git -C /home/ubuntu/Workspace/oh-my-moda log -1 --format=%h` 與 `wc -l AGENTS.md`）。
2. Read /home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/requirements/backlog.md CC-ALLTOOLS 列，確認 Pending 與 High。
3. Read /home/ubuntu/Workspace/oh-my-moda/handoff/CC-ALLTOOLS-sa-pm-lead.md（若存在）與 handoff/TOOLS-PARITY-gaps-sa-pm-lead.md，盤點現有缺口。
4. 在 /home/ubuntu/Workspace/oh-my-moda-wt/CC-ALLTOOLS-swe-20261300/oh-my-moda 產出 `docs/requirements/sa/REQ-<新號>-cc-all-tools.md`（總表＋每缺口 FR／AC），用 Write 工具（先 Read 再 Edit 改既有檔）；commit 訊息必含 Task ID：`git -C /home/ubuntu/Workspace/oh-my-moda-wt/CC-ALLTOOLS-swe-20261300/oh-my-moda commit -m "CC-ALLTOOLS: <摘要>" -- docs/requirements/sa/REQ-<新號>-cc-all-tools.md`（不在本機編譯，build／test 由 GitHub Actions 判定）。
5. 重推開 task PR：`python3 -I /home/ubuntu/Workspace/oh-my-moda/scripts/py/task_pr.py open CC-ALLTOOLS --title "<摘要>" --body-file -`（stdin 餵 PR 說明＝原合併單內容；推分支、開 task PR、寫 PR 紀錄 /home/ubuntu/Workspace/oh-my-moda/handoff/CC-ALLTOOLS-merge-platform.md；不直接執行 gh、不 prompt platform）。
6. TASKPR OPEN 後本輪結束：不跑 cargo test、不合併、不移除 worktree；推進器之後會關本 tab。
**純文件：** 是

**Notes:** 不要載入任何 skill（例外：專案 skill oh-my-moda-workflow，流程規則正本：/home/ubuntu/Workspace/oh-my-moda/.claude/skills/oh-my-moda-workflow/reference/lifecycle.md §1、handoff.md §4.1）；不送 coordinator。

**已合入：** PR #105 91bd5569454f523e31dea4dcd4029b02f68614cc（pr_merge.py）
