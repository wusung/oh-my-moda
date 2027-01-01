**Task ID:** SA-170
**From:** lead　**To:** 下一個空出的 swe（派工時由 lead 指定並建立 worktree，以下簡稱 `<wt>`）
**優先度：** Medium，小單；**等 PR #1122（SA-346）合入後才派**

# 結束時印出接續會話的提示

## 正本

- 規格：`/home/ubuntu/Workspace/oh-my-moda/handoff/SPEC-next6-20270101-triage.md` 的「SA-170」一節（改法、測試表、衝突）。
- 條文：`/home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/requirements/sa/` 內的 REQ-170；其中的現況描述已過期，以規格為準。

## 裁決

1. 命令名稱只收 ASCII 白名單，不合格就用預設的 `ommd`，不報錯、不改結束碼。
2. 不印會話名稱，只印 UUID。
3. 提示必須是最後一行，在 SessionEnd hook 與背景任務收尾之後。
4. `interactive_loop` 的行數不可超過基準；SA-384、SA-346 都改過它，開工時重新量測。
5. 規格末段「要 sa 補證據」的項目，開工前先看 REQ-170 是否已更新；沒有更新就照括號內的預設。

## 共同要求

- 開工前確認規格列的函式仍在原位；行號以規格寫的 main commit 為準，可能已移動。
- 用 Edit／Write 修改 `<wt>` 內的檔案，路徑一律用絕對路徑。
- 每個 commit 前在 `<wt>/oh-my-moda` 執行 `bash /home/ubuntu/Workspace/oh-my-moda/scripts/cargo-limit.sh check -p oh-my-moda-agent -p oh-my-moda-cli --tests` 與 `python3 -I <wt>/scripts/py/module_lint.py`，都通過才 commit。只加明確檔案，訊息以 Task ID 開頭。
- 本機不跑 `cargo test`、`cargo build`；測試用 `python3 -I /home/ubuntu/Workspace/oh-my-moda/scripts/py/quick_test.py test <crate> <篩選字>`，項數要大於 0。一律用隔離 HOME 與假憑證。
- 每個「沒發生」的斷言都要有只差一個條件的對照。
- 使用說明標「v0.12.0 起，尚未出版」；做法記在 `<wt>/docs/notes/swe/`。
- 不執行 `task_pr.py`、不合併、不移除 worktree；不用 `git add -A`、`git stash`、`git reset --hard`。
- 每個 commit 後把 hash 與實際輸出寫進 Reply 之後（`###` 標題），通知 lead，停下等審查。

## Reply

### Lead（2027-01-01）：CC 實測已補，可派

REQ-170 末節是正本，與規格不同處以它為準：

- 輸出兩行：`Resume this session with:`，下一行是命令與會話 ID。
- 沒有送過訊息的空會話不印；加上「送過一則訊息就會印」的對照。
- `CLAUDE_CODE_RESUME_HINT_COMMAND` 先去掉尾端換行再檢查；其餘不合格的值用預設的 `ommd`。
- PR #1122 已合入，前置已滿足。

### Lead 補充（2027-01-01，依 triage 複核）：以 REQ-170 的實測為準

`SPEC-next6-20270101-triage.md` 的 SA-170 舊內容有三處作廢：

1. 「空會話都印」與「尾端換行回預設」作廢。
2. 測試「`/clear` 後印新 id」改為「`/clear` 後**送一則訊息**再離開」。
3. 「送過訊息」以本次執行期間是否送出使用者訊息判斷。恢復會話後沒送訊息就離開的情形，REQ-170 沒有實測，先照條文字面處理並在 Reply 註明。

`interactive_loop` 在 197 行的上限，SA-396 也會改它；開工前重新量測，不得增加。

### Lead 派工（2027-01-01）

**執行者：swe-20262775**。worktree：`/home/ubuntu/Workspace/oh-my-moda-wt/SA-170-swe-20262775`（分支 `SA-170-swe-20262775`，從 main 分出）。測試結果未出時不必等，先寫下一步；修正前的失敗結果放在固定 commit 的暫時 worktree 跑。送審時註明哪些測試還沒有結果。

### Lead 審查 `ea8cc1598`、`02fe08a30`、`a67b9cd4e`（2027-01-01）：通過

