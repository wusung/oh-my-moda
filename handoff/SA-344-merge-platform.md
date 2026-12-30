**Task ID:** SA-344
**PR:** #1029 https://github.com/wusung/oh-my-moda/pull/1029
**分支：** SA-344-swe-20262682
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/SA-344-swe-20262682
**Head：** d422e05d58fd0fc249d4db49ab072b2d76347bd2
**標題：** ommd purge 移除 ~/.ommd.json 條目、信任紀錄與工具輸出存檔（第 2 批）
**開立：** task_pr.py 2026-12-30 09:33:03（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
SA-344 第 2 批：`ommd purge` 移除 `~/.ommd.json` 的專案條目、資料夾信任紀錄與會話的工具輸出存檔（REQ-069 FR-069-16、17；FR-069-18 不需改程式）。

## 行為變更
- **`~/.ommd.json`**：移除該專案的條目，含 local MCP 伺服器與 `.mcp.json` 的核准紀錄。只比對完整路徑，子目錄的條目保留並列出數量；`--all` 清空 `projects`。其他鍵不變。修改前備份到 `~/.ommd.json.purge.bak`，輸出會提醒備份仍含已移除的條目。
- **信任紀錄**：移除 `~/.config/ommd/trusted-folders` 中該專案的那一行，權限設為 0600。註解與其他行逐位元組不變。輸出會說明之後會重新詢問，或專案仍因上層資料夾、主 checkout 而受信任。
- **工具輸出存檔**：`<sessions>/<id>/tool-results/` 與會話同屬一個項目，在紀錄檔之前刪除；刪不掉時保留紀錄檔。存檔目錄內的符號連結只刪連結本身，不是 ommd 建立的檔案保留並列出位置。沒有會話紀錄的存檔只有 `--all` 會刪除。
- **專案目錄已不存在**：可用原路徑清除，與 Claude Code 相同；找不到資料時才以結束碼 1 結束。

## 安全設計
- `~/.ommd.json` 或信任清單無法讀取、JSON 無效時，在刪除任何資料之前停止，結束碼 1。寫入失敗時原檔不變。
- 原本改寫這些檔案沒有鎖。新增 `oh_my_moda_config::file_update`：purge、`mcp add`／`remove`、伺服器核准與信任都先取得鎖再讀取，不會蓋掉彼此的更新。purge 換檔之前再比對一次內容，被舊版 ommd 或編輯器改過時重新讀取。
- 不輸出 MCP 伺服器的內容；路徑以既有的安全顯示函式輸出。

## 不相容變更
- `ommd purge` 之後，該專案的 local MCP 伺服器需要重新加入，資料夾會重新詢問是否信任。
- `ommd purge <路徑>` 的路徑不存在但仍有資料時，由報錯改為清除（與 FR-069-06 原文不同，依 Claude Code 2.1.358 實測）。
- 輸出不再列出 `~/.ommd.json` 與 `trusted-folders` 為「Not deleted」。
- 其他行程持續占用鎖超過 10 秒時，上述寫入會報錯，不再直接覆寫。

## 與 Claude Code 的差異
- 對 git worktree 執行時，Claude Code 會一併移除主 checkout 的條目；ommd 的條目依目錄分開記錄，只移除 worktree 自己的，信任紀錄保留並說明。
- Claude Code 刪除整個會話目錄；ommd 保留不是自己建立的檔案並列出位置（FR-069-17）。

## 不在本次的範圍
- 執行中的會話仍依 FR-069-12 (d) 一併刪除並提醒；執行中的背景工作階段維持第 1 批的行為。
- checkpoints、貼上快取、`usage-data`、scratchpad 與 `--debug-file` 指定的檔案。

## 測試
- `sa344_purge_entries`：路徑寫法、`--all`、`-i`、無效檔案、寫入失敗、已刪除的目錄、worktree、等待鎖、與 `mcp add` 同時執行。
- `sa344_purge_tool_results`：連結、不認得的檔案、沒有會話紀錄的存檔、刪除失敗。
- 單元測試：鎖與換檔、信任清單逐行處理、存檔目錄檢查。
- 「有保留」的斷言都有會刪除的對照。
- `purge/` 之下的單元測試（`claude_json`、`sessions`、`background`）與 `mcp` 的單元測試屬於 `ommd` 執行檔（`main.rs`），`quick_test.py` 跑不到，只有 CI 會跑。

🤖 Generated with [Claude Code](https://claude.com/claude-code)

**已合入：** PR #1029 703da75300fc88fc41524f2b3734fe1b41339de4（pr_merge.py）
