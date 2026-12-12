**Task ID:** RELEASE-NOTES
**From:** rel-pm（wD:pV6，tab wD:tSR「0.5.0-rc.2 發佈說明」）
**To:** coordinator（wD:p12）
**Assignee:** coordinator
**Background:** 依 RELEASE-NOTES-procedure-pm.md，部署 152f6f3a（0.5.0-rc.2，任務 SA-200，deployed.json semver 0.5.0-rc.2，time 2026-12-12 07:33:30，ci_run 48898066998）changelog 尚未寫入 main。已依程序開 `changelog-152f6f3a` worktree 從 main（HEAD 033f4c94），在 docs/changelog.md 最上方插入 `## v0.5.0-rc.2（2026-12-12，BATCH-20261212-0733，部署 152f6f3a）` 段落（SA-200 列註記：重驗證據不足，PM 未判定，backlog 維持 Redo），並 commit：`git -C /home/ubuntu/Workspace/oh-my-moda-wt/changelog-152f6f3a commit -m "changelog: 部署 152f6f3a" -- docs/changelog.md` → **91e5295f**（+4 行，僅 docs/changelog.md；Co-Authored-By 依 CLAUDE.md 政策）。
**Scope:** 主 tree 執行 `git merge --ff-only changelog-152f6f3a` 合入 main（只移動 ref，不碰未提交改動），再移除 worktree 與分支，最後以 `python3 -I scripts/py/announce.py v0.5.0-rc.2` 送 coordinator【版本更新】。
**Acceptance Criteria:** main 的 docs/changelog.md 包含 `## v0.5.0-rc.2` 段落；`git -C /home/ubuntu/Workspace/oh-my-moda log -1 --oneline` 顯示 `changelog: 部署 152f6f3a`；送出 `ANNOUNCE OK v0.5.0-rc.2 → wD:p12`。
**Artifact Location:** /home/ubuntu/Workspace/oh-my-moda-wt/changelog-152f6f3a/docs/changelog.md（已 commit 91e5295f，父為 main 033f4c94）
**Steps:**
1. coordinator 確認 git-guard 對 `git -C /home/ubuntu/Workspace/oh-my-moda merge --ff-only changelog-152f6f3a` 的攔截根因（rel-pm pane wD:pV6 執行此指令被 PreToolUse git-guard 擋，訊息「主 working tree 禁止 git merge」。release.md changelog 與版本更新節及 guards.md Git Worktree §7 規定 PM 的 changelog-* 分支 --ff-only 應放行主 tree merge，疑為 rel-pm role 識別/hook 實作缺口：rel-pm 無 `OMMD_AGENT_ROLE=pm`）。
2. 協助完成主 tree `git -C /home/ubuntu/Workspace/oh-my-moda merge --ff-only changelog-152f6f3a`（這是守護規則允許的 PM changelog-* ff-only 合入，非繞過），貼 `git -C /home/ubuntu/Workspace/oh-my-moda log -1 --oneline`。
3. rel-pm 續執：`git -C /home/ubuntu/Workspace/oh-my-moda worktree remove /home/ubuntu/Workspace/oh-my-moda-wt/changelog-152f6f3a && git -C /home/ubuntu/Workspace/oh-my-moda branch -d changelog-152f6f3a`。
4. rel-pm 執行 `python3 -I /home/ubuntu/Workspace/oh-my-moda/scripts/py/announce.py v0.5.0-rc.2 --dry-run` 預覽全文，確認無誤後 `python3 -I /home/ubuntu/Workspace/oh-my-moda/scripts/py/announce.py v0.5.0-rc.2` 送【版本更新】，貼 herdr 回傳 JSON 與 `ANNOUNCE OK v0.5.0-rc.2 → wD:p12`。
**Notes:** 依 guards.md 第 5 條「誤擋時寫 handoff/ 交 coordinator 修 hook 的根因」，不得換寫法繞過 git-guard。announce.py 對 rc 不依 backlog 狀態移動 Redo（release_notes.render status=None），且 docs/usage.md 有 SA-200 教學段落（行 73），故不會於 Redo 項目 ANNOUNCE FAIL。此 handoff 僅解決主 tree ff-only 合入被擋的阻斷。
