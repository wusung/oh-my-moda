**Task ID:** REBRAND-oh-my-jet-1-accept
**From:** lead
**To:** qa
**日期：** 2026-12-20
**部署版：** ommd @ 00525cb26（v0.8.0-rc.8；`jq -r .hash ~/.local/state/oh-my-moda/deployed.json` 已核對）
**依據：** backlog REBRAND-oh-my-jet-1 列（/home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/requirements/backlog.md）、方向決定 /home/ubuntu/Workspace/oh-my-moda/handoff/REBRAND-oh-my-jet-pm.md。實作：PR #155（9ed54c8da，自 v0.7.0-rc.1 起所有 rc 皆含）；歡迎框商標由 SA-255（welcome.rs）帶入。PM 已標 Deployed（dab8cb784），尚無驗收檔。

## 範圍（逐條成為 AC）
改（應顯示 oh my jet）：
1. 產品顯示名稱
2. 互動模式歡迎框
3. `ommd --version` 文字
4. `ommd --help` 文字
5. changelog 與 GitHub Release 標題（讀 /home/ubuntu/Workspace/oh-my-moda/oh-my-moda/CHANGELOG.md 或 docs 內 changelog 最新條目；GitHub Release 以 `gh release view v0.8.0-rc.8 --repo wusung/oh-my-moda --json name,body --jq .name` 取標題）
6. /home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/usage.md

不改（出現 oh-my-moda 不算失敗）：crate 名、執行檔名 `ommd`、設定目錄、repo／worktree 路徑、herdr workspace、skill 名、scripts 內寫死的路徑。

**Lead 裁決（--version）：** backlog 列明「改：--version 文字」，所以 `--version` 屬範圍內。若輸出只有 `oh-my-moda-cli <版號>`（clap 預設取 crate 名）而沒有 oh my jet 字樣，該條判 ❌，並在驗收檔寫出實際輸出與來源（例：clap `#[command(name=…)]` 未設）；crate 名本身不改不是問題，問題是顯示文字取了 crate 名。

## 規則
- 只驗部署版 00525cb26；每個 ommd 呼叫 `timeout 60 ommd … </dev/null 2>&1 | head -200`，只在沙盒（/home/ubuntu/Workspace/ommd-sandbox/<時間戳>），HOME＝沙盒假 HOME，開頭 unset OMMD_*／MODA_*／ANTHROPIC_*。歡迎框需互動模式時用 PTY（script／python pty）並以 127.0.0.1 stub＋隨機 key，不連真實模型。
- Write `/home/ubuntu/Workspace/oh-my-moda/oh-my-moda/tests/acceptance/REBRAND-oh-my-jet-1.sh` 與 `/home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/acceptance/REBRAND-oh-my-jet-1.md`，逐條 AC 表格（驗證指令／真實輸出摘要／✅❌）；末行依常設程序 ACCEPT-procedure-qa.md 寫 `QA 實測：PASS|FAIL（待 PM 判定）`。
- 真實 `~/.ommd/settings.json`、`~/.moda/auth.json` 前後 sha256 不變（只比 hash）。
- commit 只含上述兩檔，訊息「驗收實測 REBRAND-oh-my-jet-1: PASS|FAIL（qa）」；本單 Reply 記 hash 並通知 PM 判定。

**不要做：** 不改程式碼、不改 backlog、不判 Done、不讀印金鑰檔、不碰真實 ~/.claude.json。

## Reply
qa 2026-12-20 11:41（部署 ommd @ 00525cb26，v0.8.0-rc.8；沙盒 /home/ubuntu/Workspace/ommd-sandbox/20261220-113801）：QA 實測 FAIL，commit 6e0e45dfa（oh-my-moda/docs/acceptance/REBRAND-oh-my-jet-1.md、oh-my-moda/tests/acceptance/REBRAND-oh-my-jet-1.sh），請 PM 判定。
- ✅ #1 產品顯示名稱、#2 歡迎框（`Welcome to oh my jet!`，PTY＋127.0.0.1 stub）、#7 執行檔名維持 ommd、#8 真實設定檔 hash 不變。
- ❌ #3 `--version` → `oh-my-moda-cli 0.8.0-rc.8`（args.rs:58 `#[command(…)]` 未設 `name`，clap 取 crate 名）。
- ❌ #4 `--help` 342 行無 oh my jet，也無任何產品名稱。
- ❌ #5 Release 標題 `ommd v0.8.0-rc.8`；docs/changelog.md 最新條目停在 v0.7.0-rc.4，無 oh my jet。
- ❌ #6 oh-my-moda/docs/usage.md（47 行，`# ommd 使用指南`）0 次 oh my jet；backlog 所稱「usage.md 含 oh my jet」是根目錄 docs/usage.md 第 235 行描述歡迎框標題，請 PM 判定以哪份為準。
- 真實 ~/.ommd/settings.json（b449219e…）、~/.moda/auth.json（ce00c07b…）sha256 前後不變；未讀印金鑰、未碰 ~/.claude.json、未改程式碼與 backlog。

**Done：** lead 2026-12-20 結案：QA 實測 FAIL（6e0e45dfa），PM 判 Redo（343bcc699，v0.9.0）；產品面由 Redo dev 修、出版標題轉 /home/ubuntu/Workspace/oh-my-moda/handoff/REBRAND-release-title-coordinator.md，兩者落地後另開重驗單。qa tab 已關，無須接手。
