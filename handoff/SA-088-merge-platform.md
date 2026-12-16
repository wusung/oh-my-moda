**Task ID:** SA-088
**PR:** #216 https://github.com/wusung/oh-my-moda/pull/216
**分支：** SA-088-swe-20261508
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/SA-088-swe-20261508
**Head：** 53a0d63659ebc78e0c7cb41ff312a9c12736f93f
**標題：** SA-088 Import command
**開立：** task_pr.py 2026-12-16 20:12:05（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
**Task ID:** SA-088
**From:** 推進器（巡檢 swe=2/3，backlog Pending=180，派發 swe-20261508 最高優先 Pending 需寫 code 項目）
**To:** swe-20261508 (pane wD:p1DF, tab wD:t1BZ)
**Background:** backlog Pending=180，swe 有空位，派 SA-088（Import command）最高優先 Pending 需寫 code 項目實作。
**Assignee:** swe-20261508
**Scope:** 實作 REQ-068-import-command.md：`import` 子命令（`claude import [source]`，`source` 支援 codex/gemini/cursor，互動式選取、`--dry-run` 預覽、`-y/--yes` 跳過互動確認）。逐項驗收 REQ-068 驗收條件（AC-068-01 ~ AC-068-05）。
**Artifact Location:** /home/ubuntu/Workspace/oh-my-moda-wt/SA-088-swe-20261508/oh-my-moda
**Acceptance Criteria:** 參考 /home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/requirements/sa/REQ-068-import-command.md 逐項驗收。

**Steps (依 skill reference/handoff.md §4.1 A.2：tool＋絕對路徑＋動作＋證據):**
1. Read /home/ubuntu/Workspace/oh-my-moda-wt/SA-088-swe-20261508/docs/notes/swe/SA-088.md（有就讀：之前被退回時 swe 自己寫的筆記，不要重犯）；無則跳過。
2. Read /home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/requirements/sa/REQ-068-import-command.md，抄下驗收條件清單（AC-068-01 ~ AC-068-05）。
3. 在 /home/ubuntu/Workspace/oh-my-moda-wt/SA-088-swe-20261508/oh-my-moda 依 REQ-068 實作 import 子命令（用 Edit／Write 工具改絕對路徑下的程式碼）。
4. Bash：cd /home/ubuntu/Workspace/oh-my-moda-wt/SA-088-swe-20261508/oh-my-moda && cargo check --workspace --tests（貼最後的結果行；有失敗先修到通過）。
5. Bash：cd /home/ubuntu/Workspace/oh-my-moda-wt/SA-088-swe-20261508/oh-my-moda && cargo test --workspace --no-fail-fast（貼最後的 test result 行；有失敗先修到通過；CI 仍為最終判定，使用者 2026-12-14）。
6. 在 /home/ubuntu/Workspace/oh-my-moda-wt/SA-088-swe-20261508/docs/notes/swe/SA-088.md 寫筆記（使用者 2026-12-13：「學生自己寫，在看結果的時候寫筆記」）：Read /home/ubuntu/Workspace/oh-my-moda-wt/SA-088-swe-20261508/docs/notes/swe/SA-088.md（有就讀），再用 Edit／Write 在檔尾加一節 `## 2026-12-16 swe-20261508`：**結果**、**根因**、**教訓**，各寫 1～3 行、只寫事實，不寫「已修正」之類的自評。
7. git -C /home/ubuntu/Workspace/oh-my-moda-wt/SA-088-swe-20261508 add <自己改的檔案…> docs/notes/swe/SA-088.md；git -C /home/ubuntu/Workspace/oh-my-moda-wt/SA-088-swe-20261508 commit -m "SA-088: <修正說明>" -- <檔案…> docs/notes/swe/SA-088.md（訊息必含 Task ID；筆記與修正同一個 commit）。
8. python3 -I /home/ubuntu/Workspace/oh-my-moda/scripts/py/task_pr.py open SA-088 --title "SA-088 Import command" --body-file -（stdin 餵 PR 說明＝原合併單內容；推分支 SA-088-swe-20261508、開 task PR、寫 PR 紀錄 /home/ubuntu/Workspace/oh-my-moda/handoff/SA-088-merge-platform.md；不直接執行 gh、不 prompt platform）。

**範圍規則：** 只修本任務的問題；不寫測試報告／QA、不合併、不移除 worktree（推進器開 review tab 審查，merge-guard、CI、review 都通過由 pr-merge.sh 以 gh pr merge 合入 main，release.sh 再出版；衝突或退回時推進器會通知 swe 在原分支處理）。

**Notes:** 不要載入任何技能（例外：專案 skill oh-my-moda-workflow，查流程規則時可讀）；不 prompt 自己；所有指令用 Bash tool 實際執行並貼真實輸出；改 repo 內任何檔案用 Claude Code 的 Edit／Write 工具（新檔 Write、改既有檔先 Read 再 Edit，old_string 從 Read 輸出逐字複製；交接單在主 tree /home/ubuntu/Workspace/oh-my-moda/handoff/，程式碼一律用自己 worktree 的絕對路徑）。

**已合入：** PR #216 a53bb2d1fa45624caa39d45ca9ea06a3e32cc7d3（pr_merge.py）

## Reply（協調員裁決，2026-12-16）

**根因：** 部署二進位 ommd @ 78bf1e5c 建置自 release/v0.6.0 分支（Dec 15），該分支不含 PR #216（commit 53a0d636，合入 main）。源碼中 `commands/import.rs` 與 `app.rs` 註冊在 main 已完整（PR #216 a53bb2d1），但 release/v0.6.0 未同步，故部署二進位缺 `import` 子命令，5 條 AC-068 全部無法滿足。**這不是原始碼缺陷，也不是需求待釐清，是部署管線／版本同步問題：release/v0.6.0 落後於 main，未重新建置部署。** 不以「缺陷」登記 PM defect。

**裁決：** 修到好（擋出版，triage 裁決）。將 PR #216 的 import 實作同步到 release/v0.6.0（cherry-pick commit 53a0d636，或 merge main 相關路徑），確保 `cargo check --workspace --tests` 與 `cargo test --workspace --no-fail-fast` 在 release/v0.6.0 上通過，然後重新建置並部署 ommd，再以部署二進位重跑 SA-088 驗收（5 條 AC-068 皆須 PASS）。

**派發：** 此為 hotfix 情況（v0.6.0 正式版已打，PR #216 合入 main 後未入 v0.6.0 正式版）。依 release.md 第 115-120 節：
1. PM 執行 `bash scripts/release-plan.sh --hotfix v0.6.0 SA-088`（計畫檔 `**Hotfix：**` 行加入 SA-088）。
2. swe（rel-swe）在 hotfix/v0.6.1 worktree（release.sh 從 v0.6.0 正式版 tag 重建）中 cherry-pick PR #216 合併（a53bb2d1）的 import 變更，僅做讓 v0.6.1 恢復 import 子命令的最小修正並 commit。
3. release.sh 跑 CI build＋test（hotfix/v0.6.1 推 GitHub runner），PASS 後部署到並行槽 `~/.local/state/oh-my-moda/lines/v0.6.0/bin/`，打正式版 v0.6.1。
4. 以新部署的 ommd @ v0.6.1 重跑 SA-088 驗收（5 條 AC-068 皆須 PASS）。
完成後於本檔寫回執行結果與部署版本號。不直接 push main（handoff/ 為敏感路徑，需經 PR）；release/* 分支 agent 不得直接寫入（git-guard）。
