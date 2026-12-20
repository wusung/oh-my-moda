**Task ID:** PR-475-done（SA-117）
**From:** pr-merge.sh（task PR 合入 main 後自動產生）
**To:** platform（wD:pZ）
**Background:** 任務 SA-117 的 PR #475（分支 `SA-117-swe-20261935`，head 82d864d623c4cd71611edeec62c6657d575c1727）已由腳本以 merge commit 合入 main（ea49ffb9f98ab8ad49c8d917ec3081a91a294543），本機 main 已同步。出版：RELEASE SKIP v0.8.0 距 v0.8.0-rc.12 未滿 120 分鐘（還要 17 分鐘）；新版號 v0.9.0 每天 18:00 後才開始整合；。platform 只做收尾：不合併、不解衝突、不本機 build／test（CI 已判定）。
**PR 紀錄：** /home/ubuntu/Workspace/oh-my-moda/handoff/SA-117-merge-platform.md
**Steps:**
1. Bash `bash /home/ubuntu/Workspace/oh-my-moda/scripts/ci-result.sh --pr 475 --timeout 0 --baseline $(git -C /home/ubuntu/Workspace/oh-my-moda merge-base ea49ffb9f98ab8ad49c8d917ec3081a91a294543^1 82d864d623c4cd71611edeec62c6657d575c1727) 2>&1 | tail -20`，貼真實輸出（合併依據的 CI 結果）。
2. 以 Write 工具寫 /home/ubuntu/Workspace/oh-my-moda/docs/test-reports/SA-117.md（CI run id、build／test 判定、BASEFAIL 行）與 /home/ubuntu/Workspace/oh-my-moda/docs/qa/SA-117.md（review 判定 /home/ubuntu/Workspace/oh-my-moda/handoff/PR-475-review.md、merge-guard、CI 結論，逐項 ✅／❌＋真實輸出）。已存在就以 Replace 在檔尾追加「## PR #475」一段。
3. 有使用者入口的功能：在 /home/ubuntu/Workspace/oh-my-moda/docs/usage.md 寫使用方式教學（同批次步驟 9）；不改 changelog（只由 PM 寫）。
4. `git -C /home/ubuntu/Workspace/oh-my-moda add <上面的檔> && git -C /home/ubuntu/Workspace/oh-my-moda commit -m "PR-475 SA-117: 合入收尾報告" -- <上面的檔>`（只提交這些檔）。
5. 清理：`git -C /home/ubuntu/Workspace/oh-my-moda worktree remove /home/ubuntu/Workspace/oh-my-moda-wt/SA-117-swe-20261935 && git -C /home/ubuntu/Workspace/oh-my-moda branch -d SA-117-swe-20261935`（worktree 有未提交改動、或分支刪不掉 → 停下，寫原因到 Reply 交 triage）。
6. 一行通知 lead（wD:pT）：`SA-117 已經 PR #475 合入 main（ea49ffb9f98a），報告 docs/test-reports/SA-117.md`。不通知 coordinator。
7. 在本單最後的 Reply 區寫一行 `**收尾完成：** <日期時間>`（推進器看到才停止提醒）。

## Reply
- CI：`CI NOREGRESS run=50596155844 base=50595652272 known=0`
- 報告：/home/ubuntu/Workspace/oh-my-moda/docs/test-reports/SA-117.md、/home/ubuntu/Workspace/oh-my-moda/docs/qa/SA-117.md（追加「## PR #475」，含 2 次 review FAIL＋2 次衝突退回紀錄）；/home/ubuntu/Workspace/oh-my-moda/docs/usage.md SA-117 段更正 `claude`→`ommd`，補允許清單位置與 Bash 權限閘門行為；commit ae2eac83e
- 清理：worktree /home/ubuntu/Workspace/oh-my-moda-wt/SA-117-swe-20261935 已移除；分支 SA-117-swe-20261935 已以 -d 刪除
- 通知：已以 herdr 通知 lead（wD:pT）
**收尾完成：** 2026-12-20 18:16
**Done：** 2026-12-20 18:16
