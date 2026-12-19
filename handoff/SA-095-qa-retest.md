**Task ID:** SA-095（qa 重驗，REQ-075 Output style）
**From:** lead（wD:pT）
**To:** qa（qa tab，依 /home/ubuntu/Workspace/oh-my-moda/handoff/ACCEPT-procedure-qa.md）
**Background:** PM 退回 SA-095 驗收（證據不足）：最後一個 `## 重驗` 段（REQ-075）6 條 AC 全 ⏭、只有原始碼證據。
lead 事實核對（2026-12-20，git 實查）：
- PR #414（fd6e41905f2c）只新增 `docs/notes/swe/SA-095.md`（8 行筆記），**沒有程式碼變更**。
- REQ-075 實作檔（`crates/oh-my-moda-config/src/output_style.rs`、`output_style/`、`crates/oh-my-moda-agent/src/slash_commands.rs`）在已部署版本 ea688b711（0.8.0-rc.2，`~/.cargo/bin/ommd`）與 main 之間 `git diff --stat` 無差異。
- 結論：已部署的 ommd 已含 REQ-075 全部程式碼，**不需等新部署**；本次重驗以目前部署版實測即可（驗收檔標題寫部署 hash ea688b711，並註明「PR #414 無程式碼變更，部署版與 main 的 REQ-075 程式碼相同」）。
- 注意：PR #416（分支 SA-095-swe-20261878，/copy）實作的是 REQ-095，屬 SA-114，不在本次 REQ-075 重驗範圍。
**Scope:** 以已部署 ommd 在 `bash /home/ubuntu/Workspace/oh-my-moda/scripts/boot-sandbox.sh` 沙盒對 REQ-075（/home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/requirements/sa/REQ-075-output-style.md）AC-075-01～06 實測；能黑箱的一律實測，不得只給原始碼證據。
**黑箱實測要求（至少以下三類，每類貼真實輸出）：**
1. settings `outputStyle` 載入：沙盒 `.claude/settings.local.json` 寫 `{"outputStyle":"Concise"}`，執行 `timeout 120 ommd -p "說明什麼是 git rebase" </dev/null 2>&1 | head -200`，與未設定時同一提示的輸出比較（句數／有無前言）；再寫小寫 `"explanatory"`，確認行為等同 Default（AC-075-02 前半）。
2. output-styles 目錄載入：建立 `.claude/output-styles/terse.md`（frontmatter `name: Terse`、內文要求「每次回答只用一句話且以 TERSE: 開頭」），settings 設 `"outputStyle":"Terse"`，`timeout 120 ommd -p "..." </dev/null 2>&1 | head -200` 確認輸出以 `TERSE:` 開頭（AC-075-03）；再放一份 frontmatter 含未知欄位 `nmae: x` 與一份 YAML 語法錯誤的檔，確認仍以檔名可選用且不影響 Terse（AC-075-04）。
3. `--print` 下回應風格：上兩項即為 `-p` 實測；另以 `keep-coding-instructions: true／false` 兩份自訂風格各跑一次，比對回應差異（AC-075-06，能觀察到差異就記錄，觀察不到則 ⏭ 並寫原因）。
- `/output-style` 互動切換（AC-075-01 指令路徑、AC-075-02 後半、AC-075-05 權限提示）若互動輸入確實無法以合規方式（timeout＋printf 餵入，見 ommd 防護規定）驅動，才可 ⏭，並寫明嘗試過的指令與輸出。
**Steps:**
1. Read /home/ubuntu/Workspace/oh-my-moda/handoff/ACCEPT-procedure-qa.md 與 REQ-075-output-style.md。
2. Bash：`bash /home/ubuntu/Workspace/oh-my-moda/scripts/boot-sandbox.sh` 取得沙盒；`jq -r .hash ~/.local/state/oh-my-moda/deployed.json` 記錄部署 hash。
3. 依上面「黑箱實測要求」逐條實測（每個 ommd 呼叫一律 `timeout <秒> ommd … </dev/null 2>&1 | head -200`，只在沙盒、前景執行）。
4. 改寫 /home/ubuntu/Workspace/oh-my-moda/oh-my-moda/tests/acceptance/SA-095.sh 為上述 REQ-075 黑箱案例（可重跑；不要再用 `-p` 問模型「/copy 是否可用」這類自然語言判定）。
5. 在 /home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/acceptance/SA-095.md 末尾追加 `## 重驗（部署 ommd @ <hash>；qa 實測 2026-12-20；REQ-075-output-style.md）`：表格逐條 ✅/❌/⏭＋真實輸出摘要、`### 不符合與疑點`，最後一行 `QA 實測：PASS（待 PM 判定）` 或 `QA 實測：FAIL（待 PM 判定）`。不判定、不改 backlog。
6. commit 只提交驗收檔與腳本：`git -C /home/ubuntu/Workspace/oh-my-moda commit -m "SA-095: qa 重驗 REQ-075 黑箱實測" -- oh-my-moda/docs/acceptance/SA-095.md oh-my-moda/tests/acceptance/SA-095.sh`，貼 commit hash。
**Notes:** backlog SA-095 維持 Deployed（PM 指示）。不載入任何 skill（oh-my-moda-workflow 例外）；不讀取／印出任何金鑰；本單不送 coordinator。

## Reply
