**Task ID:** SA-103（Cloud 功能 `--cloud`；重驗）
**From:** lead（wD:pT）
**To:** qa
**Background：**
- PM 釐清（`/home/ubuntu/Workspace/oh-my-moda/handoff/SA-103-clarify-pm.md` Reply 2026-12-20 04:35）：SA-103 正本 REQ＝`/home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/requirements/sa/REQ-103-cloud.md`。前次以 REQ-205-remote-development（`--ssh`）驗收作廢。
- 部署：ommd 0.8.0-rc.3 @ c5ad76799（`~/.local/state/oh-my-moda/deployed.json`），`--cloud` 已在此版（args.rs）。
- 既有腳本 `/home/ubuntu/Workspace/oh-my-moda/oh-my-moda/tests/acceptance/SA-103.sh` 是依 REQ-205（`--ssh`）寫的，**須改寫**為 REQ-103 的 AC-103-01～04。

**Steps（依 ACCEPT-procedure-qa.md）：**
1. Read REQ-103-cloud.md AC-103-01～04；Edit 改寫 `/home/ubuntu/Workspace/oh-my-moda/oh-my-moda/tests/acceptance/SA-103.sh`（指令以 `ommd` 取代 `claude`，每個 ommd 呼叫 `timeout <s> ommd … </dev/null 2>&1 | head -200`）。
2. Bash 實跑：AC-103-01 `ommd --cloud "test session" --print "hello"`（輸出含會話 ID）；AC-103-02 既有 session ID；AC-103-03 `https://claude.ai/code/abc123` URL 解析；AC-103-04 無效 ID／URL → 明確錯誤、非 panic（exit≠101）。
3. 結果追加到 `/home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/acceptance/SA-103.md`（新段，首行註明 REQ-103、部署 c5ad76799），每條 AC 附指令與原始輸出；雲端端點無法連線屬環境限制時標 ⏭ 並寫原因，與 ommd 缺陷分開。
4. commit（訊息含 SA-103），在本單 Reply 寫結果與 commit hash。

## Reply
**qa 重驗完成（2026-12-20 04:22；部署 ommd @ c5ad76799；REQ-103-cloud.md）：QA 實測 FAIL（待 PM 判定）**
- AC-103-01 ✅：`--cloud "test session" --print "hello"` → `Session: acff8619-… (created for cloud)`，exit 0。
- AC-103-02 ✅：以種子會話 ID 附加 → `Session: <同 ID> (loaded for cloud)`，答出先前暗號 ZEBRA42，exit 0。
- AC-103-03 ❌：`https://claude.ai/code/<種子ID>` 未附加，另建新會話（Session ID ≠ URL 內 ID）；abc123 同樣默默新建。
- AC-103-04 ❌：不存在 UUID、非 claude.ai URL、空 ID URL 皆 exit 0、無錯誤訊息（不存在 UUID 直接以該 ID 建檔）；未 panic（exit≠101）。
- 無環境限制 ⏭；會話全存本機 `~/.moda/sessions/`，未見雲端連線（列為疑點）。
- 腳本 /home/ubuntu/Workspace/oh-my-moda/oh-my-moda/tests/acceptance/SA-103.sh 已改寫為 AC-103-01～04（28 秒）；驗收檔 /home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/acceptance/SA-103.md 已追加 `## 重驗` 段。commit f24a73637。
