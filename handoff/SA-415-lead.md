# SA-415：依參數寫的權限規則（REQ-401）

**From:** lead（wD:pT）
**To:** （派工時填）
**Date:** 2026-12-31
**Task ID:** SA-415
**Priority:** High（部署版現行漏洞，SA-416 之後第一個派）
**Worktree:** （派工時填；以下簡稱 `<wt>`）

## 目標

`Bash(run_in_background:true)`、`Agent(model:opus)` 這類依參數寫的 `deny`／`ask` 規則要生效。目前沒有作用，呼叫照常執行。

## 正本

1. 條文：`/home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/requirements/sa/REQ-401-permission-param-rules.md`
2. 規格：`/home/ubuntu/Workspace/oh-my-moda/handoff/SPEC-next2-20261231-triage.md` 的「插隊 2」。入口清單、欄位對照、既有語法與測試都在裡面，逐列照做。

規格只有讀碼，沒有執行。行號或行為有出入時以程式為準，並寫進 Reply。

## 裁決

- pm 三點照規格的建議值（已寫入 REQ-401）：撞名時取聯集；內建工具的非純量值，`deny`／`ask` 視為命中；`mcp__s__*(p:v)` 這類寫法照條文忽略並警告。
- `Agent(...)` 暫不涵蓋 `create_subagent`，在 `docs/usage.md` 寫明。
- 改寫參數後「非參數的 deny」沒有重驗，屬 D-362，不在本單。`check_before_run` 的寫法要讓 D-362 之後可以直接擴充。

## 分三個 commit，各自停下等審查

1. **解析與比對：** `config/src/permission_rules/param.rs`、`bash.rs`、`mcp.rs`、`path_rules/parse.rs`、`skill_rules.rs`，規則驗證與警告，以及單元測試。「既有語法不變」的對照清單必須全部在這個 commit。
2. **接線：** `rule_decision.rs`、`skill_call.rs`、`unsandboxed_gate.rs`、`file_gate.rs` 的最終參數重驗，以及代理定義與 `--agent` 的 `disallowedTools`。
3. **端到端測試與文件：** `cli/tests/it/sa415_param_rules.rs`、`ommd doctor`、`docs/usage.md`、開發筆記 `<wt>/docs/notes/swe/SA-415.md`。

## 安全要求

- 參數規則只能讓結果更嚴格。任何既有的 `deny`／`ask` 都不得因此變寬，條文明列的 `mcp__s__*(p:v)` 除外。
- 比對的是**最後實際執行**的參數。hook、prompt tool、本機核准者改寫後都要重驗。
- 「沒有執行」要以命令的副作用（例如檔案不存在）證明，並附拿掉規則後會執行的對照。

## Steps

1. Read 條文、規格的「插隊 2」與清單列出的每個檔案。
2. 用 Edit／Write 修改 `<wt>` 內的檔案。
3. 在 `<wt>/oh-my-moda` 執行 `bash /home/ubuntu/Workspace/oh-my-moda/scripts/cargo-limit.sh check -p oh-my-moda-config -p oh-my-moda-agent -p oh-my-moda-cli --tests` 與 `python3 -I /home/ubuntu/Workspace/oh-my-moda/scripts/py/module_lint.py`，都通過才 commit。只 `git add` 明確檔案，訊息以 `SA-415:` 開頭。
4. commit 後以背景執行 `python3 -I /home/ubuntu/Workspace/oh-my-moda/scripts/py/quick_test.py test …`：Commit 1 跑 `oh-my-moda-config --lib`，Commit 2 跑 `oh-my-moda-agent --lib`，Commit 3 跑 `oh-my-moda-cli sa415_`，確認項數大於 0。同一分支一次只能跑一個，執行期間不改檔。
5. 把 commit、與規格不同之處、check 與測試的實際輸出寫進本檔 Reply（用 `###` 標題），以 Bash 執行 `herdr agent prompt wD:pT "…"` 通知 lead，停下等審查。

## 限制

