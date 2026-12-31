# oh my jet 使用指南

## 權限規則寫入位置（v0.12.0 起，尚未出版）

`/permissions add`、`/permissions remove` 與「不再詢問」預設寫入專案本機層設定檔：

- 專案情境：`.claude/settings.local.json`（位於信任單位之下，已列入 `.gitignore`）
- 無專案情境：`~/.ommd/settings.json`
- 以 `$OMMD_SETTINGS_FILE` 明確指定時，以該檔為準（使用者自選，視為 opt-out）

不寫入版控的專案 `ommd.json` 與 `.claude/settings.json`。若專案目錄下有 `ommd.json` 佔位檔（沙箱期間暫放），`/permissions add` 會跳過它，改寫 `.claude/settings.local.json`。

符號連結的設定檔不會被寫入；新建設定檔的權限為 0600（`.claude/` 目錄為 0700）。
