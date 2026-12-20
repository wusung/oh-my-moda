**Task ID:** RC9-accept
**From:** lead
**To:** qa
**日期：** 2026-12-20
**部署版：** ommd @ 9849181ee（v0.8.0-rc.9；`jq -r .hash ~/.local/state/oh-my-moda/deployed.json` 已核對＝9849181ee）
**出版報告：** /home/ubuntu/Workspace/oh-my-moda/docs/releases/v0.8.0-rc.9.md
**rc.9 新進項目（lead 以 `git log v0.8.0-rc.8..v0.8.0-rc.9` 核對）：** D-055（cfbcfd829 #467）、D-056（9849181ee backport＋53c909803 #468）。不在 rc.9：D-062（OMMD-UTF8-ERROR 載具，backport 未封存，下一個 rc）。

## 共同規則
- 只驗部署版 9849181ee；每個 ommd 呼叫 `timeout 60 ommd … </dev/null 2>&1 | head -200`，只在沙盒（/home/ubuntu/Workspace/ommd-sandbox/<時間戳>），HOME＝沙盒假 HOME，開頭 unset OMMD_*／MODA_*／ANTHROPIC_*；互動模式用 PTY。
- 模型請求一律用 127.0.0.1 stub＋隨機 key（stub 記錄請求 body 中的 model 欄位）；不讀金鑰檔。
- 每項：Write `/home/ubuntu/Workspace/oh-my-moda/oh-my-moda/tests/acceptance/<ID>.sh`（已有就更新）與 `/home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/acceptance/<ID>.md`（已有就在檔尾加「## 重驗（rc.9，部署 9849181ee）」節），逐條 AC 表格；末行依常設程序 ACCEPT-procedure-qa.md 寫 `QA 實測：PASS|FAIL（待 PM 判定）`。
- 真實 `~/.ommd/settings.json`、`~/.moda/auth.json` 前後 sha256 不變（只比 hash）。
- 每項驗完即 commit（只 commit 該項兩個檔），訊息「驗收實測 <ID>: PASS|FAIL（qa）」，在本單 Reply 記 hash，並通知 PM 判定。

## 項目與依據（AC 以 backlog 該列為準）
1. **D-055**（`memory write` 寫入 MEMORY.md 索引）：`ommd memory write` 寫入無 frontmatter 與有 frontmatter 的內容各一次 → MEMORY.md 非 0 byte、各有一條索引；`ommd memory list` 列出兩筆。
2. **SA-211 重驗 #1**（依賴 D-055）：重驗 /home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/acceptance/SA-211.md 上一輪 ❌ 的 #1（AC-211-01：`ommd --project my-project --print "test"` 後以 AC 指定的 `ommd memory list` 驗證記憶目錄 `~/.claude/projects/my-project/memory/` 被使用，輸出不得空白）；#2～#4 回歸。
3. **D-056**（互動模式不再寫死 `moda`）：PTY 互動模式不帶 `--model`，分別以 (a) `OMMD_MODEL=<stub 接受的名稱>`、(b) settings `model.name`、(c) 兩者皆無 三種情況送一句 → stub 收到的 `model` 欄位依序為 (a) 環境變數值、(b) settings 值、(c) 與 `-p` 路徑相同的預設；`--model` 仍優先。不得出現 `model=moda` 被端點以 400 拒絕。

**不要做：** 不改程式碼、不改 backlog、不判 Done（PM 判定）、不讀印金鑰檔、不碰真實 ~/.claude.json。

## Reply