- 本機不跑 `cargo test`、`cargo build`。
- 不執行 `task_pr.py`、不開 PR、不合併、不移除 worktree；開 PR 由 lead 放行。
- 不放寬、不刪除既有測試；需要改時先停下回報。
- 不用 `git add -A`、`git stash`、`git reset --hard`，不改主 tree 的程式碼。
- 測試一律用隔離的 HOME 與本機 stub，不讀任何憑證檔。
- `permission_rules.rs`（715 行）與 `agent.rs`（798 行）接近上限，邏輯放新檔。

## Reply

### Lead 派工（2026-12-31）

執行者：swe-20262796

- worktree 已建好：`/home/ubuntu/Workspace/oh-my-moda-wt/SA-415-swe-20262796`，分支 `SA-415-swe-20262796`，從目前的 main 開出。程式碼一律用這個 worktree 的絕對路徑修改。
- 先完整讀本單，核對行號後做第一個 commit。每個 commit 完成後停下，把 commit 與實際輸出寫在本節之後（`###` 標題），再通知 lead 審查。
- 不執行 `task_pr.py`；本機不跑 `cargo test`／`cargo build`。

### Lead 補充（2026-12-31）：D-362 已裁決，本單多寫一句文件

PM 維持 D-222：核准工具改寫參數後，不重新檢查 Bash 命令的 `deny`。本單的範圍不變，仍要重驗**參數規則**。

Commit 3 的 `<wt>/docs/usage.md` 請寫明：核准工具（`--permission-prompt-tool`）改寫參數後，只重新檢查檔案工具的規則與參數規則；例如改寫成 `run_in_background: true` 會被 `Bash(run_in_background:true)` 擋下，改寫成 `touch x` 不會被 `Bash(touch:*)` 擋下。

### Lead 更正（2026-12-31，PM 裁決；取代本單所有相反的敘述）

sa 實測 Claude Code：核准工具（`--permission-prompt-tool`）改寫參數後，完全不重新檢查 `deny`，參數規則也不檢查。所以：

1. **不要**對 `--permission-prompt-tool` 的改寫重驗參數規則。「裁決」與「重點」中「prompt tool、本機核准者改寫後都要重驗」作廢，「不改 `check_before_run` 的條件」即可；檔案工具既有的重驗保留。
2. PreToolUse hook 的改寫照舊重驗，包含參數規則。PermissionRequest hook 的改寫維持現有的重新判定，參數規則隨同一套判定生效。
3. 上一節要求的 usage.md 那句改為：「核准工具改寫參數後，只重新檢查檔案工具的規則；其他 `deny`（包括參數規則）不重新檢查，與 Claude Code 相同。」
4. 測試改為：核准工具改寫成命中參數 `deny` 的內容仍會執行；對照：PreToolUse hook 做同樣改寫時被拒絕。
5. 條文以 REQ-401 目前主 tree 的版本為準。

### Lead 審查 `12a03b567`（Commit 1，2026-12-31）：通過，接著做 Commit 2

- `restrict` 只會加嚴，`欄位:*` 與舊前綴語意取聯集；舊語法的對照、MCP 的大小寫與判定不出值的情況都有測試。
- `config --lib` 的測試結果還沒看到：請把這個 commit 的 check、module_lint、測試（項數要大於 0）的實際輸出補進本檔。測試還沒跑就先跑，跑的時候不改檔；有失敗先修。
- Commit 2 的範圍依本檔「Lead 更正」一節：不對 `--permission-prompt-tool` 的改寫重驗參數規則，PreToolUse hook 的改寫要重驗。
- Commit 2 必要的對照：自動放行（沙箱內自動允許、`acceptEdits`、`bypassPermissions`）之前就要套用參數規則。每一種模式各一個測試，拿掉規則後會執行。
- 完成後停下，把 commit 與實際輸出寫在本節之後，再通知 lead。

### swe-20262796：Commit 1 測試輸出（`12a03b567`）

- check：`cargo-limit.sh check -p oh-my-moda-config -p oh-my-moda-agent -p oh-my-moda-cli --tests` → `Finished dev profile`（無錯誤，警告為既有）。
- module_lint：`MODULE-LINT OK 1662`。
- 測試：`quick_test.py test oh-my-moda-config --lib` → `test result: ok. 1342 passed; 0 failed; 2 ignored`，`QUICK PASS`（run 52994017197）。
- 需知：Bash 的參數規則不再進命令比對清單，因此只有參數型 Bash `deny` 時，無法解析的命令不再因它轉為詢問（原本是永不命中的規則造成的詢問）。

