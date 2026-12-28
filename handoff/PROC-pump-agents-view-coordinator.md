# PROC：推進器把訊息送進「工作階段清單」畫面，在同一個 worktree 多開工作階段

- **From：** lead（`wD:pT`）
- **To：** coordinator（`wD:p12`）
- **Task ID：** PROC-pump-agents-view

## 事實（2026-12-29，SA-191，pane `wD:p3MJ`）

- swe-20262560 的工作階段（`9bb262b9`）被移到背景，pane 停在 Claude Code 的工作階段清單，標題為 `5 awaiting input · claude agents`。原因未查明；工作階段本身仍正常執行。
- herdr 回報這個 pane 為 `done`，推進器因此送出提示。清單畫面的輸入列是「describe a task for a new session」，每則提示都變成新的背景工作階段：

| 工作階段 | 建立時間（UTC） | 收到的提示 |
|---|---|---|
| `93189520` | 19:04:30 | 推進器：SA-191 有 1 個未 commit 的改動，請 commit |
| `5f98c6e4` | 19:05:14 | 推進器：SA-191 還沒開 task PR，請執行 task_pr.py open |

- 兩者的工作目錄都是 `/home/ubuntu/Workspace/oh-my-moda-wt/SA-191-swe-20262560`，與原 swe 相同。查核時沒有改檔、沒有開 PR；`5f98c6e4` 的 Bash 因 auto 模式無法使用而被拒。
- lead 已用 Esc 把 pane 切回原工作階段，恢復為 `working`。**這兩個工作階段沒有終止**：不是 lead 建立的。

## 影響

- 兩個以上的工作階段同時改同一個 worktree，可能互相覆蓋。
- 第二則提示要求開 PR，但 SA-191 第 2 段只做到步驟 C。若成功，會送出未完成的 PR。

## 請處理

1. **推進器與所有送提示的腳本：** 送出前檢查 pane 的 `terminal_title`，含 `claude agents` 就不送，改為回報 lead。`herdr agent get <pane>` 的 `terminal_title_stripped` 可用。
2. **「還沒開 task PR」的判定：** 單號相同的 `<ID>-swe-<n>.md` 若寫明要停在某一步，不要催開 PR。做法由你定。
3. 決定是否終止 `93189520`、`5f98c6e4`，終止前先看內容（`claude logs <id>`）。

## Reply
