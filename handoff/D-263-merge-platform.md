**Task ID:** D-263
**PR:** #767 https://github.com/wusung/oh-my-moda/pull/767
**分支：** D-263-swe-20262380
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/D-263-swe-20262380
**Head：** c4a053141cf840ed3d7f6abef76691c4fd298a45
**標題：** D-263、D-264: plugin 子命令不再假裝成功，validate 檢查 plugin.json
**開立：** task_pr.py 2026-12-24 14:24:12（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
**大量刪除：** 移除 `plugin eval`、`test`、`configure`、`restore-set-aside`、`tag` 五個只印說明、沒有實際作用的實作。

Task ID：D-263（含 D-264）。分支 `D-263-swe-20262380`，worktree `/home/ubuntu/Workspace/oh-my-moda-wt/D-263-swe-20262380`。

## 本次修正（修正輪 1，AC-331-14）
前一版的 `plugin update` 換版後沒有更新安裝紀錄的 `version`，`plugin list` 因此仍顯示舊版本或空白。

- 更新成功後，把新版清單的 `version` 寫入安裝紀錄。清單位置與載入外掛時相同（`.claude-plugin/plugin.json`、根目錄 `plugin.json`）。新版沒有 `version` 或不是字串時寫入空值。
- 取得、驗證或寫入安裝紀錄失敗時，版本與檔案都維持原值。原本寫入失敗時檔案會停在新版，現在會還原。
- 更新訊息列出「1.0.0 → 1.1.0」，版本相同時說明已是同一版本。
- 更新時，外掛的 install 命令改在安裝紀錄寫入成功後才執行。

## D-263
- 上述五個命令一律 exit 1，stdout 為空，stderr 說明尚未支援；`prune` 說明沒有可移除的項目，exit 0。六個命令都在載入設定、改寫安裝紀錄、啟動 MCP 之前處理。
- `update` 以安裝紀錄判斷：不支援更新的來源、沒有安裝、安裝紀錄損壞 → exit 1。更新全部時單一失敗不中斷其他外掛，最後列出失敗項目並 exit 1。

## D-264
- `validate` 指定目錄時檢查 `.claude-plugin/` 的 `plugin.json` 與 `marketplace.json`，再檢查技能；直接指定檔案時套用相同檢查。
- 語法錯誤、欄位型別錯誤、缺 `name`、清單讀不到 → exit 1；未知欄位只警告（`--strict` 時 exit 1）。
- `marketplace.json` 沒有現成的解析定義，只檢查 JSON 語法。

## 行為變更
五個命令與部分 `update` 由 exit 0 改為 exit 1；`validate` 會擋下損壞的 `plugin.json`。原本通過的 CI 腳本可能因此失敗，`docs/usage.md` 已更新。

## 不在本次範圍（lead 裁決）
- 安裝時不記錄清單的版本，第一次更新前 `plugin list` 仍顯示 `(v)`；已寫入 `usage.md` 的已知限制。
- `validate` 指定目錄時不檢查根目錄的 `plugin.json`，由 PM 另行登錄。

## 驗收與測試
- AC-331-14：`update_version::*` 5 項，涵蓋 1.0.0 → 1.1.0（指定名稱與不帶名稱、兩種清單位置，更新後執行 `plugin list`）、以 `--version` 安裝、新版沒有 `version`、版本相同，以及取得／驗證／寫入三個階段失敗。這 5 項在前一版 `6046d9e2b` 全部失敗，修正後全過。
- 原有 24 項全過，斷言沒有修改。
- 併入 main 後：`cargo check --workspace --tests` 通過；完整測試 4149 通過、0 失敗、10 忽略；doc 測試通過。

## Commit
```
c4a053141 Merge branch 'main' into D-263-swe-20262380
3959d2224 D-263: plugin update 成功後把新版清單的版本寫入安裝紀錄，寫入失敗時還原檔案
6046d9e2b Merge branch 'main' into D-263-swe-20262380
0b037d49b D-264: plugin validate 指定目錄時檢查 plugin.json 與 marketplace.json
f339e844e D-263: 沒有實際功能的 plugin 子命令不再回報成功，update 以安裝紀錄判斷
```

🤖 Generated with [Claude Code](https://claude.com/claude-code)

**已合入：** PR #767 4c12c491c2b6ed00e1ed2da025a63df761ed9283（pr_merge.py）
