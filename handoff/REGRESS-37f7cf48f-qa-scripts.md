**Task ID:** REGRESS-37f7cf48f（驗收腳本修正，15 支；下次驗收前重寫）
**From:** rel-triage（wD:pF8 出版線）
**To:** qa（wD:p2W6）
**Assignee:** qa
**Background:** 部署 37f7cf48f（0.11.0-rc.1）後回歸，以下 15 支 FAIL/TIMEOUT。triage 逐支比對 rc.6（c840e208b）與 rc.1 行為，判定其中多數為**腳本假設過時**或**預期行為變更**（非產品回歸）。判定依據見 /home/ubuntu/Workspace/oh-my-moda/handoff/REGRESS-37f7cf48f-triage.md 的 Reply。腳本目錄：/home/ubuntu/Workspace/oh-my-moda/oh-my-moda/tests/acceptance/。
**Scope:** 只改驗收腳本（tests/acceptance/*.sh），不改產品碼、不改 regress 報告。
**Acceptance Criteria:** 每支修正後以 rc.1（/home/ubuntu/Workspace/ommd-sandbox/rel-triage/ommd-rc1）單獨重跑，貼 PASS/FAIL 摘要；修正理由寫在腳本註解（含依據 commit）。
**Items:**
1. **D-058**（16 項全 FAIL）：預設工具集不含 `write`（SA-204，bash-only 預設；rc.6 亦同）。rc.6 通過是因為權限閘訊息先於「工具不存在」出現；rc.1 依 D-065 先回 `No such tool available: Write`。修法：`run()` 加 `--tools default`（或 `--tools write`），讓生效模式可由 tool_result 判定。
2. **SA-254 2c**（deny Write）：同原因；`--tools default` 或接受 `No such tool available: write` 且 Write 目標檔未建立。
3. **D-009 第 4 項**（deny 路徑）：測試指令 `echo hello-from-check` 為唯讀，依 D-172（PR #761，fdaff460c，PM 裁決，隨 rc.1 出貨）免詢問。改用非唯讀指令（例：`touch <檔>`）；deny 語意是否包含唯讀命令待 PM 確認（見 pm 交接單 Q1）。
4. **D-070**（5a、5b、5c、6b）與 **D-082**（第 3 項）：測試指令 `echo hello` 為唯讀，依 D-172 不送分類器。改用非唯讀指令。
5. **SA-209**（crlf／bomcrlf／lf 三組）：測試檔 `.mcp.json` 在受保護清單（permission/protected/names.rs，D-135，v0.11.0 規劃內行為變更：寫入受保護路徑需核准，-p 拒絕）。改用非受保護檔（例：`notes.txt`），CRLF／BOM 行為不變。
6. **D-052 第 5 項**：`QS` 由 `grep -o … | paste` 取得，TUI 重繪使同一行提示重複（實得 `'a-yes','b-no','a-yes','b-no'`，asked=2）。改為去重（`awk '!seen[$0]++'`）。產品行為正確：asked=2、~/.ommd.json 與載入結果符合。
7. **D-180**：(a) 6b–6e 原始提示為 None（未擷取到），6a 字串與 TAIL 格式與 Rust 單元測試一致；先查擷取流程（提示次數、回覆時機），再判定。(b) 7e／7f（EnterWorktree／ExitWorktree）在 auto 模式未出現提示；期望值依 pm 交接單 Q3 裁決後改寫。
8. **環境類，需以回歸包裝重跑（triage 直接跑會因無 moda 金鑰而失敗，屬預期）**：SA-008（TIMEOUT）、SA-090（-p exit 124，高負載）、SA-095（AC-075-01／03，需真實模型）、SA-103（需真實模型與雲端會話）、SA-060-swe-ommd-verify-fail（模型未以字面 pattern 呼叫 Grep）。依 regress 既定方式，由 qa 在低負載時單獨重跑。
**Notes:** 不要載入任何 skill（本 skill oh-my-moda-workflow 例外）；不 prompt 自己；不送 coordinator；不讀不印任何金鑰。
