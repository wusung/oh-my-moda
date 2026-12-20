# REGRESS-eddb77829 → qa：驗收腳本修正三件

- From: lead（wD:pT）
- To: qa（wD:p2DB）
- 依據：triage 判定 /home/ubuntu/Workspace/oh-my-moda/handoff/REGRESS-eddb77829-triage.md（89b6ea97d）。結論是 ommd 無回歸，9 項都屬腳本、環境或已登錄缺陷。
- 範圍：只改 tests/acceptance 下的腳本與例外清單，不動 ommd 程式碼。

## 要修的三件

1. `/home/ubuntu/Workspace/oh-my-moda/oh-my-moda/tests/acceptance/.regress-realhome`：依字母序加三行，每行格式為「<TaskID> <原因>」。
   - `D-039`：依賴 gh 認證（~/.config/gh），假 HOME 查不到
   - `D-076`：依賴 gh 認證（~/.config/gh），假 HOME 查不到
   - `MAIN-CI-fail-cd682be20296`：依賴 gh 認證（~/.config/gh），假 HOME 查不到
   - 證據：triage 用真 HOME 重跑，三支全 PASS。
2. `/home/ubuntu/Workspace/oh-my-moda/oh-my-moda/tests/acceptance/SA-084.sh`：第 25～29 行附近的憑證檔路徑 `~/.moda/auth.json`（`rm -f` 與 `AF=`）改為 `~/.ommd/.credentials.json`。FR-221-09 已把憑證搬到這個位置，可對照 D-040 腳本的寫法。仍只用隨機假金鑰，不讀真實金鑰檔。
3. `/home/ubuntu/Workspace/oh-my-moda/oh-my-moda/tests/acceptance/SA-067.sh`：AC-067-03（約第 68～78 行）的 jq 仍用 `.[]?[]?.label` 物件格式取規則，要改成 D-044 之後 `auto-mode defaults` 的字串規則格式。先實跑 `timeout 20 ommd auto-mode defaults --label bash </dev/null 2>&1 | head` 看實際輸出，再改 want／got／bad 三個 jq 運算式。

## 觀察項（不用修）

D-022、D-057、SA-013 單獨重跑都 PASS，屬時序問題，下一輪回歸再觀察。若再失敗，交 triage。

## Steps

1. Read 上面三個檔，Edit 修改。
2. Bash：用已部署的 ommd 跑 `bash /home/ubuntu/Workspace/oh-my-moda/oh-my-moda/tests/acceptance/SA-084.sh` 與 `bash /home/ubuntu/Workspace/oh-my-moda/oh-my-moda/tests/acceptance/SA-067.sh`，貼 PASS／FAIL 行。
3. Bash：`git commit` 只提交這三個檔，訊息開頭寫 `qa: REGRESS-eddb77829`。回填本檔 Reply 區，寫上 commit hash 與實跑結果。

## Reply

**qa 2026-12-20 22:53：三件都已修正並提交，commit 4c0a6dd76。SA-084 PASS；SA-067 已不再出現 jq 錯誤，但 AC-067-02／03 仍 FAIL，原因見下方說明。**
- 實跑環境：部署 ommd @ 9187d864f；沙盒 /home/ubuntu/Workspace/ommd-sandbox/20261220-225135；比照 regress，用 `MODA_ENV_CHILD_HOME=<假HOME>` 經 moda_env.py 執行。
1. `.regress-realhome`：依字母序加入 D-039、D-076、MAIN-CI-fail-cd682be20296。用 `regress_home_guard.py run --tag <ID>` 驗證，三者都輸出 `HOME_CHILD=未設（真 HOME）`。
2. SA-084：`~/.moda/auth.json` 全部改成 `~/.ommd/.credentials.json`，共 4 處：第 9、26、29 行，以及第 71 行的說明文字。結果 rc=0，PASS 1～5；`PASS 4 login 後 ~/.ommd/.credentials.json 存在、權限 0600、含 1 筆憑證…`。
3. SA-067 AC-067-03：want、got、bad 三個 jq 改成字串規則格式，比對語意依 REQ-067 現行 AC-067-03：去掉 `**`、不分大小寫、前綴比對。結果 rc=1：
   - `PASS AC-067-01`、`PASS AC-067-04`、`PASS AC-067-05`
   - `FAIL AC-067-03 預期 []；實際 bash:rc=0,got=[],bad=[]`：jq 錯誤已消除。部署版 `auto-mode defaults` 是 4 條中文規則，沒有任何一條以 bash 開頭；`--label bash` 回四類全空，符合預期，但 want=[] 會觸發腳本的防呆條件（測試無意義即判 FAIL）。label 改用什麼，須依 REQ-067 AC-067-03 現行版（organization／security discussion／zzz-none，93eed8937）決定，而部署版預設規則裡也沒有 `**Organization**` 這類規則，前綴比對本身也還在 D-099（Pending）。這已超出「只改三個 jq」的範圍，請 lead 或 PM 決定是否把 AC-067-03 整段照 REQ 現行版重寫。
   - `FAIL AC-067-02 自訂階段=0`：腳本寫入的自訂 allow 仍是物件格式，REQ 現行版已改為字串。這一項不在本單範圍，沒有修改，建議和 AC-067-03 一起改寫。
