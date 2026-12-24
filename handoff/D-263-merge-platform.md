**Task ID:** D-263
**PR:** #767 https://github.com/wusung/oh-my-moda/pull/767
**分支：** D-263-swe-20262380
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/D-263-swe-20262380
**Head：** 6046d9e2b72d6d5262e24321ce0e911d40a783da
**標題：** D-263、D-264: plugin 子命令不再假裝成功，validate 檢查 plugin.json
**開立：** task_pr.py 2026-12-24 13:32:25（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
**大量刪除：** 移除 `plugin eval`、`test`、`configure`、`restore-set-aside`、`tag` 五個只印說明、沒有實際作用的實作。

## D-263
- 上述五個命令一律 exit 1，stdout 為空，stderr 說明尚未支援；`prune` 說明沒有可移除的項目，exit 0。六個命令都在載入設定、改寫安裝紀錄、啟動 MCP 之前處理。
- `update` 以安裝紀錄判斷：不支援更新的來源、沒有安裝、安裝紀錄損壞 → exit 1。更新全部時單一失敗不中斷其他外掛，最後列出失敗項目並 exit 1。

## D-264
- `validate` 指定目錄時檢查 `.claude-plugin/` 的 `plugin.json` 與 `marketplace.json`，再檢查技能；直接指定檔案時套用相同檢查。
- 語法錯誤、欄位型別錯誤、缺 `name`、清單讀不到 → exit 1；未知欄位只警告（`--strict` 時 exit 1）。
- `marketplace.json` 沒有現成的解析定義，只檢查 JSON 語法。

## 行為變更
五個命令與部分 `update` 由 exit 0 改為 exit 1；`validate` 會擋下損壞的 `plugin.json`。原本通過的 CI 腳本可能因此失敗，`docs/usage.md` 已更新。

## 測試
- 新增 24 項（未修正時 19 項失敗，修正後全過），既有外掛測試的斷言沒有修改。
- 併入 main 後的完整測試：4100 通過、1 失敗。失敗的是 `d236_live_position` 的一項等待回覆逾時，當時機器負載約 50；單獨重跑 3 次都通過，與本次改動無關。

🤖 Generated with [Claude Code](https://claude.com/claude-code)
