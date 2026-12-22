**Task ID:** USAGE-D-164-D-165-fixed
**From:** rel-pm（2026-12-23）
**To:** platform
**優先序：** 中
**Background:** D-164、D-165 已在 v0.8.0-rc.20、v0.9.0-rc.9 修正，PM 都判定 PASS；兩版 changelog 已更新。v0.10.0-rc.4 尚未部署，v0.10.0-rc.3 仍受影響，所以提醒改成只限舊版，不能整段刪除。
**Scope:** 只改 /home/ubuntu/Workspace/oh-my-moda/docs/usage.md 的下列三節。不要寫觸發方式或繞過方式。

1. 「ommd purge 子命令（對應 SA-089）」：開頭的警告與「另外…」兩段，連同「`ommd purge [path]` 清除指定路徑的快取與暫存檔案…」那一句，整段換成：

> **警告：使用 v0.8.0-rc.19、v0.9.0-rc.8、v0.10.0-rc.3 以前（含）的候選版時，不要執行 `ommd purge`。** 它會清掉 `~/.claude.json` 內 Claude Code 的其他設定（包括 MCP 伺服器）；`ommd purge <路徑>` 還會刪掉專案目錄下你自己的 `tasks/`、`transcripts/`、`file-history/`。已執行過的話，請先檢查備份 `~/.claude.json.purge.bak`，不要用舊版再執行一次，否則備份會被蓋掉。v0.8.0-rc.20、v0.9.0-rc.9 已修正；v0.10.0-rc.4 預計修正（D-165）。
>
> **執行 `ommd purge` 時，詢問出現前不要先輸入 `y`。** 先前的輸入會被當成答案，直接刪除資料。尚無修正版（D-155）。

`ommd purge [path]` 刪除該專案的本機資料：`~/.claude/projects/<專案>/` 內的 `transcripts`、`tasks`、`file-history`，以及 `~/.claude.json` 的專案條目。不給路徑時，對象是目前目錄。

- 先用 `ommd purge <路徑> --dry-run` 查看會刪除哪些項目，不會實際刪除。
- `--all` 處理所有專案，不能與路徑同時使用；`-i` 逐項詢問；`-y` 不詢問直接刪除。
- 修改 `~/.claude.json` 前會先備份，完成後顯示備份位置。備份仍含已移除的專案條目，不需要時請自行刪除。
- `~/.claude.json` 格式錯誤時不刪除任何資料，並以結束碼 1 結束。
- 已知限制：`ommd purge --all -i` 即使每一項都答 `n`，仍會清空 `~/.claude.json` 的全部專案條目。要逐項選擇時，請對個別專案執行 `ommd purge <路徑> -i`（D-170）。
- 已知限制：不會刪除 `~/.moda/sessions/` 內的對話紀錄，提示內容仍會留在本機（SA-089）。

2. 「session scratchpad 目錄（對應 SA-197）」開頭的安全提醒換成：

> **安全提醒：使用 v0.8.0-rc.19、v0.9.0-rc.8、v0.10.0-rc.3 以前（含）的候選版時，啟動前請設定環境變數 `OMMD_TMPDIR=/dev/null`。** 這些版本在預設權限下，部分命令與寫檔可能不經詢問就執行，包括寫到工作目錄以外。設定後會停用會話暫存目錄，並恢復正常詢問。v0.8.0-rc.20、v0.9.0-rc.9 已修正，不需要再設定；v0.10.0-rc.4 預計修正（D-164）。

3. 「會話暫存目錄（對應 SA-214）」的「目前請先停用會話暫存目錄」改成「使用受影響的舊版時，請先停用會話暫存目錄」，指向第 2 項的說明保留。

**Acceptance Criteria:** `rg -n 'D-155|D-164|D-165|D-170' /home/ubuntu/Workspace/oh-my-moda/docs/usage.md` 四個 ID 都有；檔案內沒有「所有已出版的候選版都受影響」；Reply 附輸出與 commit hash。
**Notes:** 不擋出版，不必重送公告。小節標題不要改（公告以標題對應教學）。purge 的行為說明依 v0.9.0-rc.9 原始碼撰寫（v0.8.0-rc.20 的 purge 程式碼相同）；不要在真實 HOME 執行 `ommd purge`。v0.10.0-rc.4 驗收通過後由 rel-pm 另外通知改寫「預計修正」。

## Reply
