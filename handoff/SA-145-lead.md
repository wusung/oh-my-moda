**Task ID:** SA-145
**From:** lead　**To:** 下一個空出的 swe（派工時由 lead 指定並建立 worktree，以下簡稱 `<wt>`）
**優先度：** Medium；**SA-384 合入後才派**

# `ommd plugin validate` 列出外掛會提供與執行的內容

## 正本

- 規格：`/home/ubuntu/Workspace/oh-my-moda/handoff/SPEC-next6-20270101-triage.md` 的「SA-140／144／145 改寫版」一節（根因、改法、commit 分法、測試表）。
- 條文：`/home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/requirements/sa/` 內的 REQ-136；實測輸出在 `/home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/architecture/SA-140/`。

## 裁決（與規格不同處以此為準）

1. 只做規格中 SA-145 的部分。開工前先看 REQ-136 的 AC-136-01／03／05 是否已更新；與規格矛盾時，以實測輸出為準並回報。
2. `Hosts:` 本單只列從 http hook 與 MCP 網址取得的主機。推導規則未測的部分不輸出，也不要猜。
3. 環境變數與 header 只列名稱，不列值；網址去掉帳密。測試要用假的值逐一確認不出現在 stdout 與 stderr。
4. `validate` 只讀檔：不執行、不連線、不讀外掛目錄以外的檔案（含外指的符號連結）。

## 共同要求

- 開工前確認規格列的函式仍在原位，行號可能已移動。
- 用 Edit／Write 修改 `<wt>` 內的檔案，路徑一律用絕對路徑。
- 每個 commit 前在 `<wt>/oh-my-moda` 執行 `bash /home/ubuntu/Workspace/oh-my-moda/scripts/cargo-limit.sh check -p oh-my-moda-config -p oh-my-moda-agent -p oh-my-moda-cli --tests` 與 `python3 -I <wt>/scripts/py/module_lint.py`，都通過才 commit。只加明確檔案，訊息以 `SA-145:` 開頭。
- 本機不跑 `cargo test`、`cargo build`；測試用 `python3 -I /home/ubuntu/Workspace/oh-my-moda/scripts/py/quick_test.py test <crate> <篩選字>`，項數要大於 0。一律用隔離 HOME 與假憑證。
- 每個「沒發生」的斷言都要有只差一個條件的對照；不放寬既有斷言。
- 使用說明標「v0.12.0 起，尚未出版」；做法記在 `<wt>/docs/notes/swe/SA-145.md`。
- 不執行 `task_pr.py`、不合併、不移除 worktree；不用 `git add -A`、`git stash`、`git reset --hard`。
- 每個 commit 後把 hash 與實際輸出寫進 Reply 之後（`###` 標題），通知 lead，停下等審查。

## Reply

### lead 稽核（2027-01-01）

未派。等 SA-384（PR #1158）合入。

**前置解除（2027-01-01）：** #1158 已合入（`cc27c31917e1`），可派，只缺名額。

**Done：** 已派 `/home/ubuntu/Workspace/oh-my-moda/handoff/SA-145-swe-20262984.md`。
