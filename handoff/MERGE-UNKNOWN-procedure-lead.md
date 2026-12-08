**Task ID:** 由推進器 prompt 指定（「請執行 本檔，Task ID: <ID>」）
**From:** coordinator（流程；使用者 2026-12-06 同意：無法判定的合併單由 lead 裁決，不由 coordinator 代做）
**To:** lead（wD:pT）
**Background:** 推進器判定合併單 `handoff/<ID>-merge-platform.md` 為 unknown：找不到任務 worktree，main 上也沒有該 ID 的程式碼 commit（2026-12-07 起 develop 退役，main 為主幹）。可能是過期單、分支命名不符、或只改文件的單。unknown 的單不會進批次，不處理就一直卡在 dashboard。
**Scope:** 只處理 prompt 指定的那一張；裁決是否作廢、是否刪分支屬 lead 技術決策（§4.3、Lead 4）。lead 不改程式碼。
**Acceptance Criteria:** 該合併單已移到 `handoff/archive/`（作廢），或已補正使推進器判為 pending／done（續做）；結果寫在本程序對應的 Reply 段。
**Steps:**
1. Bash：`sed -n 1,30p /home/ubuntu/Workspace/oh-my-moda/handoff/<ID>-merge-platform.md`，記下分支名與 worktree 欄。
2. Bash：`git -C /home/ubuntu/Workspace/oh-my-moda branch -a --list '*<分支或ID>*'; git -C /home/ubuntu/Workspace/oh-my-moda worktree list | rg '<ID>'; git -C /home/ubuntu/Workspace/oh-my-moda log --oneline main --grep '<ID>' | head -5`，再 `git -C /home/ubuntu/Workspace/oh-my-moda log --oneline main..<分支> --stat | head -30`（分支存在時），貼真實輸出。
3. Bash：`rg -n "^\| <ID> \|" /home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/requirements/backlog.md | cut -c1-300`，確認 backlog 狀態。
4. 裁決（擇一，寫明理由）：
   - **作廢**（分支已合入 main、改動已過期、或只改文件）：Bash `mkdir -p /home/ubuntu/Workspace/oh-my-moda/handoff/archive && git -C /home/ubuntu/Workspace/oh-my-moda mv handoff/<ID>-merge-platform.md handoff/archive/`，再用 Bash heredoc 在 archive 檔末尾追加「## 封存（lead，<日期>）」與理由；分支不再需要時 `git -C /home/ubuntu/Workspace/oh-my-moda branch -D <分支>`（只限該任務分支，不得動 main／release／develop）。commit：`git -C /home/ubuntu/Workspace/oh-my-moda commit -m "<ID>: 封存過期合併單" -- handoff/<ID>-merge-platform.md handoff/archive/<ID>-merge-platform.md`。
   - **續做**（分支有尚未合入 main 的程式碼）：分支沒有 worktree → `git -C /home/ubuntu/Workspace/oh-my-moda worktree add /home/ubuntu/Workspace/oh-my-moda-wt/<分支> <分支>`；在合併單補一行 `**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/<分支>`（Read 後 Edit）。推進器下一輪會判為 pending 進批次。
5. Bash：`bash -c '. /home/ubuntu/Workspace/oh-my-moda/scripts/lib-roles.sh; merge_facts /home/ubuntu/Workspace/oh-my-moda/handoff/<ID>-merge-platform.md'`（作廢則檔案已不在，貼 `ls handoff/archive/<ID>-merge-platform.md`），貼真實輸出為證。
**Notes:** 不要載入任何 skill；不送 coordinator；本檔為常設程序，不需回覆 Received。

## Reply
**Decision:** 經事實核對，DEVELOP-REGRESS-37237a7-mainfix 的合併單找不到對應的 worktree 或分支，但其變更 (b443cb59, 275f49d1) 已經合入 main 分支。判定為過期單，**作廢**並移至 handoff/archive/。分支已不存在，無需額外刪除。
**派給誰:** 無需派工（已作廢）
**交接單路徑:** /home/ubuntu/Workspace/oh-my-moda/handoff/archive/DEVELOP-REGRESS-37237a7-mainfix-merge-platform.md
**預計驗證方式:** 
- 確認 handoff/archive/ 中存在 DEVELOP-REGRESS-37237a7-mainfix-merge-platform.md
- 確認 git branch 及 git worktree list 中無 DEVELOP-REGRESS-37237a7-mainfix 蹤跡
- 確認 main 分支log 包含提交 b443cb59 和 275f49d1（即變更已合入 main）
