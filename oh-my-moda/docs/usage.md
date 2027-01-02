# oh my jet 使用指南

本檔不再維護，正本在 repo 根目錄的 `docs/usage.md`。

## Bash 載入 ~/.bashrc 的別名與函式（SA-362）

v0.12.0 起（尚未出版）：Bash 工具在第一次非裸執行前，載入一次 `~/.bashrc` 中的別名、函式與 `shopt` 選項，存成 0600 權限的暫存快照（10 秒與 1 MB 上限），之後的非裸命令以 `source` 快照、再以 `shopt -s expand_aliases` 與 `eval` 執行，使別名與函式可用。不帶入環境變數與 `PATH`，也不載入 `~/.bash_profile`；`~/.bashrc` 載入失敗（逾時、過大、語法錯誤、`exit 3`）時照常執行命令，不改用 login shell。

權限判定仍以使用者寫的命令比對 `allow`；`deny` 與 `ask` 另比對別名展開後的每個簡單命令名稱。別名或函式名稱不得被判定為唯讀命令而放行。
