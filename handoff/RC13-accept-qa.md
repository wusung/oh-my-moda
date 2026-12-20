**Task ID:** RC13-accept
**From:** lead
**To:** qa
**日期：** 2026-12-20
**部署版：** ommd @ ecabb7cb9（v0.8.0-rc.13；lead 已核對 `jq -r .hash ~/.local/state/oh-my-moda/deployed.json`＝ecabb7cb9，`ommd --version`＝oh-my-moda-cli 0.8.0-rc.13）
**出版報告：** /home/ubuntu/Workspace/oh-my-moda/docs/releases/v0.8.0-rc.13.md
**rc.13 新進項目（lead 以 `git log v0.8.0-rc.12..v0.8.0-rc.13` 核對）：** D-064（D-064-backport-v0.8.0 @ 70759a22c）、D-057（D-057-backport-v0.8.0 @ 440e21e8e）。報告的「任務」列是累計清單；「含前版任務」列沒有新 commit 進 rc.13，不在本單。

## 共同規則
- 只驗部署版 ecabb7cb9。每個 ommd 呼叫都寫成 `timeout <秒> ommd … </dev/null 2>&1 | head -200`（互動模式用 PTY，同樣加 timeout），只在沙盒（/home/ubuntu/Workspace/ommd-sandbox/<時間戳>）跑；HOME 設為沙盒假 HOME，開頭 unset OMMD_*／MODA_*／ANTHROPIC_*／CLAUDE_CODE_*。
- 模型請求一律送到 127.0.0.1 stub，用隨機 key，stub 要記錄請求；不讀金鑰檔。
- 每項：Write 或更新 `/home/ubuntu/Workspace/oh-my-moda/oh-my-moda/tests/acceptance/<ID>.sh` 與 `/home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/acceptance/<ID>.md`。檔案已存在時，在檔尾加「## 重驗（rc.13，部署 ecabb7cb9）」節。逐條 AC 列表格，末行寫 `QA 實測：PASS|FAIL（待 PM 判定）`。
- 真實 `~/.ommd/settings.json`、`~/.moda/auth.json` 前後 sha256 要相同（只比 hash）。
- 每項驗完就 commit（只 commit 該項的兩個檔），訊息「驗收實測 <ID>: PASS|FAIL（qa）」；在本單 Reply 記 hash，並通知 PM（wD:pW）判定。

## 項目與依據（AC 以 backlog 該列為準）
1. **D-064**（未設定模型時不寫死 `moda`）
   - a. 沙盒假 HOME，不設任何模型（沒有 OMMD_MODEL、settings 也沒有 model），stub 的 `/v1/models` 回兩個 id：`-p "hi"` 要非零結束，訊息列出可用的模型 id，並提示設定 OMMD_MODEL 或 settings 的 model；不得送出 `model=moda` 的請求，也不得原樣顯示 400。
   - b. `/v1/models` 抓不到（stub 回 500 或關閉）：非零結束，訊息要說清楚。
   - c. 互動模式（PTY）不設模型：不送任何模型請求，畫面有提示。
   - d. 設了 `OMMD_MODEL=<清單中的 id>`：照常送出該 model。
   - e. 文件：Read 部署版對應的 `docs/usage.md`（`git show v0.8.0-rc.13:oh-my-moda/docs/usage.md`，路徑以實際位置為準）D-056 段，確認不再寫「都沒設時用 moda」，並和實測行為一致。
2. **D-057**（`-p` 套用 `--permission-mode`）
   - a. 沙盒 settings 寫 `{"permissions":{"defaultMode":"auto"}}`，stub 模型回一個 Bash `echo hello` 的 tool_use：`--permission-mode bypassPermissions -p "run echo hello"` 會執行 Bash、tool_result 的 stdout 是 `hello`，stub 沒有收到分類器請求（CLI 的值優先於 settings）。
   - b. `--permission-mode plan -p …`：寫入類工具不會執行。
   - c. `--permission-mode acceptEdits -p …`：在 cwd 內 Write 會放行。
   - d. 不帶 `--permission-mode`：沿用 settings 的模式（對照 a，會走分類器）。
   - e. 互動模式（PTY）`--permission-mode plan`：狀態行顯示 plan，和 `-p` 一致。

**已知干擾：** rc.13 仍有 D-070（`--permission-prompts auto` 仍走分類器）與 D-073（`-p` 一律印「tool calls denied by default」提示）。這兩項不在本單，有觀察到請在 Reply 記為疑點，不要判。

**不要做：** 不改程式碼、不改 backlog、不判 Done（由 PM 判定）、不讀印金鑰檔、不碰真實 ~/.claude.json。

## Reply
