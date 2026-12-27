**Task ID:** D-304（件 1）、D-305（件 2）（獨立 dev；使用者 2026-12-27 授權開 1 個 dev 做這 2 件，自己開 PR、自己合併，**只限這 2 件**）
**From:** lead（wD:pT）
**To:** swe（swe-20262524，tab `swe-20262524`，worktree `/home/ubuntu/Workspace/oh-my-moda-wt/independent-dev-20261227`）
**分支：** `independent-dev-20261227`（從 main `33561efdb` 開）

## 背景（使用者 2026-12-27 原話，secondary-quiz 唯讀分頁）
承載兩件獨立工作，由本 dev 完工、自己開 PR、自己合併（**只限這 2 件**，不碰其他任務、不改 backlog、不派其他 swe）：

### 件 1：ommd-sandbox 累積 213 GB（~/Workspace/ommd-sandbox）
外層 sandbox 目錄（非 oh-my-moda git repo，不受 main tree commit 規則限制）。時間戳記執行目錄每個約 18 GB（最近 20261226-232415、20261227-014457、040905、064015，約每 2–3 小時 1 個），舊的沒有清；borealis 根目錄已 87%、剩 248 GB，照這速度 1–2 天會滿。
**驗收：**
- 保留最近幾份（建議最近 3 份），其餘自動刪除。
- 在**產生目錄的流程**（產出 ommd-sandbox 執行目錄的腳本/流程）加保留上限（例如最多保留 N 份、超過自動刪最舊），防止再次累積。
- 先 `du -sh ~/Workspace/ommd-sandbox` 與 `ls -lt` 記錄現況；動刪前先列出將刪除的目錄清單（不誤刪正在跑的目錄：檢查該目錄下是否有 foreground 行程）。

### 件 2：整合測試合併成單一執行檔（oh-my-moda repo）
`git ls-files` 約 330 個測試，`crates/oh-my-moda-cli/tests` 262 個、`oh-my-moda-agent` 40、`oh-my-moda-config` 16；每個 `tests/*.rs` 各編 1 個執行檔，主 tree `target/debug` 24 GB，oh-my-moda-wt 178 GB（17 個 worktree 有 target，合計 147 GB，最大 53/31/28 GB）。
**驗收：**
- 改成每個 crate **1 個**測試執行檔（`tests/<名>/main.rs` 用 `mod` 引入，或 `autotests=false`＋單一 `[[test]]]`），由 swe 決定做法。
- 同步改 CI、腳本裡的 `--test` 篩選。
- **合併前後測試數量要相同**：以 `cargo test -- --list` 比對（測試名與總數不得減少）。
- CI 照規則在 GitHub Actions 跑（本機不編譯主 tree，cargo-gate 擋 exit 3；只在 swe worktree 跑 `cargo check`/`cargo test`）。
- 不改測試行為（只改組織方式）。

## 補充（lead 2026-12-27，使用者補充授權；與推進訊息衝突時以本節為準）
- **Task ID：** 件 1＝D-304，件 2＝D-305（PM 已登入 backlog）。兩件分開 commit、分開 PR，commit 訊息與 `task_pr.py open` 用各自的 Task ID。
- **順序：** 先做件 1（D-304），再做件 2（D-305）。
- **合併：** 使用者授權本 dev 在 CI 通過後自己合併這 2 件的 PR；推進訊息的「不合併、不直接執行 gh」對這 2 件不適用。CI 未通過不得合併。被 hook 擋下時不要繞過，把被擋的指令與訊息原文寫進 Reply，由 lead 處理。

## 限制
- 只做這 2 件；不改 backlog、REQ、`docs/acceptance/`；不動其他 swe 的 worktree/tab。
- 不讀取或印出憑證（`~/.config/litellm-moda/master_key`、`~/.config/claude-oauth/*`、`~/.config/nvidia/*`）。
- 主 tree：不直接 commit 程式碼（scripts/、oh-my-moda/〔docs/、tests/acceptance/ 除外〕、.github/）；程式碼改動在本 worktree 內 commit，合併由本 dev 以 PR/pr-merge 流程（只限這 2 件，使用者授權）。
- 件 1 的刪除動作：先列清單、確認無 foreground 行程後再刪，避免誤刪正在跑的 sandbox 目錄。

## 完工
- commit 訊息含 `independent-dev-20261227`；只 `git add` 本次改動路徑。
- 開 PR（自己開、自己合併，只限這 2 件），貼 PR 編號與 commit 到本單 Reply。
- Reply 寫：件 1 的刪除清單與剩餘容量；件 2 的 `cargo test -- --list` 比對結果（測試數量相同）、cargo 與 module_lint 真實輸出。

## Reply
