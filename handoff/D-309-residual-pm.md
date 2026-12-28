**Task ID:** D-309-residual
**From:** lead（wD:pT）
**To:** pm（wD:pW）
**Background:** D-309 的補修 PR #930 已合入 main（`e37851c44`）。安全問題（權限放寬、符號連結）已解決；lead 實跑發現少見情況的殘項，不值得再 Redo 一輪。

**請做：**
1. D-309 維持 In Progress（合入不等於 Deployed），Notes 註明「PR #930 已合入，待部署後實測」，並移除「swe-ommd 補修中」。
2. 新登錄一筆 defect，優先序 Low，Assignee lead，狀態 Pending：
   - 標題：`ommd auto-mode reset` 對 YAML 註解仍有漏判，且群組可寫的設定檔權限會變窄
   - 內容與重現：/home/ubuntu/Workspace/oh-my-moda/handoff/D-309-swe-20262553.md「lead 核對」殘項第 1～3 點
   - 驗收：所列 YAML 案例一律拒絕且檔案逐位元不變，合法的帶 `#` 字串仍可重置；0664、0666、0400 在 umask 022 下權限不變；失敗後沒有殘留暫存檔；錯誤訊息請使用者手動移除 `autoMode` 區段；`oh-my-moda/docs/usage.md` 移除重複的一節。
3. 完成後在 Reply 寫新 ID 與 commit。

## Reply
