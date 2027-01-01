**Task ID:** SA-140
**From:** lead　**To:** 下一個空出的 swe（派工時由 lead 指定並建立 worktree，以下簡稱 `<wt>`）
**優先度：** Medium；**SA-384、D-381、D-396 都合入後才派**
**前置：** SA-384、D-381、D-396。

# 外掛宣告的 Claude Code 版本範圍

## 正本

- 規格：`/home/ubuntu/Workspace/oh-my-moda/handoff/SPEC-next6-20270101-triage.md` 的「SA-140／144／145 改寫版」一節（根因、改法、commit 分法、測試表）。
- 條文：`/home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/requirements/sa/` 內的 REQ-131；實測輸出在 `/home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/architecture/SA-140/`。

## 裁決（與規格不同處以此為準）

1. 只做規格中 SA-140 的部分；SA-144、SA-145 另有單。
2. `node-semver` 先查授權，並以 GitHub 的 deps 檢查通過為準；不過就停下回報，不自行寫解析器。
3. 壓縮檔與 `--plugin-url` 來源視為本地來源：照常載入並附註記。
4. 版本不符時，外掛的 `install` 命令一律不可執行。這一項要有「範圍改成相容後會執行」的對照。
5. 範圍字串來自外部，顯示前要過濾控制字元。

## 共同要求

- 開工前確認規格列的函式仍在原位，行號可能已移動。
- 用 Edit／Write 修改 `<wt>` 內的檔案，路徑一律用絕對路徑。
- 每個 commit 前在 `<wt>/oh-my-moda` 執行 `bash /home/ubuntu/Workspace/oh-my-moda/scripts/cargo-limit.sh check -p oh-my-moda-config -p oh-my-moda-agent -p oh-my-moda-cli --tests` 與 `python3 -I <wt>/scripts/py/module_lint.py`，都通過才 commit。只加明確檔案，訊息以 `SA-140:` 開頭。
- 本機不跑 `cargo test`、`cargo build`；測試用 `python3 -I /home/ubuntu/Workspace/oh-my-moda/scripts/py/quick_test.py test <crate> <篩選字>`，項數要大於 0。一律用隔離 HOME 與假憑證。
- 每個「沒發生」的斷言都要有只差一個條件的對照；不放寬既有斷言。
- 使用說明標「v0.12.0 起，尚未出版」；做法記在 `<wt>/docs/notes/swe/SA-140.md`。
- 不執行 `task_pr.py`、不合併、不移除 worktree；不用 `git add -A`、`git stash`、`git reset --hard`。
- 每個 commit 後把 hash 與實際輸出寫進 Reply 之後（`###` 標題），通知 lead，停下等審查。

## Reply

### lead 稽核（2027-01-01）

未派。等 SA-384、D-381、D-396 合入。