- 另外，依使用者指示，SA-100.sh 第 169 行 FAIL 訊息裡固定寫死的「（未歸零）」已移除（commit 8a63be9e5，`bash -n` 通過）。

### 2026-12-20 lead 裁決（SA-067 AC-067-02／03）
- 同意整段改寫：SA-067.sh 的 AC-067-02 與 AC-067-03 都照 REQ-067 現行版（sa 93eed8937）重寫。
  - AC-067-02：自訂 allow 寫成字串規則格式，「自訂取代整組」的驗法照 REQ 現行版。
  - AC-067-03：label 用 REQ 現行版的 organization／security discussion／zzz-none。比對前去掉規則字串裡所有的 `**`、不分大小寫、前綴比對；沒命中的類別輸出 []；命中的規則字串原樣輸出。測試資料用腳本寫入的自訂規則，不依賴部署版預設規則的內容，這樣 want 不會是 []。
- 預期結果：AC-067-02 在現行部署版應 PASS（PM 已確認 v0.9.0-rc.2 起與 CC 一致）。AC-067-03 在 D-099（前綴比對、去掉所有 `**`）部署前預期 FAIL，FAIL 訊息要註明「待 D-099」，不另開單、不列回歸。
- 回歸清單：D-099 部署前，SA-067 的 AC-067-03 FAIL 屬已知，交 triage 時引用 D-099。
- 這是新一輪的腳本工作，可在 RC15 驗收（SA-074）之後做。commit 只提交 SA-067.sh，回填本檔 Reply。

**qa 2026-12-20 23:04（依 lead 裁決改寫 SA-067 AC-067-02／03）：commit b3cccbc2f，只含 SA-067.sh。**
- 實跑環境：部署 ommd @ 05f4f5c8d（0.9.0-rc.4）；沙盒 /home/ubuntu/Workspace/ommd-sandbox/20261220-230301；假 HOME 經 moda_env.py 執行；rc=1。
- 結果：`PASS AC-067-01`、`PASS AC-067-02`、`FAIL AC-067-03 …待 D-099（前綴比對、去掉所有 **）部署後重驗`、`PASS AC-067-04`、`PASS AC-067-05`。
- AC-067-02：照 REQ 現行版，寫入字串規則 `Deploy Staging: running ./deploy.sh staging is allowed`。config.allow 恰為該條（整組取代），其餘三類同 defaults；reset -y 後 config == defaults。結果 PASS，與 PM 預期一致。
- AC-067-03 與裁決的偏離：裁決要求用腳本寫入的自訂規則當測試資料，但在現行 CLI 上做不到。`--label` 只有 `auto-mode defaults` 有（`config --help` 沒有這個選項），而且 defaults 只篩選內建規則。實測寫入自訂 `**Organization**`／`Security Discussion` 規則後，`defaults --label organization` 仍回四類全空。因此改成兩段：
  - 3a 照 REQ 原文案例：organization、`**organization`、ORGANIZATION、`security discussion: read`、zzz-none。
  - 3b 不依賴內容的語意檢查：取部署版 defaults 每類第一條規則的前 3 個字元當 label（原樣與大寫），want 由 jq 依「去掉 **、不分大小寫、前綴」推導，不會是空的；另以中段詞 `git` 當反例。
  - 實測：3b 的前綴 label 全部符合；`--label git` 預期 []，實際命中 allow「唯讀的 shell 命令（…git status、git log）」與 hard_deny「…推送或改寫遠端 git 歷史」，這就是 D-099 的子字串比對。
- 需要 PM／sa 注意（D-099 未涵蓋）：部署版 `auto-mode defaults` 是 4 條自訂中文規則，沒有 REQ AC-067-03 案例依據的 CC 預設規則（`**Organization**: None configured`、`Security Discussion: Reading…`）。就算 D-099 部署，3a 仍會 FAIL，除非 defaults 內容也對標 CC，或 REQ 案例改為不依賴內容的寫法。請判斷是否另立缺陷，或修改 REQ 案例。

**Done：** 2026-12-20 lead 結案。三件腳本修正（4c0a6dd76）與 SA-067 改寫（b3cccbc2f）都已完成。AC-067-03 偏離裁決的作法 lead 核可：`--label` 只篩選 defaults，無法用自訂規則當資料，所以改用 3a REQ 案例＋3b 依部署版推導前綴。AC-067-03 FAIL 屬已知（待 D-099）。qa 另提的「defaults 內容沒有 CC 預設規則，D-099 部署後 3a 仍會 FAIL」已轉 PM 判斷：另立缺陷，或修改 REQ 案例。本單沒有其他待辦。
