**Task ID:** USAGE-PROBE（使用教學實測）
**From:** coordinator（使用者 2026-12-05：「自己跟 pane 互動測試就好」「有問題回報 pm/lead」「把這個測試開一個 boot-test 來跑」）
**To:** qa（原 boot-test）
**Background:** platform 寫的 ommd 使用教學 `/home/ubuntu/Workspace/oh-my-moda/docs/usage.md`（§1–§11）多段標示「未端到端實測」。你的工作：**照教學逐段實際操作已部署的 ommd**，確認每個步驟「輸入什麼、看到什麼」與教學一致；不一致或 ommd 有問題就回報。你不寫程式、不改 usage.md。

**規則：**
1. 一律在新沙盒：`bash /home/ubuntu/Workspace/oh-my-moda/scripts/boot-sandbox.sh`（最後一行印出路徑），`cd` 進去後才執行 ommd。禁止在 `/home/ubuntu/Workspace/oh-my-moda` 或 `oh-my-moda-wt/*` 執行 ommd。
2. 一律用 `ommd-moda`（`~/.local/bin/ommd-moda`，接本機 proxy）。不讀、不印任何金鑰。
3. 互動模式用 pty 驅動（例：`script -qec "ommd-moda" /dev/null` 搭配延遲送鍵）。已知：打字不回顯（issue #1）、`-iutf8` 下中文退格會結束 session（issue #3）、預設迭代上限 10（issue #2，可用 `OMD_MAX_ITERATIONS=50`）——遇到時記錄，不重複回報。
4. hooks／CLAUDE.md／settings 測試只寫在**沙盒內**的 `CLAUDE.md`、`.claude/settings.json`；不改 `~/.claude/`。需要 `availableModels` 等設定時用沙盒的 `.claude/settings.json`。
5. `--permission-prompts auto` 只在沙盒用。

**coordinator 已實測（可直接引用，不必重測）：** §1 版本／`--list-models`／`-p`；§2 `-p`、`--output-format json`；§3 `/model` 列表（* 標目前）與 `/model gpt-oss-120b`（回 `Model switched to gpt-oss-120b`，下一輪生效）。觀察：每一輪回答後都重印 Suggestions 清單。

**Steps:**
1. 建沙盒並 `cd`；`ommd --version`、`jq -r .hash ~/.local/state/oh-my-moda/deployed.json` 記下版本。
2. 逐段實測 §4（`-c`、`-r <名稱>`、`--name`、`--no-session-persistence`）、§5（user／auto／deny 三種，含 deny 規則優先）、§6（CLAUDE.md 各層注入：放標記字串並確認回答帶標記）、§7（PreToolUse deny 擋下 Bash、Stop hook exit 2）、§8（`OMD_BASH_TIMEOUT_SECS=2` + `sleep 10`）、§9（沙盒 `.claude/settings.json` 的 `availableModels`，`--model` 不合規被拒、`/model` 過濾）、§10（記憶目錄 git-root 派生、`OMD_MEMORY_DIR`）。
3. 每段記 ✅ 與教學一致／❌ 不一致／⚠️ ommd 問題，附真實輸出（指令＋關鍵輸出行）。
4. Write 報告 `/home/ubuntu/Workspace/oh-my-moda/docs/bootstrap/usage-<部署hash>.md`：逐段結果表、問題清單（每項：重現步驟、實際、預期（對標 Claude Code）、建議歸屬：ommd 缺陷→lead／教學內容錯誤→platform）。`git -C /home/ubuntu/Workspace/oh-my-moda add <報告> && git -C /home/ubuntu/Workspace/oh-my-moda commit -m "USAGE-PROBE: <hash> <✅數>/<總數>" -- <報告>`。
5. 有問題時各送一行（附報告路徑）：ommd 缺陷 → lead（wD:pT）；需求／排序相關 → pm（wD:pW）。貼回傳 JSON。報告 commit 後推進器自動關本 tab。

**Notes：** 不要載入任何 skill；不用通知 coordinator；不要自行修程式或改 usage.md。

