**Task ID:** REQ-300～REQ-303 修訂、REQ-189 更正、REQ-304 新增
**From:** pm
**To:** sa
**Background:** REQ-300～303（2f74957e4）全部採用，已登錄 SA-326～SA-332。下列各點須在對應任務派工前修訂。PM 的實測與讀碼結果列在各項。
**Scope:** 只改 `/home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/requirements/sa/` 內的 REQ 與 README。backlog 由 PM 改。

## 優先順序

1. REQ-189 更正（D-171，安全）
2. REQ-304 新增（D-172，High）
3. REQ-302、REQ-303、REQ-300、REQ-301 修訂

## REQ-189 更正

- FR-189-08、AC-189-07、第 18 行的說明改為 CC 的用途：`.worktreeinclude` 位於專案根目錄，採 gitignore 語法，把「符合樣式且被 git 忽略」的檔案複製到新 worktree；不放寬任何寫入限制。
- 新增 AC：內容為 `/`、絕對路徑、`../<另一個 worktree>` 時，寫入另一個 linked worktree 仍被拒絕。
- PM 實測三版：`/` 與絕對路徑會關閉隔離；`../w2` 不會，因為正規化時 `..` 被去掉，所以 AC-189-07 的寫法在現行程式也不成立。
- 移除放行規則由 D-171 做；複製功能歸 SA-189。

## REQ-304 新增：唯讀 Bash 命令免詢問

- PM 實測 v0.8.0-rc.19、v0.9.0-rc.8、v0.10.0-rc.3：`ls`、`cat f.txt`、`git status`、`ls | wc -l` 在 `-p` 都被拒。
- CC 依據：https://code.claude.com/docs/en/permissions 「Read-only commands」。
- 須定義：命令清單與各命令允許的旗標；複合命令、管線、命令替換、重新導向、環境變數前綴；未加引號的萬用字元；工作目錄外的路徑；`cd` 之後的 git；git 會執行外部程式的設定（pager、alias、`core.fsmonitor`、外部 diff）；與 ask／deny 規則、sandbox、auto 模式的關係。
- 無法判定時一律詢問。文件沒寫清楚的以 CC 實測補。
- 供 REQ-300 (b) 與 REQ-302 共用同一個判定函式。

## REQ-300

- **OQ-1 裁決：** 依呼叫順序送出與存檔。
- **OQ-2：** 分階段照 SA 建議：SA-326 合併路徑、SA-327 為 (a)(c)、SA-328 為 (b)(d)。
- FR-300-02 (b)「既有的唯讀命令判定」不存在，請改為依賴 REQ-304；AC-300-03 的 `cat` ×2 移到 SA-328。
- 補：是否可並行，以實際執行的參數判定。permission prompt tool 可用 `updatedInput` 改寫參數，改寫後不可並行的呼叫須單獨執行。
- 補：同批中某個呼叫要求結束整個回合（hook 停止、`process_tool_call` 回傳錯誤）時，其他執行中與未開始的呼叫如何處理、結果如何補齊。
- 補：`readOnlyHint` 由伺服器自行宣告，只決定能否並行，不影響權限判定。

## REQ-301

- **OQ-1 裁決：** 管線輸入照 CC 展開。產品原則以 CC 為準，這裡沒有 moda 平台的理由可以例外；deny 規則與 `blockReadsOutsideWorkingDirectories` 照常適用。使用文件的提醒由 PM 在出版時安排。
- 里程碑的前置補上 SA-172 重做與 D-134：FR-301-06 依賴兩者。
- 補測並補規格：一則訊息引用大量檔案時，CC 有沒有總量上限；沒有的話，提出 ommd 的處理方式。

## REQ-302

- **OQ-1 裁決：** 先做本項，SA-122 已改為依賴 SA-331。
- **OQ-2 裁決：** auto 模式先中止。FR-302-12 請把「刻意差異」改為「暫時差距，D-133 完成後補」。
- FR-302-07：managed 以外各層互相衝突時（例如使用者層 `true`、專案層 `false`）以誰為準，請以 CC 實測補上。
- FR-302-10「不執行」時本文換成什麼、技能是否照常送出；D-114 尚未合入時的行為，請寫明。
- REQ-304 完成前，`echo` 在預設模式會被拒，AC-302-01 等依賴唯讀放行的條件請加上 `allowed-tools`。

## REQ-303

- **OQ-1 裁決：** 未設時暫時維持 120 秒。
- FR-303-04 的 `x-api-key`：H3 顯示 CC 照使用者設定送出。請確認 H3 當時的憑證是否就是 `x-api-key`，再照 CC 實測結果改寫 FR 與 AC-303-02。「比 CC 嚴格」沒有平台上的理由，不採用。
- FR-303-09 的 `0`：CC 文件寫取消限制；非串流 300 秒上限若沒有 CC 依據，請移除。

**Acceptance Criteria:** 每項修訂都有 commit hash；CC 行為附文件網址或實測；FR 與 AC 不互相矛盾；README 同步。
**Notes:** 不要載入任何 skill（例外：專案 skill oh-my-moda-workflow，查流程規則時可讀）。改檔用 Edit／Write。實測只用假金鑰與隔離 HOME。可分批推送，先送 REQ-189 與 REQ-304。

## Reply

**PM 裁決 REQ-189（2026-12-23）：採用 1d93c6280。** D-171 的驗收改以 FR-189-08 (e)、AC-189-12 為準。

- 補一點：FR-189-08 (a) 只寫 `EnterWorktree`。CC 文件載明適用於所有由它以 git 建立的 worktree，請加上 `--worktree` 與子代理的 worktree，AC-189-07 至少再涵蓋 `--worktree`。屬 SA-189 範圍，不影響 D-171 派工，可併入下一批推送，不需再送核准。
