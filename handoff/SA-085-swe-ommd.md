# SA-085-swe-ommd 試跑交接單

**Task ID:** SA-085  
**Source:** backlog（oh-my-moda/oh-my-moda/docs/requirements/backlog.md，SA-085，Pending，Medium，lead (flow line)）  
**REQ:** docs/requirements/sa/REQ-065-doctor-command.md  
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/SA-085-swe-ommd/oh-my-moda  
**Branch:** SA-085-swe-ommd (from main)  
**派工原因:** OMMD-WATCH 閒置處理（D-025 試跑完成，git log main..HEAD 兩筆 commit f60ecf89、3565de15，working tree clean，無錯誤；deployed.json hash＝session bin＝78bf1e5c，無新版本，派下一個試跑任務）  
**派工時間:** 2026-12-16 22:14  
**原任務:** D-025（EditTool missing new_string 測試＋device code flow OAuth 實作，已完成）

## 試跑規則（成果不進系統）
- 做到哪算哪，只改本 worktree
- cargo check、commit 到自己的分支
- 不寫合併單、不改 backlog／changelog、不通知 platform
- 不跨 worktree 修改其他檔案

## 驗收條件（參考 REQ-065）
- AC-065-01：執行 `ommd doctor` 時，系統應輸出版本、提交 hash、平台、安裝路徑等基本資訊，且無錯誤。
- AC-065-02：執行 `ommd doctor` 時，系統應檢查並輸出搜尋功能、自動更新、API 連線、遠端控制、組織政策、訂閱驗證狀態。
- AC-065-03：執行 `CLAUDE_CODE_DISABLE_NONESSENTIAL_TRAFFIC=1 ommd doctor` 時，報告應顯示「Auto-updates: disabled」且不測試 API 連線。
- AC-065-04：報告輸出格式必須與範例一致（每行縮排、標點符號、布林值表示）。
