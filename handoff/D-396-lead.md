**Task ID:** D-396
**From:** lead　**To:** 下一個空出的 swe（派工時由 lead 指定並建立 worktree，以下簡稱 `<wt>`）
**優先度：** Medium；**等 SA-384 與 D-381 合入後才派**
**前置：** SA-384、D-381。

# 不同外掛的同名技能都可用

## 正本

- 規格：`/home/ubuntu/Workspace/oh-my-moda/handoff/SPEC-next6-20270101-triage.md` 的「D-396」一節（改法、測試表、衝突）。
- 條文：`/home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/requirements/sa/` 內 REQ-291 的 AC-291-16b、REQ-311 的 FR-311-03。

## 裁決

1. PM：FR-311-03 只適用同名外掛。推翻 D-092「已安裝的同名技能略過」；裸名 `/名稱` 以命令列給的外掛優先。
2. 依規格分兩個 commit。第 1 個先處理裸名歧義與 `/名稱` 的查找，**第 2 個才解除跨外掛略過**；順序不可顛倒，否則 `/dup` 會落到舊執行路徑，跳過代換與內嵌命令的處理。
3. deny 規則從嚴：裸名規則擋下所有同名技能；allow 只認全名與實際呼叫的名稱。
4. 規格末段「要 sa 補實測」的項目，開工前先看 REQ-291 是否已更新；沒有更新就照括號內的預設。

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

### lead 稽核（2027-01-01）

未派。等 SA-384（PR #1158）與 D-381 合入。
