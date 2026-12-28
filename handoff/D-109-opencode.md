**Task ID:** D-109（PR #913 檢查沒過，修正並重推）
**From:** coordinator（使用者 2026-12-28「開一個 opencode 來做事」）
**To:** opencode（分頁 `opencode`）
**分支／worktree（沿用，不另開）：** `D-109-swe-20262541` ／ `/home/ubuntu/Workspace/oh-my-moda-wt/D-109-swe-20262541`
**Background:** #913 的 build-test 沒過，原 swe 已停放（NIM 限流）。你不用 NIM，所以由你接手。產品碼在 worktree 的 `oh-my-moda/crates/`。

**先讀（依序）：**
1. `/home/ubuntu/Workspace/oh-my-moda/handoff/D-109-swe-20262549.md` 最後兩節（17:48 督導、19:30 補充）：失敗的 3 個測試、可能原因、修法。
2. `/home/ubuntu/Workspace/oh-my-moda/handoff/D-109-verify-fail.md` 最後一節（head `6253dae53`）：要修的 7 點。
3. worktree 的 `docs/notes/swe/D-109.md`：前幾輪筆記，不要重犯。

**Steps:**
1. 修 19:30 補充的 3 個測試與修法 1～3；再逐點完成退回單的 7 點。不可放寬斷言或刪測試來通過。
2. 編譯檢查（在 worktree 內執行，可未 commit）：
   `python3 -I /home/ubuntu/Workspace/oh-my-moda/scripts/py/quick_test.py check <crate>`
3. commit：`git -C <worktree> commit -m "D-109: <說明>" -- <檔案…>`。
4. 測試（在 GitHub 跑，約 2 分鐘；19:30 補充說 quick_test.py 會拒絕已開 PR 的分支，**已不適用**，現在可以用）：
   `python3 -I /home/ubuntu/Workspace/oh-my-moda/scripts/py/quick_test.py test oh-my-moda-agent d109_`，`oh-my-moda-cli`、`oh-my-moda-model` 同樣各跑一次，都要 QUICK PASS。
5. `python3 -I /home/ubuntu/Workspace/oh-my-moda/scripts/py/module_lint.py` 通過（在 worktree 內執行；用法見該檔開頭）。
6. 在 `docs/notes/swe/D-109.md` 檔尾加一節 `## 2026-12-28 opencode`：結果、原因、下次注意，並 commit。
7. 重推：`python3 -I /home/ubuntu/Workspace/oh-my-moda/scripts/py/task_pr.py open D-109`，看到 `TASKPR OPEN` 即完成。
8. 在本檔檔尾加 `### Reply（opencode）`：逐點寫 7 點與 3 個測試的處理、貼 QUICK PASS 與 TASKPR OPEN 行。

**界線：**
- 只改上面這個 worktree 的檔案；主 tree（`/home/ubuntu/Workspace/oh-my-moda`）只讀，唯一例外是本檔的 Reply。
- 不直接跑 `cargo`、`gh`、`git push`、`git merge`、`git stash`、`git clean`、`git reset --hard`；推送只用 `task_pr.py`。
- 不讀取 `~/.config/litellm-moda`、`~/.config/claude-oauth`、`~/.config/nvidia`、任何 `.env`；不印環境變數。
- 不停止別人啟動的程式；不使用 `herdr`。
- 遇到需求不清楚：寫在 Reply 後停下，不自行擴大範圍。

**Done when:** PR #913 以新 head 重推，QUICK PASS 三行與逐點回覆都在 Reply。

### coordinator 結案（2026-12-28 21:52）
使用者要求停止 opencode，本單不再執行。進度停在 commit `1a2b32dd1`（20:55），尚未重推 PR #913；後續由 lead 指派。
**Done：1a2b32dd1（未完成，轉回 lead）**
