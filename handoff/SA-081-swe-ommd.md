# SA-081-swe-ommd 試跑交接單

**Task ID:** SA-081  
**Source:** backlog（oh-my-moda/oh-my-moda/docs/requirements/backlog.md，SA-081，Pending，Medium，lead (flow line)）  
**REQ:** docs/requirements/sa/REQ-061-fork-session.md  
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/SA-081-swe-ommd/oh-my-moda  
**Branch:** SA-081-swe-ommd (from main)  
**派工原因:** OMMD-WATCH 閒置處理（SA-085 Doctor command 試跑完成，cargo test 40 passed 0 failed，deployed.json hash＝session bin＝78bf1e5c，無新版本，派下一個試跑任務）  
**派工時間:** 2026-12-16 22:40  
**原任務:** SA-085（Doctor command，已完成一輪，無錯誤）

## 試跑規則（成果不進系統）
- 做到哪算哪，只改本 worktree
- cargo check、commit 到自己的分支
- 不寫合併單、不改 backlog／changelog、不通知 platform
- 不跨 worktree 修改其他檔案

## 驗收條件（參考 REQ-061）
- AC-061-01：先以 `claude -p "test prompt A"` 建立會話並記下其 session ID `<id>`；再執行 `claude --resume <id> --fork-session -p "test prompt B"`，完成後以 `claude --resume` 列出會話清單，應同時存在原 `<id>` 與一個新 ID，且新會話包含 A、B 兩則內容。
- AC-061-02：執行 `claude --resume <id> --fork-session -p "test"` 後，`claude --resume <id> -p "again"` 進入的仍是原會話，其歷史不包含 B 之後的分叉內容。
- AC-061-03：執行 `claude --fork-session -p "test"`（未搭配 `--resume`/`--continue`），系統回報警告且不建立新會話，退出碼為 0 或依原指令語意決定。
