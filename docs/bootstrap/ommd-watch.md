# OMMD-WATCH — swe-ommd 監控紀錄

監控對象：swe-ommd tab（`wD:tCZ`）內的 ommd pane `wD:pDM`；任務 SA-197（worktree `/home/ubuntu/Workspace/oh-my-moda-wt/SA-197-swe-ommd`，分支 `SA-197-swe-ommd`）。
監控者：Claude Code（wD:pN 所在 session）。規則見 `handoff/OMMD-WATCH-monitor.md`。

格式：時間｜TaskID｜類別｜現象｜證據｜建議歸屬

## 2026-12-05

- 2026-12-05 23:11｜SA-197｜權限訊息矛盾（疑 ommd 缺陷）｜`--permission-prompts auto` 啟動後，每個工具呼叫都印 `Permission auto-approved (--permission-prompts auto): ...：Manual 模式：需逐次核准`——同一行既說 auto-approved，又標「Manual 模式：需逐次核准」，語意矛盾；且啟動時已明確警告 auto 模式全自動、無 sandbox。｜證據：`herdr pane read wD:pDM` 輸出多行同型訊息（cat/sed/grep 皆然）｜建議歸屬：lead（ommd 顯示/權限模式訊息）
- 2026-12-05 23:11｜SA-197｜啟動警告（非缺陷，備查）｜ommd 啟動時警告 user 層 settings.json 兩條 permission rule 語法無法解析（`Bash(git commit -m ' *)'`、`Bash(git -C .../airisclaw commit -m ' *)'` 含未閉合引號），規則不生效。ommd 僅警告未中斷，行為正確；問題在使用者設定檔本身。｜建議歸屬：無（使用者自行修 settings.json）
- 2026-12-05 23:30｜SA-197｜環境異動（非缺陷，備查）｜ommd 於 23:2x 被重啟：改以 `--session-id 00000000-0000-0000-0000-000000000001` 啟動、session 還原，訊息稱「已換上新版 ommd（部署 8a95f74）」；啟動後重新跑 git status／重讀交接單與 REQ-197／main.rs（bare 相關段），等於從頭再探索一次。非 ommd 自行當機（無 panic／錯誤輸出），疑為外部換版流程。｜證據：`herdr pane read wD:pDM` 顯示新 session 啟動段與「已換上新版 ommd（部署 8a95f74）」訊息｜建議歸屬：—（觀察 session 還原後是否重複浪費探索）
- 2026-12-05 23:27｜SA-197｜異常輸出（疑模型／代理迴圈問題）｜ommd 在一連串探索指令後，assistant 回合只輸出「測試丁」三個字、無任何工具呼叫；隨後推進器（事實核對）介入重述下一步，ommd 才繼續探索（grep bare_mode）。非任務相關、無資訊量之輸出，疑為模型迷航或幻覺徵兆。｜證據：`herdr pane read wD:pDM` 於 23:27 顯示 `assistant\n測試丁` 後接推進器訊息｜建議歸屬：lead（ommd 代理迴圈；觀察是否再發生）
- 2026-12-05 23:11｜SA-197｜進度（無異常）｜ommd 依序讀 AGENTS.md、REQ-197、grep 程式碼定位實作點（session.rs、agent.rs、hook.rs、claude_md 相關），全數經 Bash 執行，尚未 Edit、無 commit（`git log` 仍為 dd83ca8，worktree clean）。符合「先探索再動手」階段預期。｜建議歸屬：—
