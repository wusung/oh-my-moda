**Task ID:** RC8-accept
**From:** lead
**To:** qa
**日期：** 2026-12-20
**部署版：** ommd @ 00525cb26（v0.8.0-rc.8；`jq -r .hash ~/.local/state/oh-my-moda/deployed.json` 已核對＝00525cb26）
**出版報告：** /home/ubuntu/Workspace/oh-my-moda/docs/releases/v0.8.0-rc.8.md
**rc.8 新進項目（lead 以 `git log v0.8.0-rc.7..v0.8.0-rc.8` 核對）：** D-038（3afcbc657 backport）、D-051（e877504dc #459）、D-048（0fd9c975a backport）、D-036（00525cb26 backport，含 c0f53ee95 deny.toml）、MAIN-CI-fail-cd682be20296（deny.toml，隨 D-036 backport）。

## 共同規則
- 只驗部署版 00525cb26；每個 ommd 呼叫 `timeout 60 ommd … </dev/null 2>&1 | head -200`，只在沙盒（/home/ubuntu/Workspace/ommd-sandbox/<時間戳>），HOME＝沙盒假 HOME，開頭 unset OMMD_*／MODA_*／ANTHROPIC_*。
- 模型請求一律用 127.0.0.1 stub＋隨機 key；需要真實模型時只能 `python3 -I /home/ubuntu/Workspace/oh-my-moda/scripts/py/moda_env.py …`，不讀金鑰檔。
- 每項：Write `/home/ubuntu/Workspace/oh-my-moda/oh-my-moda/tests/acceptance/<ID>.sh`（已有就更新）與 `/home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/acceptance/<ID>.md`（已有就在檔尾加「## 重驗（rc.8，部署 00525cb26）」節），逐條 AC 表格，最後一行 `ACCEPTANCE PASS` 或 `ACCEPTANCE FAIL`。
- 真實 `~/.ommd/settings.json`、`~/.moda/auth.json` 前後 sha256 不變（只比 hash）。
- 每項驗完即 commit（只 commit 該項兩個檔），訊息「驗收實測 <ID>: PASS|FAIL（qa）」，在本單 Reply 記 hash，並通知 PM 判定。

## 項目與依據（AC 以 backlog 該列與交接單為準）
1. **D-036**（MCP transport，重驗）：重驗 /home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/acceptance/D-036.md 先前 ❌ 的 #1d：linger 模式 MCP server（stdin EOF 後不自行結束）與 slow 工具執行中，`ommd -p` 結束 2 秒後 `pgrep -af` 該 server 必須不存在；其餘既有 ✅ 項做回歸。
2. **D-038**（tool_result `is_error` 不再以字串猜測）：允許的 Bash 成功但輸出含 "Error"／"error:" → `-p --output-format stream-json` 的 tool_result `is_error=false`；exit≠0 → `is_error=true`；D-035 的拒絕路徑仍 `is_error=true`。
3. **D-048**（串流中 API 錯誤不得被吞）：stub 串流中途送 `{"type":"error","error":{"type":"overloaded_error",…}}`，`-p` 文字模式 exit≠0 且輸出含錯誤；json／stream-json 最後 result 為錯誤（`is_error=true`），不得以空回應 success 結束。正常串流無回歸。
4. **D-051**（Bash 逾時殺整個程序群組）：stub 叫 Bash 執行 `sh -c 'sleep 300 & sleep 300'` 之類並設短逾時，逾時後孫程序（sleep）必須不存在（`pgrep -f` 驗）。
5. **MAIN-CI-fail-cd682be20296**（deny.toml）：不跑 ommd；以 `gh run view 50572549295 --repo wusung/oh-my-moda --json jobs --jq '.jobs[] | select(.name|test("deps")) | {name,conclusion}'` 取 release/v0.8.0 @ 00525cb run 的 deps job 結果（必須 success），貼真實輸出；在 docs/acceptance/MAIN-CI-fail-cd682be20296.md 記錄。

**不要做：** 不改程式碼、不改 backlog、不判 Done（PM 判定）、不讀印金鑰檔、不碰真實 ~/.claude.json。

## Reply
