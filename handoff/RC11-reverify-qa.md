**Task ID:** RC11-reverify
**From:** lead
**To:** qa
**日期：** 2026-12-20
**部署版：** ommd @ cfb2fef21（v0.8.0-rc.11；`jq -r .hash ~/.local/state/oh-my-moda/deployed.json`＝cfb2fef21）
**背景：** SA-073／074／076／078／079 先前驗收 FAIL 多為舊部署「旗標不存在 exit 2」，Redo swe 只交筆記而循環。PM 4d96713fa 改為 Deployed（rc.11），交 qa 重驗；lead 與 PM 實測 rc.11 `ommd --help` 已含 `--max-tokens`、`--run`、`--json-schema`、`--startup-download`、`--config`。另：這五項的舊 Redo 交接單「REQ：」欄可能引錯檔（/home/ubuntu/Workspace/oh-my-moda/handoff/TASKID-REQID-mismatch-coordinator.md），**以下列 REQ 為準**。

## 共同規則
- 只驗部署版 cfb2fef21；每個 ommd 呼叫 `timeout <秒> ommd … </dev/null 2>&1 | head -200`（互動用 PTY），只在沙盒（/home/ubuntu/Workspace/ommd-sandbox/<時間戳>），HOME＝沙盒假 HOME，開頭 unset OMMD_*／MODA_*／ANTHROPIC_*。
- 模型請求一律用 127.0.0.1 stub＋隨機 key；不讀金鑰檔。
- 每項：更新 `/home/ubuntu/Workspace/oh-my-moda/oh-my-moda/tests/acceptance/<ID>.sh` 與 `/home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/acceptance/<ID>.md`（檔尾加「## 重驗（rc.11，部署 cfb2fef21）」節），逐條 AC 表格（AC 取自下列 REQ，不沿用舊腳本只看 --help 的判法；能以 stub 驗行為的就驗行為）；末行 `QA 實測：PASS|FAIL（待 PM 判定）`。
- 真實 `~/.ommd/settings.json`、`~/.moda/auth.json` 前後 sha256 不變。
- 每項驗完即 commit（只 commit 該項兩個檔），訊息「驗收實測 <ID>: PASS|FAIL（qa）」，在本單 Reply 記 hash；全部完成後通知 PM 判定。

## 項目與 REQ（/home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/requirements/sa/）
1. **SA-073** `--max-tokens`：REQ-015-max-tokens.md（stub 記錄請求 body 的 `max_tokens` 等於旗標值）。
2. **SA-074** `--run`：REQ-016-run.md（注意 `-r` 已屬 `--resume`，REQ 若要求 `-r` 記為疑點，不判）。
3. **SA-076** `--json-schema`：REQ-019-json-schema.md。
4. **SA-078** `--startup-download`：REQ-021-startup-download.md（上輪 FAIL 為輸出文字 `Startup file downloaded to:` 與 REQ 要求 `Startup files downloaded` 不符，逐字比對）。
5. **SA-079** `--config`：REQ-022-config.md。

**不要做：** 不改程式碼、不改 backlog、不判 Done（PM 判定）、不讀印金鑰檔、不碰真實 ~/.claude.json。

## Reply
