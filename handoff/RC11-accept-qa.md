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
qa 2026-12-20（部署 ommd @ cfb2fef21，oh-my-moda-cli 0.8.0-rc.11；沙盒 /home/ubuntu/Workspace/ommd-sandbox/20261220-141314-rc11，各情境假 HOME、unset OMMD_*／MODA_*／ANTHROPIC_*、127.0.0.1 stub＋隨機假金鑰）逐項結果，請 PM 判定：
- D-058：QA 實測 PASS，commit 3e14ba924（PM 已判 ACCEPTANCE PASS）。`permissions.mode` 與 `permissions.defaultMode` × 8 值（6 個 CC 值＋`BypassPermissions`／`AcceptEdits`）全部 rc=0、無解析警告，生效模式正確；負向對照 `bogusMode` → `settings 區段無法解析（fail-closed）`；`--help` 列 camelCase 值。**交接單的 init `permissionMode` 比對不可執行**：部署版 init 鍵僅 `claude_code_version,cwd,model,session_id,subtype,tools,type`，改以行為證據（stub 呼叫寫入工具，tool_result 帶出 Manual／AcceptEdits／Plan／DontAsk／auto 分類器／bypass 通過）。
  - 更正 D-058.md 疑點 3：`Tool Write not found` 是 stub 送 CC 工具名 `Write`，ommd 註冊名為小寫 `write`（參數 `path`）所致，bypass 下通過權限閘屬實；「-p 無寫入工具」的描述不正確。
- SA-203 重驗 #2／#4／#6：QA 實測 FAIL，commit 600e96ad7。已依 lead 裁決修腳本（#4 `grep -qi`、#6 改判 exit 0／無 unexpected argument／git status 空、#2 改 PTY）並依 PM 補充（a233890ce）改驗 AC-203-02 非互動段、#4 走互動 PTY。
  - #2 ❌：`/plan` 回 `Enabled plan mode…` 但不改變實際模式（之後寫入仍判 `Manual mode`；對照組 settings `mode=plan` 判 `Plan mode`）；第二次 `/plan` 仍回 Enabled，無法退出；狀態行固定 `⏵⏵ esc to interrupt 0 agents (Shift+Tab not supported)`，不顯示 plan。`--help` 含 `/plan` ✅；非互動（settings plan）`-p` exit 0、stdout 計畫文字、未寫檔 ✅。
  - #4 ❌（部分）：互動核准流程 ✅——y/n→審批選單（accept-auto／accept-manual／keep-planning）→選 1→`Plan approved. Switching to AcceptEdits mode.`，`~/.moda/plans/<id>-1.md` 0600、目錄 0700、內容＝plan 原文含標記；不可寫目錄 → tool_result `is_error` ✅。**但 `--help` 文件鍵 `permissions.plansDirectory`（及頂層 `plansDirectory`）被忽略**，只有 snake_case `permissions.plans_directory` 生效。
  - #6 ✅：`--permission-mode plan -p` exit 0、無 unexpected argument、git status 空；settings `mode=plan` -p 亦 ✅。
- 疑點（不判，交 PM）：
  1. AC-203-02 原文非互動「-p 呼叫 ExitPlanMode 輸出 plan 全文」與 D-065 方向相反——PM 已於 a233890ce 修訂，本輪依修訂驗；-p 工具清單仍含 EnterPlanMode／ExitPlanMode（D-065）。
  2. `--permission-mode <值>` 在 `-p` 下不套用（plan／acceptEdits／bypassPermissions／dontAsk 皆判 Manual；互動模式生效）。#6 依 lead 改判條件仍 PASS，但 `--permission-mode plan -p` 實際不在 plan mode。
  3. D-058：init 無 `permissionMode` 欄位（CC 有）。
  4. plan mode 下 ExitPlanMode 先被寫入閘擋成 y/n 提示；審批選單為編號輸入而非 OQ-2 裁決的方向鍵選單（AC-203-03，本輪未判）。
  5. keep-planning 也會寫 plan 檔；既有唯讀 plansDirectory 會被強制 chmod 0700 後寫入。
- 真實 ~/.ommd/settings.json（b449219e…）、~/.moda/auth.json（ce00c07b…）sha256 前後不變；未讀印金鑰檔、未碰 ~/.claude.json、未改程式碼與 backlog。
- 已 herdr 通知 PM（wD:pW）判定（agent prompt 已送達，PM 轉 working）。

**Done：** lead 2026-12-20 結案。qa 兩項皆已回報（D-058 PASS 3e14ba924、SA-203 FAIL 600e96ad7），PM 已判定：backlog D-058＝Done、SA-203＝Redo（v0.9.0，由推進器派 Redo；swe-20261996 進行中）。qa tab 已關，無剩餘項目。
