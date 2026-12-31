**Task ID:** SA-127
**PR:** #1118 https://github.com/wusung/oh-my-moda/pull/1118
**分支：** SA-127-swe-20262775
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/SA-127-swe-20262775
**Head：** 519acf52eddc004653908e61369cad863262cd6c
**標題：** hooks 設定警告改印完整路徑
**開立：** task_pr.py 2026-12-31 23:21:16（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
**Task ID:** SA-127
**分支:** SA-127-swe-20262775

## 問題
hooks 設定警告在專案層與 local 層只印相對路徑（`.claude/settings.json`），從別的目錄看紀錄時無法知道是哪個檔案；`timeout` 型別錯誤的警告完全沒有路徑。

## 改動
- 警告一律印設定檔的完整路徑，不解析符號連結；讀檔使用的路徑不變。
- `timeout` 型別錯誤改為逐檔警告，附上路徑。
- 使用說明補充：啟動時只檢查以 `/` 開頭的執行檔是否存在。

## 測試
Commit `519acf52e`：

- oh-my-moda-config `--lib`：1329 項通過（run 52986940562）
- oh-my-moda-cli `sa127_`：7 項通過（run 52987499130）
- oh-my-moda-cli `d201_`：9 項通過（run 52987850933）
- oh-my-moda-cli `sa311_`：11 項通過（run 52988210925）
- oh-my-moda-cli `d179_`：11 項通過（run 52988581779）
- oh-my-moda-cli `sa341_`：21 項通過（run 52988897603）
- oh-my-moda-cli `sa348_`：60 項通過（run 52989226715）

🤖 Generated with [Claude Code](https://claude.com/claude-code)

**已合入：** PR #1118 a0a4306ca2f151d480ec9eac227990ffee098eed（pr_merge.py）
