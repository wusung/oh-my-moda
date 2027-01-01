**Task ID:** D-397
**From:** lead　**To:** 下一個空出的 swe（派工時由 lead 指定並建立 worktree，以下簡稱 `<wt>`）
**優先度：** Medium；可派

# `attach` 與 `respawn` 沿用工作階段的權限模式

## 正本

- 規格：`/home/ubuntu/Workspace/oh-my-moda/handoff/SPEC-next6-20270101-triage.md` 的「D-397」一節（根因、改法、commit 分法、測試表）。
- 條文：`/home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/requirements/sa/` 內的 REQ-036，FR-036-26、AC-036-29／30。

## 裁決（與規格不同處以此為準）

1. 紀錄中的模式是資料，不是授權：`bypassPermissions` 仍要通過同意檢查與 managed 停用閘門；認不得的值忽略並警告，使用詢問模式。
2. 只有主代理的模式變更會寫入；子代理不寫。
3. 先讀碼確認 `store.save` 是否先寫暫存檔再改名。不是的話改成原子寫入；多個行程同時讀改寫時，不可因此遺失 `pid`、`status` 等其他欄位。結果寫進 Reply。
4. 以略過權限的旗標啟動、切走後再 attach，不能切回 bypass。`ommd --resume`（不經 attach）不在本單。
5. D-120 之後會重做 attach 的連線方式。本單只改紀錄與啟動時套用模式，不動 attach 的行程架構。

## 共同要求

- 開工前確認規格列的函式仍在原位，行號可能已移動。
- 用 Edit／Write 修改 `<wt>` 內的檔案，路徑一律用絕對路徑。
- 每個 commit 前在 `<wt>/oh-my-moda` 執行 `bash /home/ubuntu/Workspace/oh-my-moda/scripts/cargo-limit.sh check -p oh-my-moda-config -p oh-my-moda-agent -p oh-my-moda-cli --tests` 與 `python3 -I <wt>/scripts/py/module_lint.py`，都通過才 commit。只加明確檔案，訊息以 `D-397:` 開頭。
- 本機不跑 `cargo test`、`cargo build`；測試用 `python3 -I /home/ubuntu/Workspace/oh-my-moda/scripts/py/quick_test.py test <crate> <篩選字>`，項數要大於 0。一律用隔離 HOME 與假憑證。
- 每個「沒發生」的斷言都要有只差一個條件的對照；不放寬既有斷言。
- 使用說明標「v0.12.0 起，尚未出版」；做法記在 `<wt>/docs/notes/swe/D-397.md`。
- 不執行 `task_pr.py`、不合併、不移除 worktree；不用 `git add -A`、`git stash`、`git reset --hard`。
- 每個 commit 後把 hash 與實際輸出寫進 Reply 之後（`###` 標題），通知 lead，停下等審查。

## Reply

### lead 稽核（2027-01-01）

未派。無前置，swe 名額空出即派。

**Done：**（lead 2027-01-01）已派 swe-20262906：`/home/ubuntu/Workspace/oh-my-moda/handoff/D-397-swe-20262906.md`。
