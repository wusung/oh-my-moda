**Task ID:** PR-627-done（SA-311）
**From:** pr-merge.sh（task PR 合入 main 後自動產生）
**To:** platform（wD:pZ）
**Background:** 任務 SA-311 的 PR #627（分支 `SA-311-swe-20262233`，head c3b386ea45bf8823046235bb229a03ff531fbc69）已由腳本以 merge commit 合入 main（6f33dcb113b2dbc7fdffce7471e9eb017244366b），本機 main 已同步。出版：RELEASE SKIP v0.8.0 同一狀態 2bf155f 先前出版失敗，等修正；v0.9.0 沒有新的相關變動；v0.10.0 沒有新的相關變動；v0.11.0 開放線等 PM 規劃下一版（/home/ubuntu/Workspace/oh-my-moda/handoff/RELEASE-PLAN-v0.11.0-pm.md Reply 區 **規劃完成：**）；。platform 只做收尾：不合併、不解衝突、不本機 build／test（CI 已判定）。
**PR 紀錄：** /home/ubuntu/Workspace/oh-my-moda/handoff/SA-311-merge-platform.md
**Steps:**
1. Bash `bash /home/ubuntu/Workspace/oh-my-moda/scripts/ci-result.sh --pr 627 --timeout 0 --baseline $(git -C /home/ubuntu/Workspace/oh-my-moda merge-base 6f33dcb113b2dbc7fdffce7471e9eb017244366b^1 c3b386ea45bf8823046235bb229a03ff531fbc69) 2>&1 | tail -20`，貼真實輸出（合併依據的 CI 結果）。
2. 以 Write 工具寫 /home/ubuntu/Workspace/oh-my-moda/docs/test-reports/SA-311.md（CI run id、build／test 判定、BASEFAIL 行）與 /home/ubuntu/Workspace/oh-my-moda/docs/qa/SA-311.md（review 判定 /home/ubuntu/Workspace/oh-my-moda/handoff/PR-627-review.md、merge-guard、CI 結論，逐項 ✅／❌＋真實輸出）。已存在就以 Replace 在檔尾追加「## PR #627」一段。
3. 有使用者入口的功能：在 /home/ubuntu/Workspace/oh-my-moda/docs/usage.md 寫使用方式教學（同批次步驟 9）；不改 changelog（只由 PM 寫）。
4. `git -C /home/ubuntu/Workspace/oh-my-moda add <上面的檔> && git -C /home/ubuntu/Workspace/oh-my-moda commit -m "PR-627 SA-311: 合入收尾報告" -- <上面的檔>`（只提交這些檔）。
5. 清理：`git -C /home/ubuntu/Workspace/oh-my-moda worktree remove /home/ubuntu/Workspace/oh-my-moda-wt/SA-311-swe-20262233 && git -C /home/ubuntu/Workspace/oh-my-moda branch -d SA-311-swe-20262233`（worktree 有未提交改動、或分支刪不掉 → 停下，寫原因到 Reply 交 triage）。
6. 一行通知 lead（wD:pT）：`SA-311 已經 PR #627 合入 main（6f33dcb113b2），報告 docs/test-reports/SA-311.md`。不通知 coordinator。
7. 在本單最後的 Reply 區寫一行 `**收尾完成：** <日期時間>`（推進器看到才停止提醒）。

## Reply

```
RUN 51095788373 commit=c3b386ea45bf8823046235bb229a03ff531fbc69 branch=SA-311-swe-20262233
JOB changes success
JOB scripts-e2e success
JOB deps success
JOB build-test success
JOB windows-build success
JOB fmt success
JOB lint success
JOB release-bin skipped
BASE 51087367948 failed=0
CI NOREGRESS run=51095788373 base=51087367948 known=0
--- 不帶基準
CI PASS 51095788373
```
報告 commit 6f147bb91；usage.md 不需再改；worktree 與分支已移除。

**收尾完成：** 2026-12-23 05:05:35
