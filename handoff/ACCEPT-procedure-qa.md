**Task ID:** 由推進器 prompt 指定（「請執行 本檔（本輪部署 <hash>）。Task ID：<ID> <ID> …」）
**From:** coordinator（流程，依 skill reference/lifecycle.md 原 §4.2 C）
**To:** qa
**Background:** 使用者 2026-12-06：「調整為 qa 做執行驗收測試。pm 做判定」。部署後由 qa 依 REQ 驗收條件逐條實測，寫驗收檔；PM 讀驗收檔判定 PASS／FAIL 並標 Done／Redo。qa 只實測、不判定、不改 backlog。
**Scope:** 只做 prompt 列出的 Task ID；不改程式碼、不重新部署、不改 backlog、不寫判定行。
**Acceptance Criteria:**
1. 每個 Task ID 都有 `/home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/acceptance/<ID>.md`，並 commit 到 main（已存在的檔＝重驗，於末尾追加 `## 重驗` 段，見步驟 5）。
2. 每個 Task ID 都有可重跑的驗收腳本 `/home/ubuntu/Workspace/oh-my-moda/oh-my-moda/tests/acceptance/<ID>.sh`，與驗收檔一起 commit 到 main（使用者 2026-12-06：qa 的測試腳本納入 git 管理，供重驗、回歸、稽核重跑）。
3. 驗收檔最後一行是 `QA 實測：PASS（待 PM 判定）` 或 `QA 實測：FAIL（待 PM 判定）`。**不得寫 `ACCEPTANCE PASS`／`ACCEPTANCE FAIL`**，那一行由 PM 判定後補上。
**Artifact Location:** `/home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/acceptance/<ID>.md`、`/home/ubuntu/Workspace/oh-my-moda/oh-my-moda/tests/acceptance/<ID>.sh`
**Steps:**（每個 Task ID 做一次 2～6；做完一項就 commit 一項，推進器以 main 上的檔案判斷進度）
1. 建沙盒：Bash `bash /home/ubuntu/Workspace/oh-my-moda/scripts/boot-sandbox.sh`，最後一行是沙盒路徑；之後所有 ommd 指令都 `cd <沙盒> && python3 -I /home/ubuntu/Workspace/oh-my-moda/scripts/py/moda_env.py <bin> …` 執行（moda_env.py 在執行時注入 moda 金鑰，只進子行程環境；直接跑 `<bin>` 會因沒有金鑰被 proxy 擋：HTTP 400／no API key，使用者 2026-12-13）。禁止在 `/home/ubuntu/Workspace/oh-my-moda` 或 `oh-my-moda-wt/*` 執行 ommd。Bash `jq -r '.bin, .hash' ~/.local/state/oh-my-moda/deployed.json`，記下執行檔名與 hash。
2. 找驗收條件：Bash `rg -n "^\| <ID> \|" /home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/requirements/backlog.md`，從該列 Item／Notes 找出 REQ 編號；Bash `ls /home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/requirements/sa/REQ-NNN-*` 取得絕對路徑。找不到 REQ（例如 Source=user／defect）→ 改用 `handoff/<ID>-pm.md`、`handoff/<ID>-lead.md` 或 `handoff/<ID>-swe-*.md` 的 Acceptance Criteria。
3. Read 該 REQ（或交接單），把驗收條件逐條抄成清單（編號照原文）。
4. 寫驗收腳本，再用它實測（重驗時先 Read 既有腳本，條件有變才改）：Write `/home/ubuntu/Workspace/oh-my-moda/oh-my-moda/tests/acceptance/<ID>.sh`，格式：
   ```bash
   #!/usr/bin/env bash
   # 驗收腳本 <ID>（REQ：<絕對路徑>）。用法：bash <本檔> <沙盒路徑> <執行檔名，例 ommd>
   set -u; SB=${1:?沙盒}; BIN=${2:-ommd}; cd "$SB" || exit 2; fail=0
   ok()   { echo "PASS $1 $2"; }
   ng()   { echo "FAIL $1 $2"; fail=1; }
   skip() { echo "SKIP $1 $2"; }
   # 1 <條件原文摘要>
   out=$(timeout 20 "$BIN" <參數> </dev/null 2>&1)
   grep -q '<預期字串>' <<<"$out" && ok 1 "<說明>" || { ng 1 "<說明>"; echo "$out" | head -20; }
   # 2 … 每條驗收條件一段，編號照 REQ 原文
   exit $fail
   ```
   - 每條條件輸出一行 `PASS|FAIL|SKIP <#> <說明>`；有 FAIL 就 `exit 1`。需要的測試檔、hooks、settings、CLAUDE.md 由腳本在沙盒內自行產生，不改 `~/.claude/`、不依賴沙盒外的檔案；不讀不印任何金鑰。
   - 需要互動的：腳本內用 `script -qec "timeout 60 $BIN …" /dev/null` 搭配延遲送鍵；只能看原始碼的條件用 `skip <#> "原始碼證據，未黑箱：rg …"`（原始碼檢查寫在驗收檔，不放進腳本）。
   - **隔離 HOME（INCIDENT-claude-json-purge 2026-12-20）**：腳本開頭 `export HOME="$SB/<ID>-home"; mkdir -p "$HOME"`，所有 `~`／`$HOME` 路徑都落在沙盒；不得 rm／改寫真實 `~/.claude*`、`~/.moda`、`~/.ommd`。
   - **⏭／SKIP 只用於環境限制**（例：需 claude.ai 帳號、需實體裝置）。功能未實作、選項／子命令不存在（`unexpected argument` 等）一律 ❌／FAIL，不得寫「非 ommd 缺陷」；「需互動 TTY」要用 `script -qec` 或 herdr pane 實操（先例 SA-221 AC-09），不得 ⏭。
   - 不得引用 swe 或 platform 的測試報告當證據；不得估計或補寫輸出。
   - 實測：Bash `python3 -I /home/ubuntu/Workspace/oh-my-moda/scripts/py/moda_env.py bash /home/ubuntu/Workspace/oh-my-moda/oh-my-moda/tests/acceptance/<ID>.sh <沙盒> <bin> 2>&1 | tail -60`（回歸 regress-acceptance.sh 同樣經 moda_env.py 執行）；驗收檔的「真實輸出摘要」取自這次執行的輸出。
