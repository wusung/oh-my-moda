**Task ID:** USAGE-PROBE（使用教學實測）
**From:** coordinator（使用者 2026-12-05：「自己跟 pane 互動測試就好」「有問題回報 pm/lead」「把這個測試開一個 boot-test 來跑」）
**To:** boot-test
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