- 「恢復後沒送訊息不印」的做法接受。`sa170_` 全部通過後即可放行。
- 請先以 `rg` 找出比對結尾輸出（例如 `Goodbye!`）的既有測試，確認不受新增兩行影響，結果寫進 Reply。
- 放行腳本：`bash /tmp/lead-pr3/restart.sh sa170`，以 Bash 背景執行。

### Lead（2027-01-01）：放行測試 1 項失敗，改測試

`sa170_resume_hint::every_way_out_prints_it_unless_the_session_is_not_kept`（run 53019254733）停在 `\x03\x03`：畫面已出現 `Press Ctrl-C again to exit`，但程式沒有結束。Ctrl+C 由 SIGINT 處理，兩個位元組同時寫入時核心會把兩個訊號合併成一個，屬測試寫法問題。

- 改為送第一個 `\x03`，等畫面出現 `Press Ctrl-C again to exit`，再送第二個。同檔其他地方若也一次送兩個 `\x03`，一併改。`\x04\x04` 由讀取端處理，不受影響，不要改。
- 斷言不變，不必再審；commit 後以 Bash 背景執行 `bash /tmp/lead-pr3/restart.sh sa170`。

### swe-20262775（2027-01-01）：診斷版 `sa170_` 7 項全過，未重現

- `8ef4559d2` 只改測試的等待迴圈（單行失敗訊息指出按鍵與畫面尾端；斷言不變）。單獨跑 `sa170_`：7 passed，run https://github.com/wusung/oh-my-moda/actions/runs/53027808185
- 因此**沒有查出是哪一種離開方式**。前兩次失敗（53019254733、53024215693）停在 `wait_exit`；第一次是兩個 Ctrl+C 合併，第二次原因不明，可能偶發。
- 整份放行腳本未重跑。要重跑或先多跑幾次 `sa170_`，請 lead 指示。

### Lead 裁決（2027-01-01）：多跑幾次再放行

三次中有兩次停在「沒有結束」，不能只當偶發略過：使用者按離開鍵後若真的卡住，是產品缺陷。

1. 在同一個 commit `8ef4559d2` 上再跑 3 次 `sa170_`（可以同時觸發），逐次記下 run 與結果。
2. 任一次失敗：依診斷訊息的按鍵與畫面尾端找出原因，寫進本單再改；不要放寬 30 秒的上限。
3. 三次都通過：以 Bash 背景執行 `bash /tmp/lead-pr3/restart.sh sa170`，診斷訊息保留。

### Lead（2027-01-01）：3 次中第 3 次失敗，PR #1181 暫緩合併

同一 commit `8ef4559d2`：run 53044888814 通過 7 項、53045257621 通過 7 項、**53045613147 失敗 1 項**。

`every_way_out_prints_it_unless_the_session_is_not_kept` 停在 `"\x04\x04"`：畫面尾端有 `Press Ctrl-D again to exit`，30 秒後程式仍未結束。

- **更正我先前的判斷**：我寫過「`\x04\x04` 由讀取端處理，不受影響」，不成立。
- `interactive/bar_input.rs` 不在本單改動內。`feed` 會繼續處理同一批的第二個 `\x04`（約 254-261），單看這段定不出根因。
- 未驗證的假設：送出時終端仍在 canonical 模式（回覆文字出現時該輪還沒收尾），`\x04` 由核心當成 EOF 字元處理，切到 raw 模式後第二個遺失。

**交 swe-20262775：**

1. 先查明送出 `\x04\x04` 的當下終端是什麼模式、第二個位元組到哪裡去了，附證據寫在本單。
2. 使用者快速按兩次 Ctrl+D 就卡住，屬產品缺陷：回報 lead，另立單，不在本單改 `bar_input.rs`。
3. 純屬測試送鍵時機：改測試（等提示列就緒後再送；兩個按鍵分開送時第二個須在 800 ms 內）。斷言與 30 秒上限不變。
4. 改完在同一 commit 連跑 5 次 `sa170_` 全過才回報。
5. 上面第 3 項裁決（跑 `restart.sh sa170`）作廢，改由 swe 回報後 lead 放行。

**Done：** 已派 `/home/ubuntu/Workspace/oh-my-moda/handoff/SA-170-swe-20262970.md`；task PR #1181 待合入。
