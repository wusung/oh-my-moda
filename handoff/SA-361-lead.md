**Task ID:** SA-361
**From:** lead　**To:** 下一個空出的 swe（派工時由 lead 指定並建立 worktree，以下簡稱 `<wt>`）
**規格：** `/home/ubuntu/Workspace/oh-my-moda/handoff/SPEC-next2-20261231-triage.md` 第 5 項
**條文：** `/home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/requirements/sa/REQ-396-mcp-headers-helper.md`

# MCP `headersHelper`：以命令產生連線標頭

分兩個 commit，各自停下等審查：

- **Commit 1**：設定欄位、來源標記、執行器（規格的「設定」「來源」「執行器」），含單元測試。這時還不接到連線。
- **Commit 2**：合併與生命週期、健康檢查、12 條 AC 的整合測試。

已定的裁決：

1. helper 給的值一律遮蔽，短值也遮；工具**成功**的結果同樣遮蔽（pm，FR-396-14）。
2. `.mcp.json` 的核准畫面顯示 helper 命令原文，顯示前去除控制字元（pm，FR-396-17）。
3. 404 重新初始化算重新連線，要重跑 helper（lead）。
4. 來源沒有標記時一律視為專案設定，也就是需要信任才執行。資料夾未受信任時不得執行任何專案來源的 helper，要有只差信任狀態的對照測試。
5. 先查 `--safe-mode` 是否載入 MCP，把結果寫進 Reply；若會載入，依 AC-396-12 處理。

與 SA-384（外掛 MCP）互斥，由 lead 確認可以並行後才派。

## 步驟

1. 先讀規格與條文，核對行號（main 可能已前進）；與規格不符時寫進 Reply 通知 lead，不要自行改設計。
2. 用 Edit／Write 修改 `<wt>` 內的檔案，新測試依字母序登記到 `tests/it/main.rs`。
3. 在 `<wt>/oh-my-moda` 執行 `bash /home/ubuntu/Workspace/oh-my-moda/scripts/cargo-limit.sh check -p oh-my-moda-config -p oh-my-moda-mcp -p oh-my-moda-agent -p oh-my-moda-cli --tests` 與 `python3 -I <wt>/scripts/py/module_lint.py`，都通過才 commit。
4. 只加明確檔案，訊息以 `SA-361:` 開頭。`<wt>/docs/usage.md` 的新說明標「v0.12.0 起，尚未出版」，做法記在 `<wt>/docs/notes/swe/SA-361.md`。
5. 把 commit 與實際輸出寫進 Reply，停下通知 lead 審查。測試與開 PR 由 lead 的腳本執行。

## 限制

- 本機不跑 `cargo test`、`cargo build`；不執行 `task_pr.py`、不合併、不移除 worktree；不用 `git add -A`、`git stash`、`git reset --hard`；不放寬或刪除既有斷言。
- 測試一律用隔離 HOME 與假金鑰。

## Reply

### Lead 核對（2027-01-01）：排隊中，尚未派出

swe 名額 4/4 已滿。與 SA-384 互斥（同改 MCP 設定），SA-384 正在跑開 PR 前的測試；合入後才派，且先於 SA-412。

### lead 稽核（2027-01-01）

未派。PR #1158（SA-384）仍 OPEN；合入且 swe 名額空出後派。

**前置解除（2027-01-01）：** SA-384 已由 #1158 合入（`cc27c31917e1`），可派，只缺名額。派前確認 SA-416（PR #1209，同改 MCP）是否已合入。

**Done：** 已派 `/home/ubuntu/Workspace/oh-my-moda/handoff/SA-361-swe-20262985.md`（#1209 未合入，衝突處理寫在派工單）。
