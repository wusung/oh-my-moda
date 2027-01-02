**Task ID:** D-403
**From:** lead　**To:** 下一個空出的 swe（派工時由 lead 指定並建立 worktree，以下簡稱 `<wt>`）
**優先度：** Medium，小單；SA-416 合入後派（同改 `connection.rs`）
**前置：** SA-416。

# MCP stdio 伺服器的單行輸出加上大小上限

## 正本

- 規格：`/home/ubuntu/Workspace/oh-my-moda/handoff/SPEC-next6-20270101-triage.md` 的「D-403」一節（根因、改法、commit 分法、測試表）。
- 條文：`/home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/requirements/backlog.md` 的 D-403 一列。

## 裁決（與規格不同處以此為準）

1. stdout 上限 16 MiB，超過就中止該伺服器的連線並回報原因；不開設定，不自動重啟。
2. stderr 每行只留前 4 KiB，其餘丟棄，但要繼續讀到換行，不可停止排水。
3. 讀取時就要限制，不可先整行讀進記憶體再檢查長度。
4. 錯誤訊息不含伺服器送來的內容。
5. 關閉 stdin 後子行程不結束時，確認現有的收尾流程會終止它；沒有就補上，並加測試（stub 忽略 stdin 關閉）。

## 共同要求

- 開工前確認規格列的函式仍在原位，行號可能已移動。
- 用 Edit／Write 修改 `<wt>` 內的檔案，路徑一律用絕對路徑。
- 每個 commit 前在 `<wt>/oh-my-moda` 執行 `bash /home/ubuntu/Workspace/oh-my-moda/scripts/cargo-limit.sh check -p oh-my-moda-mcp -p oh-my-moda-agent -p oh-my-moda-cli --tests` 與 `python3 -I <wt>/scripts/py/module_lint.py`，都通過才 commit。只加明確檔案，訊息以 `D-403:` 開頭。
- 本機不跑 `cargo test`、`cargo build`；測試用 `python3 -I /home/ubuntu/Workspace/oh-my-moda/scripts/py/quick_test.py test <crate> <篩選字>`，項數要大於 0。一律用隔離 HOME 與假憑證。
- 每個「沒發生」的斷言都要有只差一個條件的對照；不放寬既有斷言。
- 使用說明標「v0.12.0 起，尚未出版」；做法記在 `<wt>/docs/notes/swe/D-403.md`。
- 不執行 `task_pr.py`、不合併、不移除 worktree；不用 `git add -A`、`git stash`、`git reset --hard`。
- 每個 commit 後把 hash 與實際輸出寫進 Reply 之後（`###` 標題），通知 lead，停下等審查。

## Reply

### lead 稽核（2027-01-01）

未派。等 SA-416 合入。

### lead（2027-01-02）

**Done：** #1209 的差異不含 `connection.rs`，解除前置並派出：`/home/ubuntu/Workspace/oh-my-moda/handoff/D-403-swe-20263080.md`。
