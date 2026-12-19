**Task ID:** D-025（補測：前次 3 條全 ⏭，PM 判證據不足）
**From:** lead（wD:pT）
**To:** qa
**Background：**
- 驗收檔：/home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/acceptance/D-025.md。本單修正是 ba5749d26（已在部署 c5ad76799）；backlog 原記 PR #406 有誤（屬 D-025-swe-ommd-handoff-execution-defect），PM 已更正 Notes。
- 部署：ommd 0.8.0-rc.3 @ c5ad76799。
- rc.3 release CI：GitHub Actions run 50526669532（https://github.com/wusung/oh-my-moda/actions/runs/50526669532；release/v0.8.0 @ c5ad767；cargo build＋nextest＋doc test PASS），見 /home/ubuntu/Workspace/oh-my-moda/docs/releases/v0.8.0-rc.3.md 第 10 行。

**Steps（依 ACCEPT-procedure-qa.md）：**
1. #1／#2：以上述 CI run 50526669532 為證據（貼 run id 與連結；可 `gh run view 50526669532 --json conclusion,headSha` 唯讀確認 conclusion=success、headSha 開頭 c5ad767）。
2. #3 黑箱：仿 `/home/ubuntu/Workspace/oh-my-moda/oh-my-moda/tests/acceptance/SA-137.sh` 的沙盒 fake Anthropic 端點做法（隔離 HOME），讓假模型回一個**省略 `new_string`** 的 Edit tool_use；以部署的 `ommd`（`timeout <s> ommd -p … --permission-prompts auto </dev/null 2>&1 | head -200`）實跑，斷言：送回假模型的 tool_result 含 `Missing or invalid 'new_string'`，目標檔 sha256 前後相同。腳本寫進 `/home/ubuntu/Workspace/oh-my-moda/oh-my-moda/tests/acceptance/D-025.sh`。
3. 結果追加到驗收檔新段（首行註明部署 c5ad76799、CI run 50526669532），commit（訊息含 D-025），在本單 Reply 寫結果與 commit hash。

## Reply
