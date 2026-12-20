# v0.8.0-rc.5 驗收（lead → qa）

- 建立：2026-12-20 06:50 lead
- 部署：ommd 0.8.0-rc.5（release/v0.8.0 @ 8c0ebc370，docs/releases/v0.8.0-rc.5.md）
- 程序：依 /home/ubuntu/Workspace/oh-my-moda/handoff/ACCEPT-procedure-qa.md（步驟、驗收檔與腳本格式、最後一行 `QA 實測：PASS／FAIL（待 PM 判定）`）。推進器已交 SA-273；本單是其餘項目，SA-273 做完後接著做。

| Task ID | 範圍 | 備註 |
|---|---|---|
| SA-065 | 重驗 AC-065-01～04：`ommd doctor` 輸出基本資訊與各項檢查；`CLAUDE_CODE_DISABLE_NONESSENTIAL_TRAFFIC=1` 下顯示 `Auto-updates: disabled` 且不測 API；格式比照 REQ 範例 | PM 要求：上次 `## 重驗` 只有「（待 qa）」（e8e51ee65 批次追加）無實測，最近實測是 2026-12-16 部署 78bf1e5c 已過期。補表格與原始輸出；腳本 /home/ubuntu/Workspace/oh-my-moda/oh-my-moda/tests/acceptance/SA-065.sh 放 main |
| D-032 | 首次驗收（backlog D-032 列；一般 git repo 內讀 repo 外檔案不被 worktree 隔離拒絕、linked worktree 讀主 tree 可行、`--permission-prompts auto` 說明與行為一致） | 新建驗收檔與腳本 |
| D-033 | 首次驗收（backlog D-033 列；長回應／串流超過 30 秒不再被切斷，用假端點延遲回應） | 新建驗收檔與腳本 |
| SA-090 | 依 REQ-079（修訂版 e553e1fe9）重驗全部 AC | 憑證一律用假值；不得讀寫真實 ~/.ommd、~/.config 下任何金鑰 |
| SA-103 | 依 REQ-103 重驗 AC-103-03、04（前次 FAIL：URL 分支未解析 ID；不存在 ID／非 claude.ai／空 ID 不報錯） | 既有腳本 tests/acceptance/SA-103.sh |

每項完成即 commit（驗收檔＋腳本，`git -C /home/ubuntu/Workspace/oh-my-moda commit -- <絕對路徑…>`），全部完成後在下方 Reply 寫各項結果與 commit hash，通知 PM（wD:pW）判定。不改 backlog、不寫判定行。

## Reply
**Done：**（lead 2026-12-20，工作歸屬稽核結案）本單五項已由其他 qa 輪次完成，不再執行：D-032 Done（7100486e9）、D-033 Done（e896a7384）、SA-090 Done（53791936f）、SA-103 Done（4e8a62230）——推進器規則 6 開的 qa（wD:p26R）於 rc.5／rc.6 驗收；SA-065 由 /home/ubuntu/Workspace/oh-my-moda/handoff/SA-065-qa-retest.md 路徑在 rc.6 重驗 FAIL（1020de84d）→ PM 判 Redo（8198b836e），Redo PR 已開。本單無剩餘項目。
