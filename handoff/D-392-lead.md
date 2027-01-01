# D-392：`Glob` 的 `path`、依修改時間排序、100 筆上限

**From:** lead　**To:** （派工時填）　**Date:** 2027-01-01　**優先級：** Medium（有安全面）
**執行者：** （派工時填）
**前置：** SA-415 合入 main。先於 D-393 PR 2 與 SA-050 第 3 批。
**Worktree：** （派工時建立，以下簡稱 `<wt>`）

## 目標

`Glob` 目前忽略 `path`，也沒有排序與上限。照 Claude Code 補上，並讓所有權限判斷都看「實際搜尋的位置」，不只看 `pattern`。

- **規格：** `/home/ubuntu/Workspace/oh-my-moda/handoff/SPEC-next6-20270101-triage.md` 的「D-392」一節，以它為準。
- 條文：`/home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/requirements/sa/REQ-250-cc-all-tools.md` 的 FR-250-05-01～04。

## 裁決

1. 三條錯誤情況（`path` 不是字串、有 `path` 時 `pattern` 為絕對或 `~`、第一個萬用字元之後含 `..`）照規格拒絕。
2. `Glob(pattern:)` 規則同時比對 `written()`。
3. 不列目錄；sa 補測 Claude Code，結果不同時 lead 會寫在本單末尾。
4. **第一個 commit 不可拆：** 共用函式、閘門、工具必須同時改。只改工具會讓 `path` 繞過 deny 規則與外部讀取限制。
5. **順序固定：** 先過濾 `HiddenPaths` 與讀取圍欄，再計數、排序、截斷。順序反過來就能由筆數與提示試出被擋的檔名。
6. 共用函式要讓 `Grep` 省略 `path` 時也能直接使用（D-393 PR 2），本單不改 `Grep` 的行為。

## 步驟

1. 四個 commit 依規格順序，每個完成後通知 lead 審查，等待期間可接著做。第一個 commit 要連同「`path` 指向外部」與「`pattern` 指向外部」結果相同的測試一起送審。
2. 每個 commit 前，在 `<wt>/oh-my-moda` 執行 `bash /home/ubuntu/Workspace/oh-my-moda/scripts/cargo-limit.sh check -p oh-my-moda-config -p oh-my-moda-agent -p oh-my-moda-cli --tests` 與 `python3 -I <wt>/scripts/py/module_lint.py`，都通過才 commit。只加明確檔案，訊息以 `D-392:` 開頭。
3. 測試一律用 `python3 -I /home/ubuntu/Workspace/oh-my-moda/scripts/py/quick_test.py test <crate> <篩選字>` 在 GitHub Actions 執行，項數要大於 0。本機不跑 `cargo test`、`cargo build`。
4. 測試用隔離 HOME 與暫存目錄，外部檔案也放在暫存目錄內。
5. 使用說明標「v0.12.0 起，尚未出版」，寫明不相容事項。做法記在 `<wt>/docs/notes/swe/D-392.md`。
6. commit 與實際輸出寫進 Reply 之後（`###` 標題）。

不執行 `task_pr.py`、不合併、不移除 worktree；不用 `git add -A`、`git stash`、`git reset --hard`。開 PR 由 lead 放行。

## Reply

**Done：**（lead 2027-01-01）PR #1198（含 D-394）review PASS，等合併；判定單 `/home/ubuntu/Workspace/oh-my-moda/handoff/PR-1198-review.md`。

### Lead 補充（2027-01-01）：併入 D-394

`*.txt` 這類沒有目錄的樣式，在 Claude Code 會遞迴比對子目錄，ommd 不會。放在本單第二個 commit 之前，單獨一個 commit。遞迴後列舉的範圍變大，`HiddenPaths` 與讀取圍欄的測試要含子目錄中的 deny 檔案。細節以 sa 的補測為準，結果會寫在本單末尾。

### Lead（2027-01-01）：sa 實測結果已寫入 REQ-250 FR-250-05-05（d66473482）

- `*.txt` 會遞迴到任意深度、包含隱藏檔、不列目錄。
- `deny Read` 的檔案要從結果濾掉；`path` 指向 deny 的目錄時直接拒絕。沙箱的 `denyRead` 不影響 Glob。
- 與本單先前寫法不同時，以 REQ-250 為準。

## Reply

### lead 稽核（2027-01-01）

未派。等 SA-415（PR #1142）合入。

### Lead（2027-01-01）：swe-ommd 已接手，前置未滿足，先不改程式

歸屬不變，不派給 swe-N。#1142（SA-415）合入 main 前不改程式；合入後在 worktree 併 main，再依本單實作。
