**Task ID:** D-117（驗收腳本準備；第二部分供 D-114 使用）
**From:** lead（wD:pT），依 PM 2026-12-22 要求
**To:** qa
**Assignee:** qa
**期限：** 第一部分在 D-117 合入前；第二部分在 D-114 派工前。

**Background：**
- D-117（尚未實作）：專案層設定檔（`.claude/settings.json`、`.claude/settings.local.json`、`ommd.json`）的 `bypassPermissions`、`auto`、`prompts: "auto"` 將不再生效，資料夾已信任也一樣。使用者設定、managed、命令列旗標不受影響。依賴專案層設定的驗收腳本之後會 FAIL。
- D-114（尚未實作）：互動模式會加入資料夾信任。以管線或 pty 啟動互動模式的腳本，之後可能卡在信任詢問。
- 規格：/home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/requirements/sa/ 下的 REQ-293（D-117 看 FR-293-13、AC-293-12）。

**Scope：**
1. **D-117：** 改寫 /home/ubuntu/Workspace/oh-my-moda/oh-my-moda/tests/acceptance/SA-267.sh，把專案層的 `bypassPermissions` 改為 `--permission-mode` 旗標或使用者層設定，驗收意圖不變。再盤點 /home/ubuntu/Workspace/oh-my-moda/oh-my-moda/tests/acceptance/ 與 /home/ubuntu/Workspace/oh-my-moda/scripts/ 其他有同樣依賴的腳本，一併改寫。
2. **D-114：** 盤點同兩處以管線或 pty 啟動 ommd **互動模式**的腳本，只列清單，不改寫。

**Steps（每步貼真實輸出）：**
1. Read /home/ubuntu/Workspace/oh-my-moda/AGENTS.md 與上列規格。
2. 用 rg 搜尋 `defaultMode`、`bypassPermissions`、`"mode"`、`prompts`，逐一 Read 命中的腳本，判斷設定寫在哪一層。注意舊鍵 `permissions.mode` 與 PascalCase 舊值。只出現關鍵字、但用旗標或使用者層的，列為「不受影響」。
3. 用 Edit 改寫受影響的腳本。
4. 在沙盒用目前已部署的 ommd 重跑每一支改過的腳本，貼結果；現行版本也必須維持原本的 PASS。原本就 FAIL 的，附改寫前的結果對照，不要為了 PASS 放寬斷言。
5. 用 rg 搜尋 pty、`script -q`、`tmux`、管線輸入等啟動方式，完成第二部分清單。
6. 以明確 pathspec commit 改過的腳本（訊息以 `D-117: ` 開頭，不用 -c user.name／email），貼 `git log -1 --stat`。
7. 用 Edit 在本單 Reply 寫結果。

**Acceptance Criteria：**
1. Reply 有兩張表：D-117（腳本、設定層、是否受影響、處置、重跑結果）與 D-114（腳本、啟動方式、預期影響）。
2. 沒有驗收腳本再依賴專案層設定來取得免核准；若腳本的目的就是驗證專案層設定，列出並說明，由 lead 裁決。
3. 改過的腳本在目前部署版的結果不比改寫前差。