5. Write `/home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/acceptance/<ID>.md`：
   ```
   # 驗收實測 <ID>（REQ：<絕對路徑>；部署 <bin> @ <hash>；qa 實測 <日期時間>；腳本 oh-my-moda/tests/acceptance/<ID>.sh）
   | # | 驗收條件 | 驗證指令 | 真實輸出摘要 | 實測結果 |
   |---|---|---|---|---|
   | 1 | ... | ... | ... | ✅/❌/⏭ |
   ## 不符合與疑點
   - #n：實際…；預期（對標 Claude Code／REQ 原文）…
   QA 實測：PASS（待 PM 判定）   ← 全部 ✅ 才寫 PASS；任一 ❌ 寫 FAIL；有 ⏭ 時在上一節說明環境限制（全部 ⏭ 不得寫 PASS）
   ```
   **重驗**（該檔已存在＝上一輪驗收後 Redo 修正又重新部署；使用者 2026-12-06）：不覆寫、不刪舊內容。Bash `tail -5 <驗收檔>` 確認舊內容，再用 Bash heredoc 在檔案**末尾追加**一段，標題必須以 `## 重驗` 開頭（推進器與 PM 只看最後一個 `## 重驗` 之後的內容）：
   ```
   ## 重驗（部署 <bin> @ <hash>；qa 實測 <日期時間>；腳本 oh-my-moda/tests/acceptance/<ID>.sh）
   | # | 驗收條件 | 驗證指令 | 真實輸出摘要 | 實測結果 |
   |---|---|---|---|---|
   | 1 | ... | ... | ... | ✅/❌/⏭ |
   ### 不符合與疑點
   - #n：…（上一輪 ❌ 的條件逐條說明這次是否已修好）
   QA 實測：PASS（待 PM 判定）
   ```
6. Bash：`git -C /home/ubuntu/Workspace/oh-my-moda add oh-my-moda/docs/acceptance/<ID>.md oh-my-moda/tests/acceptance/<ID>.sh && git -C /home/ubuntu/Workspace/oh-my-moda commit -m "驗收實測 <ID>: PASS|FAIL（qa）" -- oh-my-moda/docs/acceptance/<ID>.md oh-my-moda/tests/acceptance/<ID>.sh`，貼 `git log -1 --stat` 真實輸出（skill reference/handoff.md §4.1 B.7）。
7. 全部做完：不必通知任何人。推進器偵測到驗收檔後會推 PM 判定；全部 commit 後自動關本 tab。ommd 缺陷（崩潰、與 Claude Code 明顯不一致）另送 triage 一行：`herdr agent prompt wD:pF8 "驗收實測 <ID> 發現 ommd 缺陷：<一句話>，見 <驗收檔絕對路徑>"`。

**Notes:** 不要載入任何 skill；不 prompt 自己；不送 coordinator；所有指令用 Bash tool 實際執行。本檔是常設程序，不需回覆 Received。
**回歸**：每次部署 PASS 後推進器以 `scripts/regress-acceptance.sh` 在新沙盒重跑所有 `tests/acceptance/*.sh`（報告 `oh-my-moda/docs/bootstrap/regress-<hash>.md`，新出現的失敗交 triage）。腳本要能在乾淨沙盒單獨重跑、5 分鐘內結束（個別例外列於 `scripts/py/regress_timeout.py`，一行一筆附理由；目前 SA-196 600 秒）。
