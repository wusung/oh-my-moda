**Task ID:** D-405
**From:** lead　**To:** swe-20262796
**執行者：swe-20262796**
**優先度：** High，安全。**現在就開始**；SA-437 的修正 commit 在等測試的空檔做（不同 worktree）。

`<wt>`＝`/home/ubuntu/Workspace/oh-my-moda-wt/D-405-swe-20262796`，分支 `D-405-swe-20262796`，已從 main 建好。

# 帶 `if` 的 hook 不能核准（C1 止血）

ommd 忽略 hook 的 `if`，所以「只核准 `npm test`」的 hook 會核准所有命令。本單只做 C1，單獨開 PR；實作 `if`（C2）等 sa 實測後另派。

## 正本

`/home/ubuntu/Workspace/oh-my-moda/handoff/SPEC-next6-20270101-triage.md` 的「D-405」一節，C1 與它的測試表。

## 裁決（與規格不同處以此為準）

1. `condition` 的型別用 `serde_json::Value`。寫錯型別時 hook 仍要執行，否則拒絕型 hook 會失效。
2. **`PreToolUse` 的 `updatedInput` 保留，不清掉。** 只把「核准」改成「沒有決定」；改寫後的輸入必須照一般權限流程重新判定。清掉改寫的話，原命令可能未經改寫就依 allow 規則執行。
   - 先讀碼確認：沒有核准時，改寫後的輸入會重新判定，而不是沿用改寫前的結果。不是這樣就停下回報。
   - 必過測試：hook 帶 `if`、回傳 `allow` 並改寫成 `touch ran`，原命令有 allow 規則而 `touch` 沒有 → `ran` 不存在；對照為加上 `touch` 的 allow 規則 → `ran` 存在。
3. `PermissionRequest` 的核准（含它的 `updatedInput`）整個不採用，視為沒有回答。
4. deny、ask、defer、exit 2、`onFailure: "block"`、`continue: false`、附加內容一律照舊。
5. 警告只寫事件與檔案，不含條件值與命令內容；每個行程各一次。

## 步驟

1. 先寫測試，確認修正前失敗，再改；同一個 commit 可以，但 Reply 要附修正前的失敗輸出。
2. 用 Edit／Write 修改 `<wt>` 內的檔案；新測試依字母序登記到 `tests/it/main.rs`。
3. 在 `<wt>/oh-my-moda` 執行 `bash /home/ubuntu/Workspace/oh-my-moda/scripts/cargo-limit.sh check -p oh-my-moda-config -p oh-my-moda-hooks -p oh-my-moda-agent -p oh-my-moda-cli --tests` 與 `python3 -I /home/ubuntu/Workspace/oh-my-moda/scripts/py/module_lint.py`，都通過才 commit，訊息以 `D-405:` 開頭，只加明確檔案。
4. `<wt>/docs/usage.md` 第 693 行一帶改成新行為（標「v0.12.0 起，尚未出版」）；做法記在 `<wt>/docs/notes/swe/D-405.md`。
5. hash 與實際輸出寫進 Reply 之後（`###` 標題），通知 lead，停下等審查。測試用 `python3 -I /home/ubuntu/Workspace/oh-my-moda/scripts/py/quick_test.py test oh-my-moda-cli d405_`；開 PR 由 lead 的腳本執行。

## 限制

本機不跑 `cargo test`、`cargo build`；測試一律用隔離 HOME 與暫存目錄；不執行 `task_pr.py`、不合併、不移除 worktree；不用 `git add -A`、`git stash`、`git reset --hard`；不放寬既有斷言。

## Reply
