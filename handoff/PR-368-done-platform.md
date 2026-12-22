**Task ID:** PR-368-done（MAIN-CI-fail-78fb153c319f）
**From:** pr-merge.sh（task PR 合入 main 後自動產生）
**To:** platform（wD:pZ）
**Background:** 任務 MAIN-CI-fail-78fb153c319f 的 PR #368（分支 `MAIN-CI-fail-78fb153c319f-swe-20261797`，head e490eacd1100f3c7609fdb9abe4af8fe100b1114）已由腳本以 merge commit 合入 main（7476e7acc4c3d90505cfc8b7375d3ce1a34e8d6e），本機 main 已同步。出版：RELEASE SKIP v0.7.0 同一狀態 e3ea37c 先前出版失敗，等修正；新版號 v0.8.0 每天 18:00 後才開始整合；。platform 只做收尾：不合併、不解衝突、不本機 build／test（CI 已判定）。
**PR 紀錄：** /home/ubuntu/Workspace/oh-my-moda/handoff/MAIN-CI-fail-78fb153c319f-merge-platform.md
**Steps:**
1. Bash `bash /home/ubuntu/Workspace/oh-my-moda/scripts/ci-result.sh --pr 368 --timeout 0 --baseline $(git -C /home/ubuntu/Workspace/oh-my-moda merge-base 7476e7acc4c3d90505cfc8b7375d3ce1a34e8d6e^1 e490eacd1100f3c7609fdb9abe4af8fe100b1114) 2>&1 | tail -20`，貼真實輸出（合併依據的 CI 結果）。
2. 以 Write 工具寫 /home/ubuntu/Workspace/oh-my-moda/docs/test-reports/MAIN-CI-fail-78fb153c319f.md（CI run id、build／test 判定、BASEFAIL 行）與 /home/ubuntu/Workspace/oh-my-moda/docs/qa/MAIN-CI-fail-78fb153c319f.md（review 判定 /home/ubuntu/Workspace/oh-my-moda/handoff/PR-368-review.md、merge-guard、CI 結論，逐項 ✅／❌＋真實輸出）。已存在就以 Replace 在檔尾追加「## PR #368」一段。
3. 有使用者入口的功能：在 /home/ubuntu/Workspace/oh-my-moda/docs/usage.md 寫使用方式教學（同批次步驟 9）；不改 changelog（只由 PM 寫）。
4. `git -C /home/ubuntu/Workspace/oh-my-moda add <上面的檔> && git -C /home/ubuntu/Workspace/oh-my-moda commit -m "PR-368 MAIN-CI-fail-78fb153c319f: 合入收尾報告" -- <上面的檔>`（只提交這些檔）。
5. 清理：`git -C /home/ubuntu/Workspace/oh-my-moda worktree remove /home/ubuntu/Workspace/oh-my-moda-wt/MAIN-CI-fail-78fb153c319f-swe-20261797 && git -C /home/ubuntu/Workspace/oh-my-moda branch -d MAIN-CI-fail-78fb153c319f-swe-20261797`（worktree 有未提交改動、或分支刪不掉 → 停下，寫原因到 Reply 交 triage）。
6. 一行通知 lead（wD:pT）：`MAIN-CI-fail-78fb153c319f 已經 PR #368 合入 main（7476e7acc4c3），報告 docs/test-reports/MAIN-CI-fail-78fb153c319f.md`。不通知 coordinator。
7. 在本單最後的 Reply 區寫一行 `**收尾完成：** <日期時間>`（推進器看到才停止提醒）。

## Reply

**收尾完成：** 2026-12-19 11:48:03
**Done：** 2026-12-19 11:48:03（補結案標記：收尾已於該時間完成，稽核 CLOSE_RE 只認 Done）

**herdr 通知：** lead pane wD:pT agent prompt 回傳 timeout（lead 可能為 working 狀態），依規則不重複提交；註於 Reply，交 lead 下次 idle 時自行確認 MAIN-CI-fail-78fb153c319f 已合入 main（7476e7acc4c3）。

**稽核確認：** PR-368-done（MAIN-CI-fail-78fb153c319f）全部 7 步驟已完成：ci-result NOREGRESS（run 50436964130、build-test success、windows-build failure known issue）、docs/test-reports/MAIN-CI-fail-78fb153c319f.md 與 docs/qa/MAIN-CI-fail-78fb153c319f.md 新建並追加 ## PR #368、純測試鍵名修正（無使用者入口，不動 usage.md）、pathspec commit 36c1dae41、worktree remove + branch -d 成功、herdr 通知 lead wD:pT 回傳 timeout（已註於 Reply）、Reply 寫收尾完成時間。commit 6bbfa0897。

**稽核確認：** PR-368-done（MAIN-CI-fail-78fb153c319f）全部 7 步驟已完成：ci-result NOREGRESS（run 50436964130、build-test success、windows-build failure known issue）、docs/test-reports/MAIN-CI-fail-78fb153c319f.md 與 docs/qa/MAIN-CI-fail-78fb153c319f.md 新建並追加 ## PR #368、純測試鍵名修正（無使用者入口，不動 usage.md）、pathspec commit 36c1dae41、worktree remove + branch -d 成功、herdr 通知 lead wD:pT 回傳 timeout（已註於 Reply）、Reply 寫收尾完成時間。commit 6bbfa0897。