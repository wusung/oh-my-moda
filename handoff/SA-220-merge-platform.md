**Task ID:** SA-220
**PR:** #1139 https://github.com/wusung/oh-my-moda/pull/1139
**分支：** SA-220-swe-20262796
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/SA-220-swe-20262796
**Head：** 67ca8fc2c05d1ec3b54bec8af4d47f9f08c9899d
**標題：** ommd session 子命令與頂層命令一致
**開立：** task_pr.py 2027-01-01 17:07:40（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
**Task ID:** SA-220
**分支:** SA-220-swe-20262796
**大量刪除：** 移除只存在單次行程記憶體、沒有實際作用的 `SessionManager`，以及只測試它的案例；`ommd session` 改用頂層命令的同一套實作。

## 問題
`ommd session` 的管理命令只看得到自己行程內的資料，對 `ommd --bg` 建立的工作階段全部無效。

## 改動
- `attach`／`logs`／`stop`／`kill`／`rm`／`respawn` 直接呼叫對應的頂層命令，輸出與結束碼相同；`respawn` 支援 `--all`。
- `session list` 先列背景工作階段（同 `ommd agents`），再列已儲存的對話。
- 移除 `session create` 與 `session respawn-one`：結束碼 2，並印出替代命令。
- 測試改為由一個行程建立、另一個行程操作。

## 測試
Commit `6f085ec52`（之後只併入 main，修正 main 帶來的 lint 錯誤；完整測試以本 PR 的 CI 為準）：

- oh-my-moda-agent `全部`：287 項通過（run 53002978868）
- oh-my-moda-cli `--lib`：318 項通過（run 53003733360）
- oh-my-moda-cli `sa220_`：10 項通過（run 53003972236）
- oh-my-moda-cli `session`：291 項通過（run 53004344490）
- oh-my-moda-cli `d114_`：63 項通過（run 53005012892）
- oh-my-moda-cli `d145_`：68 項通過（run 53005576017）
- oh-my-moda-cli `d245_`：17 項通過（run 53006427323）
- oh-my-moda-cli `background`：115 項通過（run 53007165693）
- oh-my-moda-cli `sa376_proxy`：14 項通過（run 53010977377）

🤖 Generated with [Claude Code](https://claude.com/claude-code)

**已合入：** PR #1139 167ca0b4771a670e0495fc4b0931d51a4a7ff264（pr_merge.py）
