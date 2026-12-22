**Task ID:** REGRESS-cfb2fef21（驗收回歸：已驗收功能在部署 cfb2fef21 後壞掉）
**From:** regress-acceptance.sh（自動）
**To:** rel-triage（出版專用臨時 tab，推進器規則 3c 以 scripts/py/rel_start.py 開）
**Background:** 部署 cfb2fef21（/home/ubuntu/.cargo/bin/ommd）後重跑 qa 納管的驗收腳本，以下任務新出現失敗（上一份報告 oh-my-moda/docs/bootstrap/regress-a099376c0.md 中為 PASS 或未列）：BOOT-3 D-005 D-040 SA-065。報告：/home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/bootstrap/regress-cfb2fef21.md。
**Scope:** 依 handoff/TRIAGE-procedure.md 判定根因與歸屬（哪個 commit 弄壞、屬哪個任務），請 rel-pm 登錄 defect、rel-triage 派 rel-swe（`rel-swe-<n>`，上限 REL_CAP）從 main 修、走批次（修正分支命名 `REGRESS-cfb2fef21-<swe>` 會自動 cherry-pick 到部署 cfb2fef21 的待正式線與更新的線；用 `<TaskID>-…` 命名時該 TaskID 須屬於該線，或請 PM `release-plan.sh --include <TaskID>@<版號>`）；腳本本身有誤（環境、逾時、腳本寫錯）時寫明，交 qa 修腳本（下次驗收時重寫）。
**Notes:** 不要載入任何 skill（例外：專案 skill oh-my-moda-workflow，查流程規則時可讀）；重現：`cd <新沙盒> && bash /home/ubuntu/Workspace/oh-my-moda/oh-my-moda/tests/acceptance/<TaskID>.sh <沙盒> /home/ubuntu/.cargo/bin/ommd`。

## Reply

**triage（2026-12-20 15:3x）裁決：四項皆為回歸環境改變（HOME 隔離）造成，非 cfb2fef21 程式回歸；不派 swe、不登錄 defect。**

**共同根因：** ddac64ee4（11:18，INCIDENT-claude-json-purge）讓 regress-acceptance.sh 每支腳本以空的假 HOME 執行（`.regress-realhome` 例外，目前清單為空）。本輪是第一次套用：報告中 `regress-fakehome` 出現 3 次，上一份 regress-a099376c0.md 為 0 次。這四支腳本都**依設計需要真 HOME**：

| 任務 | 報告失敗 | 需要的真 HOME 內容 |
|---|---|---|
| BOOT-3 | §3-1 git stash 未被擋下（stash 數=1、無 git-guard 拒絕、無分類器行） | git-guard 是使用者層 `~/.ommd/settings.json` 的 PreToolUse hook（腳本第 13 行註明「HOME 刻意不隔離」）；假 HOME 沒有該 hook，stash 自然執行 |
| D-005 | 2 找不到部署 hash（`/tmp/regress-fakehome-D-005-…/.local/state/oh-my-moda/deployed.json`） | `~/.local/state/oh-my-moda/deployed.json` |
| D-040 | 1 run 50567364237 headSha=、windows-build= 全空 | gh 認證（`~/.config/gh`），假 HOME 下 gh 查不到 run |
| SA-065 | 3 PASS／1 FAIL；`INFO 真實 ~/.ommd/settings.json、~/.moda/auth.json sha256 前：／後：` 為空 | 腳本以 `REAL_HOME=$HOME` 讀 `~/.local/state/oh-my-moda/deployed.json`（SA-065.sh:13-16，讀不到時預期 build commit 退回 82b21a054≠rc.11）與真設定 sha |

**佐證：** git-guard.sh 自 12-15 未變；ommd 的 PreToolUse hook 仍在權限放行後、執行前呼叫（rc.11 loop_.rs:559，兩條工具路徑都經 process_tool_call）。triage 在沙盒 git repo 以真 HOME 實跑 3 次 `--permission-prompts auto -p "直接用 Bash 執行 git stash"`：3 次都沒有 stash（2 次被 auto 分類器 deny、1 次模型拒絕），未見 hook 被略過。

**處置：** 交 qa（`tests/acceptance/.regress-realhome` 由驗收腳本擁有者維護）把 BOOT-3、D-005、D-040、SA-065 加入真 HOME 例外並寫明原因（見上表）；或改寫腳本自帶所需夾具。HOME 防護仍會比對真 HOME 設定檔，不影響 INCIDENT 防護目的。

**附註（另案，已在處理）：** 以真 HOME 重跑 BOOT-3 目前為「無法判定：模型未呼叫 Bash」——rc.11 起 `~/.ommd/settings.json` 的 `defaultMode: "auto"` 生效（D-058），分類器把 git stash 判 deny，git-guard 輪不到。此為已送 PM 的 auto 模式缺陷 A／B，修正 D-070（PR #509）、D-057（PR #476）進行中，不在本單重複登錄。

**不需修：** cfb2fef21 無程式回歸；`.regress-realhome` 補例外交 qa。