**限制：**
- 不改產品程式碼、不改 backlog、不判定驗收。
- 執行 ommd 一律在沙盒內，並直接包 timeout：`timeout 60 ommd … </dev/null 2>&1 | head -200`。
- 不印出環境變數的值；不讀不印 ~/.config/litellm-moda/master_key、~/.config/claude-oauth/*、~/.config/nvidia/*。

## Reply

**Received／完成：** qa，2026-12-22。開工時 repo `c6000cdb7`、`wc -l AGENTS.md`＝45；部署版 `05f4f5c8d`（oh-my-moda-cli 0.9.0-rc.4）。

**結論**
- D-117：依賴專案層免核准的腳本只有 `SA-267.sh`（情境 1e、1f），已改寫並提交 `21c04b256`。改寫前後都是 9 項 PASS、0 FAIL、rc=0。
- 沒有腳本以「驗證專案層權限模式」為目的，無需 lead 裁決。AC-293-12 目前也沒有任何腳本涵蓋，D-117 驗收時要新寫。
- D-114：49 支驗收腳本會受影響或需確認，另有 4 支 `scripts/` 腳本（表二）。

### 表一：D-117

判定方式：rg（不分大小寫，含 `permissions.mode` 與 PascalCase）找命中，再看設定寫入路徑與啟動參數。未改的腳本沒有重跑。

| 腳本 | 設定層 | 受影響 | 處置 | 重跑結果 |
|---|---|---|---|---|
| SA-267（1e on-project、1f prio） | 專案層 `.claude/settings.json` 的 `permissions.mode` | **是** | 專案檔只留 `mcpEventSubscriptions`；兩情境改用 `--permission-mode bypassPermissions`；斷言未改 | 前 9 PASS／後 9 PASS，rc=0 |
| SA-267 其餘情境、D-050、D-057、D-058、D-063、SA-039、SA-203、SA-253、SA-254 | 假 HOME 的使用者層（部分另加旗標） | 否 | 不改 | — |
| D-025、D-034（含 PascalCase）、D-060、SA-137、SA-180（`"Auto"`） | `--settings <檔>`（部分另加旗標） | 否（前提見下方說明 2） | 不改 | — |
| BOOT-3、D-009、D-023、D-028、D-032、D-035、D-036、D-038、D-040、D-051、D-052、D-059、D-066、OMMD-UTF8-ERROR、REBRAND-oh-my-jet-1、SA-043、SA-060-swe-ommd-handoff-location-defect、SA-060-swe-ommd-verify-fail、SA-091、SA-093、SA-100、SA-117、SA-133、SA-153、SA-172、SA-196、SA-200、SA-201、SA-210、SA-240、SA-242、SA-245、SA-252、SA-255、SA-271、SA-272 | 旗標 `--permission-mode`／`--permission-prompts` | 否 | 不改 | — |
| D-005、D-048、SA-013、SA-016、SA-202、SA-273 | 只有關鍵字（stub 的 `mode`、註解、hook 名稱等） | 否 | 不改 | — |
| D-033、D-052、D-066、SA-067、SA-095、SA-113、SA-124、SA-172、SA-204、SA-221、SA-272、SA-273 | 有寫專案層設定檔，但不含權限模式或 `prompts` | 否 | 不改 | — |
| `scripts/lib-roles.sh`（swe-ommd-start／ensure／reload 共用） | 旗標 | 否 | 不改 | — |
| `scripts/chat/settings.json`、`scripts/py/review_start.py` | `--settings`，值為 `dontAsk` | 否 | 不改 | — |
| `scripts/tests/` 的命中（test_chat_tab、test_review_stuck、test_gitleaks_scan、pr-flow-test、pump-blocker-test） | 測試字串，不啟動 ommd 讀專案設定 | 否 | 不改 | — |

說明：
1. 1e、1f 不能只改用使用者層。部署版只讀第一個可讀的設定檔（`candidate_settings_paths()`，專案層在前），專案檔存在時使用者層的權限不生效。旗標在 D-117 前後都有效。
2. `--settings` 那一列假設 D-117 把它視為命令列來源、不算專案層。FR-293-13 只寫「命令列旗標不受影響」，請 lead 在 D-117 設計中確認。

重跑輸出（節錄，PASS 行原文截短）：
```
改寫前（git show HEAD 版，沙盒 d117-base-195222）rc=0：PASS 1a 1b 1c 1d 1e 1f 2a 2b 2c
改寫後（沙盒 d117-new-195316）rc=0：PASS 1a 1b 1c 1d 1e 1f 2a 2b 2c
  [on-project] rc=0 subscribe=1｜事件=MCP ev267: [info] EVT267-PUSHED|…|resource updated ev://EVT267-SUBSCRIBED
  [prio 專案 false／使用者 true] subscribe=0｜事件=
  專案層設定檔內容：{"mcpEventSubscriptions":true}／{"mcpEventSubscriptions":false}
```
`git log -1 --stat`：
```
21c04b256 D-117: SA-267 改用 --permission-mode 旗標免核准，不再依賴專案層 bypassPermissions
 oh-my-moda/tests/acceptance/SA-267.sh | 11 ++++++-----
 1 file changed, 6 insertions(+), 5 deletions(-)
```

### 表二：D-114

靜態盤點，依 REQ-293 推論；D-114 未實作，影響未實測。「清 env」＝腳本開頭清掉所有 `OMMD_*`，外層設 `OMMD_TRUST_WORKSPACE=1` 傳不進去。

**A. pty 啟動互動模式：會停在信任對話框（FR-293-01），後續輸入送不到提示列**

| 腳本 | 啟動方式 | 清 env | 預期影響 |
|---|---|---|---|
| D-017、D-057、D-063、D-064、SA-016（6pty）、SA-074（ac1c、fr3）、SA-096、SA-100、SA-131（P）、SA-133（a3-tty）、SA-134（c1p）、SA-202（i1）、SA-203、SA-221（pty9）、SA-251、SA-253（i1）、SA-267（2b、2c）、SA-294 | 內嵌 Python pty | 是 | 互動項 FAIL 或逾時 |
| D-052（AC 5） | 內嵌 Python pty，依序回 y／n | 是 | 信任詢問早於 MCP 核准，y／n 會送給錯的對話框 |
| D-056、REBRAND-oh-my-jet-1、SA-176（12）、SA-196（G7 i1、i7） | `script -qec`＋管線輸入 | 是 | 互動項 FAIL 或逾時 |
| SA-137（run_i）、SA-180、SA-197、SA-200、SA-201、SA-210（`sa210_pty.py`） | Python pty | 否 | 互動項 FAIL 或逾時 |
| D-023（1）、SA-066（:96）、SA-110、SA-271、SA-272（2） | `script`＋管線或 FIFO | 否 | 互動項 FAIL 或逾時 |
| D-020（1、2） | Python pty | 否 | **可能假 PASS**：只看行程未被終止，停在對話框也算 ALIVE |
| SA-255 | `script -qec`＋管線 | 否 | AC 1 FAIL；AC 2 **可能假 PASS**（只斷言某字串不存在） |
| SA-018（2） | `script -q`＋管線 | 否 | 兩次都停在對話框，驗不到 `--verbose` 差異 |

**B. 沒有 `-p` 且 stdin 非終端機：FR-293-04，結束碼 1**

| 腳本 | 啟動方式 | 清 env | 預期影響 |
|---|---|---|---|
| D-008（2a、2c） | `--resume <id>`，`</dev/null` 或管線送 prompt | 是 | FAIL（預期 rc=0） |
| SA-001（全部 7 項） | `ommd "<prompt>" </dev/null` | 否 | FAIL |
| SA-062（4b） | `--resume <id>`，沿用呼叫端 stdin | 否 | FAIL（預期 rc=0） |
| D-023（9）、SA-200（9）、SA-197（:207） | `ommd </dev/null`、`ommd --bare </dev/null` | 否 | **假 PASS 或失去鑑別力**：斷言只看某些字元或字串不存在。D-023、SA-200 現在就只收到一行「no prompt given」錯誤 |
| D-005（1、3、5 部分） | `ommd … "test"`，沿用呼叫端 stdin | 否 | 只斷言 rc≠2，仍 PASS 但失去鑑別力 |

**C. 受判定順序影響，請 lead 定案**

| 腳本 | 啟動方式 | 問題 |
|---|---|---|
| D-019（9）、SA-196（G5、G7-09b） | 無 `-p` 的 `--max-turns 3` | 期望 rc=2；參數檢查須早於信任判定，否則變 rc=1 或出現對話框 |
| SA-039（3d）、SA-091（4） | 無 `-p` 的 `--output-format stream-json` | SA-039 期望訊息含 `requires --print`；SA-091 只看非零結束碼 |
| SA-104、D-071、SA-062 | `--bg`／`--background` 加 `-p`，無終端機 | FR-293-14 要求無終端機時報錯，FR-293-10 又說 `-p` 不因未信任而失敗；兩者並用時適用哪條未寫明。若報錯，三支的背景情境都無法建立。SA-104 另有 pty `attach`，依 FR-293-14 不詢問 |
| SA-205、SA-207、SA-212（4） | `--device-code-flow`、`--ssh`、`--remote-control-client`，無 `-p`、無終端機 | 規格未寫是否詢問 |

**D. `scripts/`**

| 腳本 | 啟動方式 | 預期影響 |
|---|---|---|
| swe-ommd-start.sh、swe-ommd-ensure.sh、swe-ommd-reload.sh | `herdr pane run` 在 worktree 啟動 `ommd-moda` 互動模式 | 本機目前沒有 `~/.config/ommd/trusted-folders`，部署 D-114 後會停在對話框。`ommd_status` 不認得這個畫面。可由使用者先信任主 checkout，依 AC-293-05 涵蓋其 worktree |
| py/ui_capture.py（`ui-scenarios/*.json`） | herdr pane，每次用全新暫存目錄 | 每次都會詢問。三個情境檔已有信任步驟，但文字須與 ommd 對話框一致，要實測 |

不列入：只用 pty 或管線跑子命令的 SA-064、SA-084、SA-086、SA-088、SA-090、D-040（`auth login`、`setup-token`、`mcp add-json`、`import`）。FR-293-03 規定子命令不詢問，但只舉例 `auth`、`plugin`、`mcp`、`doctor`；`setup-token`、`import` 請一併確認。tmux 只出現在 hooks 測試字串，沒有腳本用它啟動 ommd。

**給 D-114 的建議**
1. 改寫時在各腳本的 ommd 呼叫加 `--trust-workspace`，或在清 env 之後 export `OMMD_TRUST_WORKSPACE=1`。只在 `regress-acceptance.sh` 設環境變數不夠，A 區多數腳本會清掉它。部署版尚無此旗標，應在 D-114 合入時一起改。
2. 另一個 `-p` 的連帶影響：SA-172（AC-172-04）把 `allow` 寫在專案層。FR-293-10 生效後該規則在未信任資料夾會被忽略，測試仍 PASS，但驗不到「allow 不穿透」，也要加信任。

**裁決完成：**（lead 2026-12-22）接受本單結果，SA-267 的 diff 已核對，斷言未放寬。(1) `--settings` 算命令列來源，不算專案層。(2) `--bg` 加 `-p` 適用 FR-293-10。(3) 純命令列參數錯誤早於信任判定，維持 rc=2。其餘未寫明處交 PM：/home/ubuntu/Workspace/oh-my-moda/handoff/D-114-D-117-clarify-pm.md 。腳本改寫隨 D-114 一起做，qa 目前沒有後續工作。

**與步驟的差異：** SA-267 用 Python 腳本做精確字串替換（每處先確認只出現一次），不是用 Edit 工具；命中的腳本以 rg／sed 讀相關段落，未逐支讀全文。