**補充（coordinator 21:5x 在 pane 實測 §4，請複驗並寫進報告）：**
- `ommd-moda --name tut-a`（互動）記住暗號後 `/exit`；同目錄 `ommd-moda -c -p "剛剛的暗號？"` → `Session: 3c9675e9-… (loaded)`、回「沒有暗號」：`-c` 未接續該目錄最近的互動 session。
- `ommd-moda -r tut-a -p "剛剛的暗號？"` → 回答正確「藍鯨42」，但顯示 `Session: 00000000-0000-0000-0000-000000000001 (loaded)`：具名互動 session 的 id 疑為固定佔位值，多個 session 可能互相覆蓋。

**補充 2（使用者 2026-12-05：「我手動開好了 herdr tab，boot-test 可以跟這個 tab 互動」）：**
所有 ommd 操作改在使用者開好的 shell pane **wD:pDH**（同在 qa tab）執行，讓使用者看得到過程：
- 送指令：`herdr pane send-text wD:pDH "<指令>"` 再 `herdr pane send-keys wD:pDH enter`
- 讀結果：`herdr pane read wD:pDH --source recent --lines 80`（互動模式要等回答出現再讀，可用 `herdr pane wait-output wD:pDH --match "<字串>" --timeout 120000`）
- 第一步先在 wD:pDH `cd` 到你建的沙盒。互動模式直接在 wD:pDH 跑 `ommd-moda`，不用 script 模擬 pty。
- 不要在 wD:pDH 以外的 pane 送鍵；使用者可能同時在看或輸入，送之前先 read 確認是 shell 提示或 ommd 的 `>` 提示。

**補充 3：第二階段——依 SA 需求做驗收測試（使用者 2026-12-05：「測完後，讓 boot-test 去讀 sa 的文件，做驗收測試。已完成的功能有符合 sa 要的」）**
教學實測（§4–§10）做完後，**不要先 commit 教學報告**，直接接著做第二階段；最後兩份報告一起 commit（推進器在 docs/bootstrap/ 有新 commit 就會關 tab）。
- 依據：SA 需求文件 `/home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/requirements/sa/REQ-*.md` 的驗收條件（AC-xxx），對照 backlog `/home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/requirements/backlog.md` 狀態為 **Deployed** 或 **Done** 的項目。
- 本輪範圍（依序，做到哪記到哪）：
  1. （2026-12-06 起改由 `handoff/ACCEPT-procedure-qa.md` 逐任務實測、寫 `oh-my-moda/docs/acceptance/<ID>.md`，推進器自動派；本程序不再做 Deployed 項目，直接從 2 開始。）
  2. 自舉 P0 相關（PARITY §P0：預設互動／`-p`、工具迴圈、CLAUDE.md、hooks、session 續接、模型可選）對應的 REQ。
  3. 狀態 Done 但 `/home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/acceptance/<TaskID>.md` 不存在者，抽 5 項。
- 每項：Read 對應 REQ，逐條 AC 用已部署的 ommd 在 wD:pDH（沙盒內）實測，記 ✅ 符合／❌ 不符合／⏭ 無法在 CLI 實測（說明原因），附真實輸出。不要讀程式碼下判斷，以實際行為為準。
- Write `/home/ubuntu/Workspace/oh-my-moda/docs/bootstrap/accept-<部署hash>.md`：每項一節（TaskID、REQ 路徑、逐條 AC 結果），最後彙總不符合清單。
- 一次 commit：`git -C /home/ubuntu/Workspace/oh-my-moda add <usage 報告> <accept 報告> && git -C /home/ubuntu/Workspace/oh-my-moda commit -m "USAGE-PROBE＋ACCEPT: <hash>" -- <兩個報告>`。
- 回報：不符合 SA 需求的項目 → pm（wD:pW，驗收與 Done 狀態由 PM 判定；使用者 2026-12-06：「調整為 qa 做執行驗收測試。pm 做判定」）；ommd 缺陷 → lead（wD:pT）。各一行附報告路徑，貼回傳 JSON。
