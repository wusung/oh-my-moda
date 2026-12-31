**Task ID:** SA-395
**PR:** #1027 https://github.com/wusung/oh-my-moda/pull/1027
**分支：** SA-395-swe-20262680
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/SA-395-swe-20262680
**Head：** 781f3c4d99f280b02d2d783265a1f91b8755a264
**標題：** 遠端控制可使用工具，由主機前的使用者逐次核准
**開立：** task_pr.py 2026-12-30 09:23:21（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
SA-395 第 3 批：`--remote-control` 的會話可以使用工具，由主機終端機前的使用者開放並逐次核准（REQ-047 FR-047-05～11）。

## 行為變更
- 遠端會話可以使用 Bash、Edit、Glob、Grep、Read、Write。預設關閉；主機使用者在伺服器的終端機輸入 `allow <連線編號>` 之後才提供。
- 每次呼叫都在主機的終端機顯示內容，以 `y <請求編號>` 執行或 `n <請求編號>` 拒絕。遠端會看到正在等待核准，以及沒有執行的原因。
- `stop <連線編號>` 關閉工具，並停止進行中的回覆與命令。
- 伺服器的標準輸入或輸出不是終端機時，工具一律不執行，並告知遠端原因。
- 沒有開放工具時，遠端對話的行為不變。

## 安全設計
- **遠端不能核准**：只解讀伺服器終端機的輸入。回答必須帶請求編號，編號不重複使用，先前輸入的 `y` 不會核准後來的請求。
- **一定會詢問**：設定 `AgenticLoop::local_approver` 後，執行工具前一定先問它，權限閘門只能拒絕。`allow` 規則、`acceptEdits`、`auto`、`bypassPermissions`、`--permission-prompts auto` 與 hook 的 `allow` 都不能略過；遠端會話另外清除這些設定。
- **收緊的設定照常生效**：deny 規則、受管設定、hook 的拒絕、`plan`、`dontAsk`、`--tools`、`--disallowed-tools`、`--restricted` 與沙箱。被擋下的呼叫不詢問。資料夾信任在伺服器啟動時判定，沒有改變。
- **顯示安全**：遠端的訊息與工具參數，控制字元改成可見的寫法，換行後的文字一律縮排，不能冒充控制台的文字。
- **取消**：斷線、對話被接管、`stop`、終端機輸入結束，以及 5 分鐘沒有回答，都會撤回請求，之後核准也不執行。
- **不延續**：開放只對一條連線的一段對話有效；重新連線、`/clear` 或伺服器重新啟動後都要重新開放。

## 不在本次的範圍
- MCP、Skill、Agent、WebFetch、Memory、TodoWrite、worktree 與計畫模式工具，以及在背景執行的 Bash。它們會自行詢問終端機、另開迴圈，或共用整個行程的狀態。
- 遠端會話的系統提示與 CLAUDE.md。
- `-p` 用戶端使用工具：每次都是新的連線，只送一則訊息，來不及開放。

## 測試
- `sa395_remote_tools`：以 PTY 執行伺服器，檢查核准、拒絕、無終端機、預設關閉、略過核准的設定、deny、`plan`、控制字元、取消、停止命令與背景執行。
- 單元測試：代理迴圈的放行點、控制台、設定收緊與連線讀取。
- 「沒有執行」的斷言以檔案是否建立為準，並附上會執行的對照。

🤖 Generated with [Claude Code](https://claude.com/claude-code)

**已合入：** PR #1027 b6569dcb9eedd8f8af21ff292943401144cef876（pr_merge.py）
