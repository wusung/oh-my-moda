**Task ID:** SA-148
**PR:** #1081 https://github.com/wusung/oh-my-moda/pull/1081
**分支：** SA-148-swe-20262753
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/SA-148-swe-20262753
**Head：** b762105c3188d9e1b17a3943b9d7b99f691d2178
**標題：** plugin list 提示 plugin.json 中被忽略的壞欄位
**開立：** task_pr.py 2026-12-31 14:59:27（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
**Task ID:** SA-148
**分支:** SA-148-swe-20262753

REQ-139（FR-139-01；互動 `/plugin` 的 FR-139-02、AC-139-05 併入 SA-147，不在本 PR）。

## 問題

`plugin.json` 的說明性欄位格式錯誤時，外掛照常載入，但錯誤的欄位被無聲忽略，外掛作者不知道哪裡寫錯。

## 改動

- `ommd plugin list` 在該外掛底下列出每個被忽略的欄位：`Note: ignored malformed field in <檔案>: <原因>`。原因不含欄位的值。
- 涵蓋 9 個說明性欄位：`$schema`、`author`、`description`、`displayName`、`homepage`、`keywords`、`license`、`repository`、`version`。
- 判定與 `ommd plugin validate` 共用同一份欄位檢查；`validate` 的輸出不變。
- 既有輸出行與結束碼不變。

## 測試

Commit `b762105c3`：

- oh-my-moda-cli `sa148_`：3 項通過（run 52918666090）
- oh-my-moda-agent `--lib`：1633 項通過（run 52918903117）
- oh-my-moda-cli `plugin`：160 項通過（run 52919193662）
- oh-my-moda-cli `d266_`：10 項通過（run 52919455449）
- oh-my-moda-cli `d267_`：27 項通過（run 52919686956）

🤖 Generated with [Claude Code](https://claude.com/claude-code)

**已合入：** PR #1081 01876ce4ea61d9080bece062a57ca63db8014a81（pr_merge.py）
