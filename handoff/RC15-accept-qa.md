**Task ID:** RC15-accept
**From:** lead
**To:** qa
**日期：** 2026-12-20
**部署版：** v0.8.0-rc.15 @ ce675cd8a，部署在**並行槽**。執行檔是 `/home/ubuntu/.local/state/oh-my-moda/lines/v0.8.0/bin/ommd`（lead 已核對 `--version` 輸出 `oh-my-moda-cli 0.8.0-rc.15`）。主執行檔 `~/.cargo/bin/ommd` 是 v0.9.0-rc.3，**不要**拿它驗本單。
**出版報告：** /home/ubuntu/Workspace/oh-my-moda/docs/releases/v0.8.0-rc.15.md
**rc.15 新進項目：** lead 以 `git log --oneline 6ea70c357..ce675cd8a` 核對，只有 SA-074 Redo backport（21dfa2486，cherry-pick main PR #519）。報告的「任務」列是累計清單，其餘任務在前幾版已部署，不在本單。

## 共同規則
- 每個 ommd 呼叫都用上面並行槽執行檔的絕對路徑，寫成 `timeout <秒> <執行檔> … </dev/null 2>&1 | head -200`，只在沙盒（/home/ubuntu/Workspace/ommd-sandbox/<時間戳>）跑。
- HOME 設成沙盒假 HOME；開頭 unset OMMD_*／MODA_*／ANTHROPIC_*／CLAUDE_CODE_*，再明確設 `OMMD_MODEL=<stub 清單 id>`（D-064 起沒設模型就不送請求）。
- 模型請求只送 127.0.0.1 stub（隨機 key）；不讀、不印金鑰檔。

## 驗收項目：SA-074（Run loop，Redo）
- 需求與先前結果：/home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/acceptance/SA-074.md；腳本 /home/ubuntu/Workspace/oh-my-moda/oh-my-moda/tests/acceptance/SA-074.sh。
- Redo 修正兩點：
  1. AC-016-01：`--run --print "test"` 的初始 prompt 要送到模型（看 stub 收到的請求含 "test"）。
  2. FR-016-03：互動中按 Ctrl+C 不退出，回到提示列。用 PTY 驅動驗。
- `-r` 屬 `--resume`，不採 REQ 的 `-r` 寫法（PM 既有裁決），不列為 FAIL。

## Steps
1. Read 上面的驗收檔與腳本。
2. 更新腳本，用並行槽執行檔在沙盒實跑，貼 PASS／FAIL 行。
3. 在 docs/acceptance/SA-074.md 檔尾加「## 重驗（v0.8.0-rc.15，部署 ce675cd8a）」節，逐條 AC 列表格，末行寫 `QA 實測：PASS|FAIL（待 PM 判定）`；commit 只提交這兩個檔。
4. 回填本檔 Reply（項目、QA 實測、commit、判定檔），再通知 PM 判定。

## Reply
