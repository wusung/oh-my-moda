**Task ID:** RC11-accept
**From:** lead
**To:** qa
**日期：** 2026-12-20
**部署版：** ommd @ cfb2fef21（v0.8.0-rc.11；`jq -r .hash ~/.local/state/oh-my-moda/deployed.json` 已核對＝cfb2fef21，`ommd --version`＝oh-my-moda-cli 0.8.0-rc.11）
**出版報告：** /home/ubuntu/Workspace/oh-my-moda/docs/releases/v0.8.0-rc.11.md
**rc.11 新進項目（lead 以 `git log v0.8.0-rc.10..v0.8.0-rc.11` 核對）：** D-058（8839bd148 backport＝00ce5f44a #477）、SA-203 Redo（cfb2fef21 #493，前版任務 Redo 修正）。

## 共同規則
- 只驗部署版 cfb2fef21；每個 ommd 呼叫 `timeout <秒> ommd … </dev/null 2>&1 | head -200`（互動模式用 PTY，同樣 timeout），只在沙盒（/home/ubuntu/Workspace/ommd-sandbox/<時間戳>），HOME＝沙盒假 HOME，開頭 unset OMMD_*／MODA_*／ANTHROPIC_*。
- 模型請求一律用 127.0.0.1 stub＋隨機 key；不讀金鑰檔。
- 每項：Write／更新 `/home/ubuntu/Workspace/oh-my-moda/oh-my-moda/tests/acceptance/<ID>.sh` 與 `/home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/acceptance/<ID>.md`（已有就在檔尾加「## 重驗（rc.11，部署 cfb2fef21）」節），逐條 AC 表格；末行 `QA 實測：PASS|FAIL（待 PM 判定）`。
- 真實 `~/.ommd/settings.json`、`~/.moda/auth.json` 前後 sha256 不變（只比 hash）。
- 每項驗完即 commit（只 commit 該項兩個檔），訊息「驗收實測 <ID>: PASS|FAIL（qa）」，在本單 Reply 記 hash，並通知 PM 判定。

## 項目與依據（AC 以 backlog 該列為準）
1. **D-058**（settings 權限模式值接受 CC 寫法）：沙盒 settings 分別寫 `permissions.defaultMode`（或 `permissions.mode`，依 backlog 列）為 `"default"`、`"acceptEdits"`、`"plan"`、`"auto"`、`"dontAsk"`、`"bypassPermissions"`，以及舊 PascalCase `"BypassPermissions"`、`"AcceptEdits"`：每種都被接受（無 unknown variant／Invalid settings），`-p --output-format stream-json` 的 init `permissionMode` 與設定值對應（`default`↔Manual 依 backlog 列）。`--help` 寫法與接受值一致。
2. **SA-203 重驗 #2／#4／#6**（/home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/acceptance/SA-203.md）：**先修驗收腳本**（lead 裁決，PR #493 指出）：
   - #4：原 `grep -q 'exitplanmode'` 區分大小寫，永遠比不到 `ExitPlanMode`，改 `grep -qi`。另依 AC-203-04 本文補實測：stub 讓模型呼叫 ExitPlanMode（含 plan 標記）→ 核准後 plansDirectory 出現 plan 檔、權限 0600、內容含標記。
   - #6：原 `head -5` 被 stderr 佔滿且依賴模型回顯 "test plan"，改判：`--permission-mode plan -p "…"` exit 0、輸出無 `unexpected argument`、沙盒 `git status --porcelain` 為空（未寫來源檔）。
   - #2：`--help` 含 `/plan` 說明；PTY 互動 `/plan` 進入後狀態行含 `plan`、再 `/plan` 退出；非互動部分依 AC-203-02 測（-p 呼叫 ExitPlanMode 不阻塞、exit 0）。
   - 疑點請記入 Reply（不判）：AC-203-02 非互動「-p 呼叫 ExitPlanMode 輸出 plan 全文」與已登錄的 D-065（CC 在 -p 不提供 EnterPlanMode／ExitPlanMode）方向相反，請 PM 判定時一併處理。

**不要做：** 不改程式碼、不改 backlog、不判 Done（PM 判定）、不讀印金鑰檔、不碰真實 ~/.claude.json。

## Reply
