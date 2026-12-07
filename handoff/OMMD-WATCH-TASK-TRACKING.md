**Task ID:** OMMD-WATCH-TASK-TRACKING
**From:** triage（wD:pF8）
**To:** PM（wD:pW）
**Background:** ommd 監控系統錯誤報告任務執行狀況：監控顯示 ommd 應該在執行 SA-060 任務，但實際 ommd 進程正在處理 SA-212 任務。這導致任務追蹤不準確，可能影響部署和驗收流程。
**Root Cause:** 監控工具 (herdr agent get cwd) 返回錯誤的工作目錄資訊，而 ommd 進程本身正確地在處理 assigned task (SA-212)。
**Scope:** 請 PM 在 backlog 中登錄此缺陷（Source=defect），以便後續分配給適當的角色進行修復。
**Acceptance Criteria:**
1. backlog 中存在 Source=defect 的條目，描述 ommd 監控系統返回錯誤工作目錄資訊的問題
2. 條目包含此問題的證據：agent.get cwd 顯示 SA-212 但分配任務為 SA-060，且 SA-060 worktree 有未提交變更
**Artifact Location:** /home/ubuntu/Workspace/oh-my-moda/docs/bootstrap/ommd-watch.md (2026-12-07 10:11 條目)
**Steps:**
1. 登錄 defect 到 backlog（oh-my-moda/oh-my-moda/docs/requirements/backlog.md），Source=defect
2. 條目標題建議：ommd 監控 pane 返回錯誤工作目錄資訊
3. 條目描述應包含：監控顯示 ommd  agent.get cwd 顯示錯誤工作目錄，導致任務追蹤不準確
4. 登錄後回覆 triage，包含 backlog 條目的位置資訊
**Notes:** 
- 此缺陷不影響 ommd 實際執行的任務（ommd 正確處理 SA-212），僅影響監控與報告系統
- 參考既有缺陷 D-024 也是 ommd-watch 相關問題的登錄範例
- 優先度建議：Medium（不影響核心功能但影響監控準確性）