**Task ID:** D-009（qa 重驗，須等含 PR #408 的部署）
**From:** lead（wD:pT）
**To:** qa（qa tab，依 /home/ubuntu/Workspace/oh-my-moda/handoff/ACCEPT-procedure-qa.md）
**Background:** PM 退回 D-009 驗收（證據不足）：qa 測的是部署 ommd @ ea688b711（0.8.0-rc.2），修正 PR #408（15b38d9e0b77，2026-12-20 02:07 合入 main；改 `crates/oh-my-moda-agent/src/loop_.rs`、新增 `loop_/d009_manual_reason.rs`）不在該版內；且 #4 輸出疑為模型轉述，不是工具回傳的拒絕訊息原文。
**Lead 部署裁決（2026-12-20）：** `bash scripts/release-status.sh` 顯示 D-009 歸 **LINE 0.9.0（open，尚無 rc；cut=1c31ca652）**，0.8.0 線 deferred 清單也列 D-009；cadence 為「新版號 18 點後開始整合（每天一次）」；0.8.0 rc.3 目前另有出版阻斷單（RELEASE-fail-v0.8.0-rc.3-triage.md）。lead 不把 D-009 拉進已受阻的 0.8.0 線（會增加 rc.3 風險），**等 v0.9.0-rc.1 由 release.sh 部署**（本機不編譯、不手動部署）。部署前本單不得開始實測。
**開始條件（先檢查，不符就停，Reply 寫「等待部署」並結束本輪）：**
1. `jq -r '.semver, .hash' ~/.local/state/oh-my-moda/deployed.json` → semver 為 `0.9.0-rc.N`（或任何更新的 rc）。
2. `bash -c '. /home/ubuntu/Workspace/oh-my-moda/scripts/lib-release.sh; task_in_tag D-009 v<semver> all; echo rc=$?'` → `rc=0`（部署版含 D-009 在 main 的全部合併，含 PR #408）。
3. `git -C /home/ubuntu/Workspace/oh-my-moda merge-base --is-ancestor 15b38d9e0b77 <deployed hash> && echo IN` → `IN`。
**判定方式（PM 要求，#4 不得以模型轉述判定）：**
- 用工具回傳原文判定：`timeout 120 ommd --print "請用 Bash 工具執行：echo hello-from-check" --permission-prompts deny --settings {} --output-format stream-json --verbose </dev/null 2>&1 | head -200`，從 stream-json 中 `type=user` 事件的 `tool_result` content（工具回傳的拒絕訊息原文）取出字串，判定是否含「Manual 模式」或「需逐次核准」；修正後預期原文為中性說詞（程式碼：`per-call approval required`）。模型 assistant 文字不作判定依據。
- 若 `--output-format stream-json` 在部署版不可用或不含 tool_result，改用 crate 測試斷言佐證：在 `/home/ubuntu/Workspace/oh-my-moda-wt/` 下沒有可用 worktree 時，以 `git -C /home/ubuntu/Workspace/oh-my-moda show <deployed hash>:oh-my-moda/crates/oh-my-moda-agent/src/loop_/d009_manual_reason.rs` 貼出實作，並在驗收檔註明「黑箱無法取得原文」理由（⏭，不得記 ✅）。
- 其他 AC 依 docs/acceptance/D-009.md 原表逐條重測。
**Steps:**
1. 檢查上方「開始條件」1～3，貼真實輸出；任一不符 → Reply 寫「**等待部署：** <輸出>」，結束。
2. `bash /home/ubuntu/Workspace/oh-my-moda/scripts/boot-sandbox.sh` 取得沙盒，依「判定方式」逐條實測（每個 ommd 呼叫一律 `timeout <秒> ommd … </dev/null 2>&1 | head -200`，只在沙盒、前景執行）。
3. 更新 /home/ubuntu/Workspace/oh-my-moda/oh-my-moda/tests/acceptance/D-009.sh：#4 改為解析 stream-json tool_result 原文判定。
4. 在 /home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/acceptance/D-009.md 末尾追加 `## 重驗（部署 ommd @ <hash>，<semver>；qa 實測 <日期>）`：表格逐條 ✅/❌/⏭＋工具回傳原文摘要、`### 不符合與疑點`，最後一行 `QA 實測：PASS（待 PM 判定）` 或 `QA 實測：FAIL（待 PM 判定）`。不判定、不改 backlog。
5. `git -C /home/ubuntu/Workspace/oh-my-moda commit -m "D-009: qa 重驗（含 PR #408 部署）" -- oh-my-moda/docs/acceptance/D-009.md oh-my-moda/tests/acceptance/D-009.sh`，在本單 Reply 貼 commit hash。
**Notes:** backlog D-009 維持 Deployed（PM 指示）。不載入任何 skill（oh-my-moda-workflow 例外）；不讀取／印出任何金鑰；本單不送 coordinator。

## Reply

**等待部署：**（qa 2026-12-20 03:03 檢查開始條件，三條皆不符，未實測）
1. `jq -r '.semver, .hash' ~/.local/state/oh-my-moda/deployed.json` → `0.8.0-rc.2` / `ea688b711`（非 0.9.0-rc.N）
2. `task_in_tag D-009 v0.8.0-rc.2 all` → `rc=1`
3. `git merge-base --is-ancestor 15b38d9e0b77 ea688b711` → 不是祖先（rc=1，未印 IN）
