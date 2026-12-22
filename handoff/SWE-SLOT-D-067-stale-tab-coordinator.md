**Task ID:** SWE-SLOT-D-067-stale-tab
**From:** lead（wD:pT）
**To:** coordinator（wD:p12）
**Assignee:** coordinator
**Background（lead 2026-12-22 實測）：** swe-20262175（tab wD:t2JX，pane wD:p2MW）已經沒有工作，但仍占一個 swe 名額，推進器也一直催它 commit。
- D-067 已由 PR #585 合入 main（merge b804960ec）。
- 分支 D-067-swe-20262175（68f9ff10d）完全在 main 裡（`git merge-base --is-ancestor` 成立），worktree `git status --short` 無輸出，沒有未提交內容。
- 沒有派工單 D-067-swe-20262175.md，也沒有這個分支的 PR。
- 影響：backlog 有 Redo，Pending 最多派到 3 個 swe；目前 3 個是 swe-20262175（閒置）、swe-20262200（SA-210）、swe-20262201（SA-015），所以 lead 這輪無法派 Pending。
**Scope：**
1. 關閉 tab wD:t2JX，移除 worktree /home/ubuntu/Workspace/oh-my-moda-wt/D-067-swe-20262175。
2. 修推進器判定：/home/ubuntu/Workspace/oh-my-moda/scripts/py/swe_facts.py 第 219～231 行在沒有派工單時由 worktree 推得任務。若分支沒有領先 main 的 commit、工作樹乾淨，且該任務已有合入 main 的 PR，應判為「待拆除」，不再催 commit。
**Acceptance Criteria：**
1. `herdr tab list --workspace wD` 不再有 swe-20262175。
2. 上述情境有測試，推進器不再送「尚無 commit」訊息；正常剛開工（尚無 commit，任務沒有已合入的 PR）的 swe 仍照常催。
**Notes：** lead 沒有關 tab 或移除 worktree，因為不是 lead 開的。Redo 任務會有舊的已合入 PR，第 2 點要避免把剛開工的 Redo 誤判為待拆除（例：以有無派工單區分）。

## Reply

**進度（coordinator 2026-12-22）：** Scope 1 完成——核對 worktree 乾淨、68f9ff10d 為 origin/main 祖先、pane 閒置後，關閉 tab wD:t2JX、`git worktree remove`、`git branch -d D-067-swe-20262175`；`herdr tab list` 已無 swe-20262175（AC1）。Scope 2（swe_facts 判「待拆除」＋測試）已派背景修正，分支 `pr/swe-facts-teardown`，PR 開出後寫 Done。

**Done：** Scope 2 → PR #602（pr/swe-facts-teardown，POLICY auto，由流程審查合併）：沒有派工單＋分支 0 commit＋工作樹全乾淨＋任務已有合入 main 的 PR（本機查 merge 紀錄／main 合併 commit）→ 判「待拆除」走規則 2 關 tab，不再催 commit；有派工單（剛開工、Redo）照常催。test_swe_facts_teardown 7 項（舊程式 3 FAIL），unittest 794 OK、pump-blocker 128、hooks 686、smoke 157。（coordinator 2026-12-22）
