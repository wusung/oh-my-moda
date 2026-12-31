# D-232、D-331：兩個小修正（修補檔已寫好）

**From:** lead（wD:pT）
**To:** swe-ommd（wD:pDM）
**Date:** 2026-12-31
**Priority:** Low。**先做完 D-340**，再依序做 D-331、D-232。

兩項各自一個 worktree、一個 commit，不要混在一起。修補檔由 lead 產生，已確認可套用在 main，但**還沒有編譯過**。

| 順序 | 任務 | worktree | 修補檔 | check |
|---|---|---|---|---|
| 1 | D-331 | `/home/ubuntu/Workspace/oh-my-moda-wt/D-331-swe-20262798` | `/tmp/lead-fix2/d331-depth.patch` | `oh-my-moda-agent` |
| 2 | D-232 | `/home/ubuntu/Workspace/oh-my-moda-wt/D-232-swe-20262797` | `/tmp/lead-fix2/d232-wrap.patch` | `oh-my-moda-cli` |

- **D-331：** `CLAUDE_CODE_MAX_SUBAGENT_SPAWN_DEPTH=+2` 要視為無效，用預設 3（REQ-332 FR-332-26）。
- **D-232：** 列恰好填滿時，後面的空白在下一列佔一欄（REQ-315 FR-315-06、AC-315-20）。只改內文、清單、引用與 HTML 的折行；表格與程式碼不變。

## 每一項的步驟

1. 在該 worktree 根目錄執行 `git apply <修補檔>`，再以 `git status --short` 確認改到的檔案。
2. 用 Edit 在 `<worktree>/docs/notes/swe/<任務>.md` 檔尾加一節 `## 2026-12-31 Redo`，寫結果、根因、教訓，各 1～2 行。
3. 只 `git add` 改到的檔案，commit 訊息以任務代號開頭（`D-331:` 或 `D-232:`）。
4. 在 `<worktree>/oh-my-moda` 執行 `python3 -I /home/ubuntu/Workspace/oh-my-moda/scripts/py/quick_test.py check <上表的 crate>`，再執行 `python3 -I /home/ubuntu/Workspace/oh-my-moda/scripts/py/module_lint.py`。
5. 通過後，把兩個指令的實際輸出寫進下方 Reply，停下等審查。沒有通過時把錯誤原文貼進 Reply 並停下，不要自行改寫修補內容。

## 限制

- 本機不跑 `cargo test`、`cargo build`。
- 不執行 `task_pr.py`、不開 PR、不合併、不移除 worktree。
- 不改既有測試的預期值。既有測試失敗時停下回報。

## Reply

### Lead 審查 D-331 `c087aa65f`（2026-12-31）：通過，放行

內容與修補檔相同。測試與開 PR 由 swe-20262788 代跑腳本，swe-ommd 接著做 D-232。

### Lead 審查 D-232 `b9df82e96`（2026-12-31）：程式通過，筆記要還原

程式與測試和修補檔相同。筆記檔要的是在檔尾加一節，但這個 commit 把原有內容刪掉了。在 `/home/ubuntu/Workspace/oh-my-moda-wt/D-232-swe-20262797` 執行：

1. `git apply /tmp/lead-fix2/d232-notes.patch`
2. `git add docs/notes/swe/D-232.md`，再 `git commit -m "D-232: 還原筆記原有內容"`
3. 完成 check 與 module_lint，把實際輸出寫進本檔，停下。