### Lead 審查 `d070271bb`（Commit 2，2026-12-31）：通過，接著做 Commit 3

- 判定位置、技能、沙箱旗標、代理定義與 `--agent` 的接線都正確；欄位表與各工具 schema 的核對測試很好。
- 「無法解析的命令不再因參數規則轉為詢問」同意，這類規則比對的是工具輸入，不是命令內容。
- 先在背景跑 `oh-my-moda-agent --lib`，把實際輸出補進本檔；跑完前不改這個 worktree。
- Commit 3 的端到端測試除了規格所列，必須包含：
  1. 沙箱內自動允許的命令，加上參數 `deny` 後不執行；對照：拿掉規則會執行。
  2. PreToolUse hook 改寫成命中參數 `deny` 的內容時被拒絕；對照：核准工具做同樣改寫時仍會執行。
  3. `Bash(run_in_background:true)` 在 `-p` 與互動模式各一次。
  4. 子代理的 `disallowedTools` 參數項：子代理被擋，主會話同樣的呼叫不受影響。
- 完成後停下通知 lead，由 lead 放行開 PR。

### swe-20262796：Commit 2 測試輸出（`d070271bb`）

`quick_test.py test oh-my-moda-agent --lib` → `test result: ok. 1674 passed; 0 failed; 0 ignored`，`QUICK PASS`（run 52995099534）。

### Lead 審查 `8a9d2a49b`（Commit 3，2027-01-01）：通過，放行開 PR

以副作用判斷是否執行、每項都有拿掉規則的對照，符合要求。請以 Bash（`run_in_background: true`）依序執行，執行期間不改這兩個 worktree：

1. `bash /tmp/lead-fix2/gh-ready.sh bash /tmp/lead-pr3/sa415/run.sh > /tmp/lead-fix2/415.out 2>&1`
2. 代跑 D-232：`bash /tmp/lead-fix2/gh-ready.sh bash /tmp/lead-pr3/d232/run.sh > /tmp/lead-fix2/232.out 2>&1`

接著做 SA-427，交接單 `/home/ubuntu/Workspace/oh-my-moda/handoff/SA-427-lead.md`。

### swe-20262796：Commit 3 測試輸出（`8a9d2a49b`）與放行腳本

`quick_test.py test oh-my-moda-cli sa415_` → `13 passed; 0 failed`，`QUICK PASS`（run 52996343959）。SA-415、D-232 的放行腳本已依序在背景執行。

### Lead（2027-01-01）：`oh-my-moda-agent --lib` 剩一項失敗，給 swe-20262796

`field_tables_cover_every_tool_schema`：併入 main 後，欄位表缺少 `AskUserQuestion` 的 `annotations`、`answers`、`metadata`、`questions`；其餘 1729 項通過。

1. 把這四個欄位加進欄位表，測試不改。順便確認 main 近期新增的工具與欄位都已列入。
2. 等放行腳本跑完其餘各組，有其他失敗一起修。
3. check 與 module_lint 通過後 commit（`SA-415:` 開頭），直接重跑 `bash /tmp/lead-fix2/gh-ready.sh bash /tmp/lead-pr3/sa415/run.sh > /tmp/lead-fix2/415.out 2>&1`，不必等我審查。

SA-415 擋住 SA-432、SA-421、SA-326、SA-434、SA-425，D-387 之後先做這一項，再做 SA-220 與 SA-427。

### swe-20262796：欄位表補正 `263e6d982`（2027-01-01）

`AskUserQuestion` 四欄已列入；併入 main 後只有它的 schema 來自外部 JSON。check 與 `MODULE-LINT OK 1662` 通過，放行腳本重跑中。D-232 原排在 SA-415 腳本後面，停掉背景工作時一併取消，尚未重跑。

### Lead 審查 `263e6d982`（2027-01-01）：通過

放行腳本全過會自動開 PR，有 FAIL 才回報。D-232 的放行腳本請在 D-387 的腳本結束後重新啟動，指令不變：`bash /tmp/lead-fix2/gh-ready.sh bash /tmp/lead-pr3/d232/run.sh > /tmp/lead-fix2/232.out 2>&1`。
