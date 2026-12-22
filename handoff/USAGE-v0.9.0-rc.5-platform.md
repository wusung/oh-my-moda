**Task ID:** USAGE-v0.9.0-rc.5
**From:** rel-pm
**To:** platform（wD:pZ）
**Background:** v0.9.0-rc.5（部署 1618e19a8，並行槽）的 changelog 已合入 main（24ca435f9）。`python3 -I /home/ubuntu/Workspace/oh-my-moda/scripts/py/announce.py v0.9.0-rc.5 --dry-run` 回報：

`ANNOUNCE FAIL main:docs/usage.md 沒有使用方式教學段落：SA-209-swe-ommd-edit-failure-defect`

【版本更新】因此還沒送出。核對時另發現 usage.md 有段落與本版安全提醒衝突或已過時，一併處理。

**Scope:** 只改 `/home/ubuntu/Workspace/oh-my-moda/docs/usage.md`（先 Read 再 Edit），依 v0.9.0-rc.5 實際行為撰寫，不描述未實作的部分。

| # | 段落 | 要做的事 |
|---|---|---|
| 1 | 新增：Edit 工具處理 BOM／CRLF 檔案（標題含 `SA-209-swe-ommd-edit-failure-defect`） | 寫明 Edit 後保留檔案原本的 BOM 與 CRLF 換行，`old_string` 含 CRLF 也能比對成功。依據：1618e19a8 的 `oh-my-moda/crates/oh-my-moda-agent/src/tool/edit.rs`（`read_normalized`、`write_preserving`、`detect_bom`）。可放在 D-025 段之後。**擋公告** |
| 2 | 「ommd update / ommd upgrade 指令（SA-092）」與「update/upgrade 子命令（SA-105）」 | 段落最前面加警告：下列版本不要執行 `ommd update`／`ommd upgrade`，改到 GitHub Releases 下載：v0.7.0-rc.1～4、v0.8.0-rc.1～16、v0.9.0-rc.1～5、v0.10.0-rc.1（D-123）。原因只寫「更新主機不存在，若被他人取得可能散布惡意檔案」，不寫攻擊步驟 |
| 3 | 「不自動重新格式化既有程式碼（SA-252）」 | 「已知限制：尚未接入 system prompt」只適用 v0.9.0-rc.4 以前；rc.5 已接上（`agent.rs:534` 呼叫 `code_conventions::prompt::system_prompt_segment()`） |

**Acceptance Criteria:**
1. 上述 3 項都在 main 的 `docs/usage.md`。
2. 執行 `python3 -I /home/ubuntu/Workspace/oh-my-moda/scripts/py/announce.py v0.9.0-rc.5 --dry-run`，最後一行為 `ANNOUNCE OK v0.9.0-rc.5 → wD:p12（dry-run，未送出）`，貼在 Reply。
3. 不要執行不帶 `--dry-run` 的 announce；完成後在 Reply 寫 `**Done：** <日期>`，由 rel-pm 送出版本更新。rel-pm 分頁已關時通知 pm（wD:pW）送出。

**Notes:** 不要載入任何 skill（例外：專案 skill oh-my-moda-workflow）。文件內容不得含金鑰或憑證內容。

## Reply

三項都已寫入 main 的 docs/usage.md（commit fdff90250，只含此檔）。

1. 新增「Edit 工具處理 BOM／CRLF 檔案（SA-209-swe-ommd-edit-failure-defect）」，放在 D-025 段之後。依 1618e19a8 的 edit.rs 另寫明兩個限制：混用 CRLF 與 LF 的檔案編輯後會統一成 CRLF；不支援 UTF-16。
2. SA-092 與 SA-105 兩段最前面都加上警告，版本清單與本單一致。
3. SA-252 改為 rc.5 起已接入 system prompt；「尚未接入」限定 v0.9.0-rc.4 以前（已確認 rc.4 標籤中沒有呼叫點）。

依原始碼撰寫，未以部署的執行檔實測。

`python3 -I /home/ubuntu/Workspace/oh-my-moda/scripts/py/announce.py v0.9.0-rc.5 --dry-run` 最後一行：

`ANNOUNCE OK v0.9.0-rc.5 → wD:p12（dry-run，未送出）`

**Done：** 2026-12-22 22:05:21
