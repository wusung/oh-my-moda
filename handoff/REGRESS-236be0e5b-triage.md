**Task ID:** REGRESS-236be0e5b（驗收回歸：已驗收功能在部署 236be0e5b 後壞掉）
**From:** regress-acceptance.sh（自動）
**To:** rel-triage（出版專用臨時 tab，推進器規則 3c 以 scripts/py/rel_start.py 開）
**Background:** 部署 236be0e5b（/home/ubuntu/.cargo/bin/ommd）後重跑 qa 納管的驗收腳本，以下任務新出現失敗（上一份報告 oh-my-moda/docs/bootstrap/regress-2c428478a.md 中為 PASS 或未列）：D-022 SA-242。報告：/home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/bootstrap/regress-236be0e5b.md。
**Scope:** 依 handoff/TRIAGE-procedure.md 判定根因與歸屬（哪個 commit 弄壞、屬哪個任務），請 rel-pm 登錄 defect、rel-triage 派 rel-swe（`rel-swe-<n>`，上限 REL_CAP）從 main 修、走批次（修正分支命名 `REGRESS-236be0e5b-<swe>` 會自動 cherry-pick 到部署 236be0e5b 的待正式線與更新的線；用 `<TaskID>-…` 命名時該 TaskID 須屬於該線，或請 PM `release-plan.sh --include <TaskID>@<版號>`）；腳本本身有誤（環境、逾時、腳本寫錯）時寫明，交 qa 修腳本（下次驗收時重寫）。
**Notes:** 不要載入任何 skill（例外：專案 skill oh-my-moda-workflow，查流程規則時可讀）；重現：`cd <新沙盒> && bash /home/ubuntu/Workspace/oh-my-moda/oh-my-moda/tests/acceptance/<TaskID>.sh <沙盒> /home/ubuntu/.cargo/bin/ommd`。

## Reply

**判定：不需修。** D-022 與 SA-242 均非 236be0e5b 引入的代碼回歸，皆為間歇性/環境問題，交 qa 觀察，不需 rel-swe 介入。

### D-022（FAIL，exit 1）— 間歇性 timeout，環境問題

- 失敗明細：FAIL 1 `--name alpha` rc=124（timeout），`--name alpha --print "x"` 在 60 秒內未返回。
- 實際重現：連續兩次執行 D-022.sh 均全 PASS（PASS 1-4），id 與 name 均正確（非佔位 UUID、name=alpha）。
- 根因：rc=124 表示 ommd 等待模型端點回應超時。該環境模型端點為 HTTP 402（錢包餘額不足），偶爾導致 `--print` 卡住。與 236be0e5b 代碼變更無關。
- 代碼未變更：`git diff 2c428478a..236be0e5b` 僅 SA-084 相關（auth/status.rs、SA-084.sh），與 session 管理（--name/--session-id/--resume/--continue）無關。

### SA-242（FAIL，exit 1）— 模型輸出間歇性帶前導空格，腳本 grep 模式嚴格

- 失敗明細：FAIL 2 輸出 `  def multiply(a, b):`（帶前導空格），腳本 grep `^def [a-z_][a-z0-9_]*\(.*\):$` 要求行首即 `def`，不匹配。
- 實際重現：第一次執行輸出 `  def multiply(a, b):`（FAIL）；第二次執行輸出 `def multiply(a, b)`（PASS）。`multiply` 本身是 snake_case，僅前導空格是否存在取決於模型輸出，屬模型行為不確定性。
- 根因：腳本提示模型「使用 2 空格縮排」，模型偶爾會在函數定義前加 2 空格縮排，導致 `^def` 不匹配。這是腳本 grep 模式未容忍前導空格，與 236be0e5b 代碼變更無關。
- 代碼未變更：`git diff 2c428478a..236be0e5b` 僅 SA-084 相關，與模型輸出/代碼慣例無關。

### 代碼變更確認

`git diff 2c428478a..236be0e5b` 僅 4 個文件，皆為 SA-084 backport（auth status JSON 增加 logout 後欄位、SA-084.sh 驗收腳本調整、文件）：
- oh-my-moda-cli/src/commands/auth/status.rs
- oh-my-moda-cli/src/commands/auth/status/tests.rs
- oh-my-moda/docs/notes/swe/SA-084.md
- oh-my-moda/tests/acceptance/SA-084.sh

與 D-022（session 管理）和 SA-242（模型代碼慣例輸出）均無關。

### 歸屬與後續

- 交 qa：D-022 與 SA-242 為間歇性失敗，下次驗收時重跑；若持續失敗，q
a 可考慮放寬 SA-242 grep 模式（允許前導空格）並檢查 D-022 模型端點可用性。
- rel-swe 無需介入，不派修正分支。

**結論：不需修。** 兩項失敗皆非代碼回歸，rel-swe 無需介入。

Co-Authored-By: Claude Code <noreply@anthropic.com>
