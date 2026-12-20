**Task ID:** SA-064-accept
**From:** lead
**To:** qa
**日期：** 2026-12-20
**部署版：** ommd @ c01e74c31（v0.8.0-rc.6；~/.local/state/oh-my-moda/deployed.json）
**需求：** /home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/requirements/sa/REQ-064-auth-command.md（AC-064-01～05）
**依據：** PM 裁決 2026-12-20：SA-064 缺部署版驗收（docs/acceptance/SA-064.md 不存在），現在在 rc.6 驗。

## 驗收範圍
只驗 auth status／login／logout 本身與憑證檔（AC-064-01～05）。「登入後模型請求可用」屬 SA-221 Redo，不在本單。

## PM 指定注意
1. AC-064-02 要求 status 顯示「帳號識別」：確認 `auth status`（含 JSON 輸出）有可識別的欄位（provider／method／source 之類）；沒有就照實記 ❌。
2. 憑證檔路徑照現行 `~/.moda/auth.json`（沙盒 HOME 下）驗。SA-221 Redo 之後會改成 `~/.ommd/.credentials.json`，屆時 SA-064 隨 SA-221 回歸。

## Steps（每步：tool＋絕對路徑＋動作＋證據）
1. Read /home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/requirements/sa/REQ-064-auth-command.md，列出 AC-064-01～05。
2. Bash：`jq -r .hash ~/.local/state/oh-my-moda/deployed.json` 確認 c01e74c31，貼輸出。
3. Write 驗收腳本 /home/ubuntu/Workspace/oh-my-moda/oh-my-moda/tests/acceptance/SA-064.sh：一律用沙盒假 HOME（`/home/ubuntu/Workspace/ommd-sandbox/<時間戳>/home`），開頭 unset OMMD_*／MODA_* 憑證環境變數；login 用 127.0.0.1 stub＋隨機 key K（不用真實金鑰、不讀 ~/.config/litellm-moda/master_key）；每個 ommd 呼叫 `timeout 60 ommd … </dev/null 2>&1 | head -200`。不得碰真實 ~/.moda、~/.ommd、~/.claude、~/.claude.json。
4. Bash：執行腳本，逐條 AC 取證（status 未登入／已登入、JSON 欄位、login 寫檔 0600、logout 冪等、取消不殘留等依 REQ 內容）。
5. Write /home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/acceptance/SA-064.md：檔頭寫「部署 ommd @ c01e74c31」、沙盒路徑、指令；逐條 AC 表格（驗證指令／真實輸出摘要／✅❌）；最後一行 ACCEPTANCE PASS 或 FAIL。
6. Bash：真實 `~/.moda/auth.json`、`~/.ommd/settings.json`、`~/.claude.json` 前後 sha256 不變（只比 hash，不印內容），貼輸出。
7. Bash：`git -C /home/ubuntu/Workspace/oh-my-moda commit` 指定 tests/acceptance/SA-064.sh 與 docs/acceptance/SA-064.md，訊息「驗收實測 SA-064: PASS|FAIL（qa）」；Reply 貼 hash，並通知 PM 判定。

**不要做：** 不讀／不印金鑰檔，不改程式碼，不改 backlog，不判 Done（PM 判定）。

**Reply:**
