**Task ID:** SA-022
**PR:** #1096 https://github.com/wusung/oh-my-moda/pull/1096
**分支：** SA-022-swe-20262772
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/SA-022-swe-20262772
**Head：** 81c28be5d199508c3c6fdbe0600a6135052f1dfc
**標題：** 新增 --betas 與 OMMD_BETAS（anthropic-beta 標頭）
**開立：** task_pr.py 2026-12-31 18:33:51（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
**Task ID:** SA-022
**分支:** SA-022-swe-20262772

## 改動

新增 `--betas <BETAS>...` 與環境變數 `OMMD_BETAS`（舊名 `ANTHROPIC_BETAS` 為後備），在 Anthropic Messages 請求加上 `anthropic-beta` 標頭（REQ-022）。

- `--betas` 只在 `-p` 生效；互動模式印一行警告後忽略。`OMMD_BETAS` 兩種模式都生效。
- 兩者合併並去掉重複，旗標在前。
- 不合法的名稱印警告後略過，不影響結束碼。
- 子代理與壓縮的請求也送；模型清單與 OpenAI 相容協定不送。
- `OMMD_CUSTOM_HEADERS` 也設了同名標頭時，以自訂標頭為準。

`sa332_custom_headers.rs` 只把共用工具改成 `pub(crate)`，測試內容不變。

## 測試

Commit `81c28be5d`：

- oh-my-moda-cli `sa022_`：7 項通過（run 52947442555）
- oh-my-moda-cli `sa332_`：8 項通過（run 52947690838）
- oh-my-moda-cli `sa184_`：11 項通過（run 52948010977）
- oh-my-moda-model `--lib`：214 項通過（run 52948286691）
- oh-my-moda-config `--lib`：1278 項通過（run 52948512878）

🤖 Generated with [Claude Code](https://claude.com/claude-code)

**已合入：** PR #1096 ea06238fbe0f473dd18ed718c52fb943db2114a4（pr_merge.py）
