**Task ID:** D-267
**PR:** #781 https://github.com/wusung/oh-my-moda/pull/781
**分支：** D-267-swe-20262385
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/D-267-swe-20262385
**Head：** 9bb93c6da8b9a01480f500fd76036184ccce2339
**標題：** D-267、D-266: plugin init 照 CC 且不覆寫檔案，外掛輸出跳脫控制字元
**開立：** task_pr.py 2026-12-24 17:07:04（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
## 摘要

**D-267（行為變更）**
- `plugin init`／`new` 建立 `.claude-plugin/plugin.json` 與 `SKILL.md`，結構與 Claude Code 相同。作者取 `--author` 或 git 設定，沒有名稱就省略。
- 寫入前先檢查名稱與既有檔案。已有 `.claude-plugin/` 時 exit 1，加 `--force` 才覆寫；只有 `SKILL.md` 時保留原檔。兩個檔案都先寫成暫存檔再更名，失敗時不改動原內容。
- `plugin validate` 檢查 `author`、`name`、`homepage` 的內容；只有根目錄 `plugin.json` 時照樣檢查並警告位置。安裝與載入維持原來的寬容規則。

**D-266**
- 外掛欄位印到終端機前，一律用 `oh_my_moda_config::printable` 跳脫控制字元與改變文字方向的字元；安裝紀錄保存原值。
- 安裝時記錄清單的 `version`，`--version` 優先；沒有版本時 `plugin list` 不印 `(v)`。
- `plugin update` 列出失敗的 install 命令。更新不還原，結束碼與 `plugin install` 相同。

## 影響
- 舊版 `init` 建立的外掛，`plugin validate` 會改為 exit 1；安裝與載入不受影響。
- 名稱另外套用 ommd 的技能名稱規則，因此 `init 外掛` 會被拒絕，否則產物通不過自己的驗證。

## 測試
- 新增 `d267_plugin_init`、`d267_plugin_validate`、`d266_plugin_output` 共 37 項；在未修正的程式上有 29 項失敗。
- 合併 main 後的完整測試 4383 passed、0 failed；之後只收窄一個函式的可見性，重跑相關測試 429 passed。
- 改動的既有斷言有三處，依據寫在派工單 Reply：`init` 的清單位置，以及不再顯示空的 `(v)`（兩處）。

🤖 Generated with [Claude Code](https://claude.com/claude-code)

**已合入：** PR #781 2cf89be31772703f3d316a229f59961c4766d140（pr_merge.py）
