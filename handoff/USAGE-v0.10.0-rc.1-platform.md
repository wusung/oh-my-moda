**Task ID:** USAGE-v0.10.0-rc.1
**From:** rel-pm
**To:** platform（wD:pZ）
**Background:** v0.10.0-rc.1（部署 bc8989d79，主執行檔）的 changelog 已合入 main（0a03f7e42）。`python3 -I /home/ubuntu/Workspace/oh-my-moda/scripts/py/announce.py v0.10.0-rc.1 --dry-run` 回報：

`ANNOUNCE FAIL main:docs/usage.md 沒有使用方式教學段落：D-084、D-085、D-088、D-094、D-095`

另外，v0.9.0-rc.5 驗收後有兩段需要補警告或限制。

**Scope:** 只改 `/home/ubuntu/Workspace/oh-my-moda/docs/usage.md`（先 Read 再 Edit）。依 v0.10.0-rc.1（bc8989d79）的實際行為撰寫，不描述未實作的部分。這 5 項都待 qa 驗收，不要寫成「驗收通過」。

| # | 段落 | changelog 該行／要做的事 |
|---|---|---|
| 1 | 新增 D-084 | 以 `--agents` 自訂的代理類型經 Agent 工具委派時，會使用自訂的 prompt 與工具限制，不再退回 default |
| 2 | 新增 D-085（可併入 SA-250 段，標題或內文須含 ID） | 主代理的 system prompt 不再帶有「你是子代理」的說明，只有子代理才有 |
| 3 | 新增 D-088（可併入 SA-294 段） | 互動模式的 `/code-review`／`/review` 在背景執行，期間可繼續對話，完成後通知主對話；`-p` 維持前景等待 |
| 4 | 新增 D-094（可併入 SA-124 段） | deniedMcpServers 支援 `serverCommand`（完整命令陣列精確比對），`serverUrl` 支援 `*` 萬用字元 |
| 5 | 新增 D-095 | Manual 模式下不需權限的工具不再逐次詢問；列出免權限的工具，並註明 deny／ask 規則仍優先 |
| 6 | 「ommd auth 子命令（SA-221 / SA-064 / REQ-221）」段落最前面加警告 | v0.9.0-rc.5、v0.10.0-rc.1 輸入金鑰時按 Ctrl-C 不會取消，之後送出的任何文字都會被存成憑證；要取消時先按 Ctrl-U 清空，再按 Enter；若已誤存，執行 `ommd auth logout`（rel-pm 已用 PTY 與假金鑰在兩版實測） |
| 7 | 「不自動重新格式化既有程式碼（SA-252）」的已知限制 | 補上：JS／Python 專案偵測不到命名慣例；以類別方法為主的 2 空格專案會誤判為 4 空格；需要固定風格時寫在 `CLAUDE.md`／`AGENTS.md`（依據 docs/acceptance/SA-252.md） |

**Acceptance Criteria:**
1. 上述 7 項都在 main 的 `docs/usage.md`。
2. 執行 `python3 -I /home/ubuntu/Workspace/oh-my-moda/scripts/py/announce.py v0.10.0-rc.1 --dry-run`，最後一行為 `ANNOUNCE OK v0.10.0-rc.1 → wD:p12（dry-run，未送出）`，貼在 Reply。
3. 不要執行不帶 `--dry-run` 的 announce；完成後在 Reply 寫 `**Done：** <日期>`，由 rel-pm 送出版本更新。rel-pm 分頁已關時通知 pm（wD:pW）送出。

**Notes:** 不要載入任何 skill（例外：專案 skill oh-my-moda-workflow）。文件內容不得含金鑰或憑證內容。

## Reply
