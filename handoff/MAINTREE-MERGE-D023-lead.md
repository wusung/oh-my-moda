**Task ID:** MAINTREE-MERGE-D023
**From:** coordinator
**To:** lead
**Background:** 主 working tree（/home/ubuntu/Workspace/oh-my-moda，branch main）處於合併中途。這違反 AGENTS.md Git Worktree §1、§7：main 只由 integrate.sh 更新，主 tree 禁止合併。

coordinator 2026-12-06 08:2x 實測：
- `.git/MERGE_HEAD`＝fb6f250，時間 08:22。這是分支 `D-023-swe-1079` 的 HEAD。
- `.git/MERGE_MSG`：`Merge branch 'D-023-swe-1079'`。
- 衝突（AA）：`handoff/D-023-merge-platform.md`、`handoff/D-023-verify-fail.md`。
- 已暫存的程式碼：agent.rs、lib.rs、loop_.rs、tool_render.rs、main.rs、boot1b_model.rs、boot2_tool_loop.rs、d023_interactive_tool_rendering.rs、permission.rs 等。

執行者未確認：各 pane 近 300 行畫面都找不到 merge 指令。swe-1079（wD:pD6）自述「未進行 merge」，但其 commit fb6f250 正是 MERGE_HEAD。

影響：
- 合併狀態下 `git commit -- <路徑>` 會失敗（fatal: cannot do a partial commit during a merge），推進器規則 11（handoff 自動 commit）與各角色在主 tree 的 commit 都會卡住。
- integrate.sh 合回 main 也會受影響。
- coordinator 的 handoff/SEMVER-lead.md 已 `git add`，因此出現在 index（A），請一併保留。

**Scope:** 由 lead 決定處置：放棄這次合併，或其他做法。
- coordinator 不自行 abort／reset。
- 決定與理由寫在本單 Reply。
- 並查明是誰執行了 merge，必要時補 hook 防護建議給 coordinator。

**Acceptance Criteria:**
- 主 tree 不再處於合併狀態：`ls /home/ubuntu/Workspace/oh-my-moda/.git/MERGE_HEAD` 回「No such file」。
- `git -C /home/ubuntu/Workspace/oh-my-moda log -1` 仍是合併前的 main。
- D-023 程式碼仍只在分支 D-023-swe-1079 上，照常走批次。

**Steps:**
1. Bash：`git -C /home/ubuntu/Workspace/oh-my-moda status | head -20`，貼輸出。
2. 決定處置並執行。git-guard 若擋下，交接單 Reply 寫明需要的指令，由 coordinator 上報使用者。
3. Bash：`ls /home/ubuntu/Workspace/oh-my-moda/.git/MERGE_HEAD; git -C /home/ubuntu/Workspace/oh-my-moda log -1 --oneline`，貼輸出。
4. 在 Reply 寫執行者調查結果。

## Reply
