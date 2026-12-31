# D-046 退回：PR #1061 的 CI build-test 失敗

**Task ID:** D-046
**From:** lead
**分類：** 實作缺陷
**PR：** #1061（head `11c75c693`），run 52875606437
**Worktree：** /home/ubuntu/Workspace/oh-my-moda-wt/D-046-swe-20262724（沿用原分支 `D-046-swe-20262724`）

## 原因

會話目錄還不存在時（第一次使用），`--session-id` 會以 `Error: session store error: No such file or directory` 結束。原本的 `load_or_create` 會先以 `ensure_dir_700` 建立目錄，改寫後略過了這一步。CI 約 150 項失敗，已看過的訊息都是這一種。

D-046 自己的測試先建好了目錄，所以沒有發現。

## 修正

lead 已備好修正檔 `/tmp/lead-046/fix.patch`：寫入會話紀錄前先建立目錄，並補一項「目錄不存在」的測試。編譯檢查與 module_lint 已通過，測試還沒跑。

## Steps

1. Read `/home/ubuntu/Workspace/oh-my-moda-wt/D-046-swe-20262724/docs/notes/swe/D-046.md`。
2. 用 Bash 工具執行 `git -C /home/ubuntu/Workspace/oh-my-moda-wt/D-046-swe-20262724 apply --index /tmp/lead-046/fix.patch`，不要再改其他產品碼。證據：`git status --short` 只有 2 個檔。
3. 用 Edit 工具在 `/home/ubuntu/Workspace/oh-my-moda-wt/D-046-swe-20262724/docs/notes/swe/D-046.md` 檔尾追加一節：原因、修正、教訓（改寫建立流程時，要核對原函式的每個步驟；測試要涵蓋目錄不存在的情況）。
4. 在 `/home/ubuntu/Workspace/oh-my-moda-wt/D-046-swe-20262724/oh-my-moda` 執行 `python3 -I /home/ubuntu/Workspace/oh-my-moda/scripts/py/quick_test.py check oh-my-moda-cli`，在 worktree 根目錄執行 `python3 -I scripts/py/module_lint.py | tail -1`。都通過才 `git add <明確檔案路徑>` 並 commit，訊息以 `D-046:` 開頭。
5. 依序執行 `python3 -I /home/ubuntu/Workspace/oh-my-moda/scripts/py/quick_test.py test oh-my-moda-cli <過濾字>`：`d046_`、`d124_`、`d235_`、`d243_`、`d251_`、`d311_`、`d316_`、`sa040_`、`sa335_`、`sa347_`。這些在 CI 失敗過，要全部通過，項數都要大於 0。
6. 全部通過後執行 `python3 -I /home/ubuntu/Workspace/oh-my-moda/scripts/py/task_pr.py open D-046 --title "被拒絕的 --session-id 不再標記為最近使用" --body-file -` 重推。說明沿用 PR #1061 原本的內容，補上這次的原因、修正與第 5 步每組的 run 編號與項數。
7. 有任何一組失敗就停下，在 Reply 貼 `panicked at` 之後的內容。不改測試斷言。

## Reply
