# REQ-410：技能 frontmatter 在回合內生效（SA-434）

SA 2027-01-01。`allowed-tools`、`disallowed-tools`、`model`、`effort`。技能清單與叫用權限見 REQ-291；疊加見 REQ-007（SA-424 段）；內嵌命令見 REQ-302。

依據：https://code.claude.com/docs/en/skills 的 `#frontmatter-reference`、`#pre-approve-tools-for-a-skill`。實測 CC 2.1.358（`-p`、stream-json 兩回合、`default` 模式、loopback stub）：`/home/ubuntu/Workspace/ommd-sandbox/sa-tmp/sa-434/out/cc-2.1.358.txt`（單回合）、`cc-2turn.txt`（回合到期與對照）、`cc-managed.txt`。互動模式未實測。

## 現況（ommd）
- `allowed-tools` 只作用於技能內嵌命令（`crates/oh-my-moda-agent/src/loop_/skill_shell.rs:81`）。
- `SkillEntry`（`crates/oh-my-moda-agent/src/skill_catalog/mod.rs:35`）沒有 `disallowed-tools`、`model`、`effort`。
- 內嵌命令：互動且資料夾未受信任時不執行專案技能的命令；`-p` 照權限判定執行（`skill_shell.rs` `shell_not_run`）。

## CC 實測

| 項目 | 使用者 `/skill` | 模型叫用 `Skill` | 回合結束後 |
|---|---|---|---|
| `allowed-tools: Bash(touch:*)` | `touch` 免詢問；`mkdir` 仍需核准 | 同左 | 下一回合 `touch` 需核准 |
| `disallowed-tools: Bash` | `Bash` 呼叫回 `Permission to use Bash has been denied.`；工具仍在清單 | 同左；叫用技能**之前**的呼叫照常 | 下一回合可用 |
| `model: haiku` | 本回合請求用 haiku | 不換模型 | 回到會話模型 |
| `effort: low` | 本回合 `low` | 叫用後的請求 `low` | 回到會話值 |

- 對照：沒有技能、或技能沒有該欄位 → `touch` 需核准，模型與 effort 不變。
- `deny`、`ask` 規則勝過 `allowed-tools`；同一技能 `disallowed-tools` 勝過 `allowed-tools`。
- `CLAUDE_CODE_EFFORT_LEVEL=medium` 蓋過技能 `effort: low`。
- `availableModels` 不含技能的 `model` → 用會話模型。
- managed `allowManagedPermissionRulesOnly: true` → 使用者與專案技能的 `allowed-tools` 無效。
- **未受信任資料夾：CC 的 `-p` 照樣套用專案技能的 `allowed-tools`**（兩條叫用路徑皆然，文件亦明寫）。

## 功能需求
- FR-410-01：技能經使用者 `/name` 或模型 `Skill` 叫用成功後，其 `allowed-tools` 在本回合剩餘時間內作為暫時 allow 規則（格式、變數代入、不合法規則丟棄照 REQ-302 `allow_rules`）。下一則使用者訊息起失效；不寫入任何設定檔。
- FR-410-02：優先序：`deny` 與 `ask` 勝過暫時授權；`dontAsk`、`plan`、`auto`、本機核准者（REQ-047）既有判定不被放寬；`allowManagedPermissionRulesOnly` 時忽略非 managed 技能的 `allowed-tools`。
- FR-410-03（**ommd 自訂，PM 解除條件要求**）：資料夾未受信任時（含 `-p`），專案來源（`from_project`）技能的 `allowed-tools` 不授權；使用者、managed、內建技能照常。CC 會授權，屬刻意的較嚴格差異。
- FR-410-04：`disallowed-tools` 在本回合剩餘時間內等同 deny 規則（工具名與帶指定詞的規則皆可）；不論信任狀態都套用。呼叫回拒絕訊息，工具清單不變。下一回合解除。
- FR-410-05：`model` 只在使用者 `/name` 叫用時生效，限本回合；`inherit`、不在允許清單、無法解析 → 用會話模型。模型叫用 `Skill` 不換模型。
- FR-410-06：`effort` 兩條路徑都生效，限本回合剩餘時間；`CLAUDE_CODE_EFFORT_LEVEL` 優先。
- FR-410-07：一回合內多個技能（含疊加）：`allowed-tools`、`disallowed-tools` 取聯集；疊加時 `model`／`effort` 取第一個（PM SA-424）。

## 驗收條件
- AC-410-01（FR-01）：兩條路徑各一：`touch` 免詢問、`mkdir` 需核准；第二回合 `touch` 需核准。對照：同技能拿掉 `allowed-tools`。
- AC-410-02（FR-02）：加 `deny` `Bash(touch:*)` → 拒絕；改 `ask` → 需核准。
- AC-410-03（FR-03）：未受信任資料夾的 `-p`：專案技能 → `touch` 需核准；同內容放使用者層 → 免詢問。對照：同一資料夾受信任後專案技能免詢問。
- AC-410-04（FR-04）：`disallowed-tools: Bash` 且 allow 有 `Bash`：叫用前的呼叫成功、叫用後被拒、下一回合成功。
- AC-410-05（FR-05）：`/name` 的請求用技能模型、下一回合復原；模型叫用不換；`availableModels` 擋下時用會話模型。
- AC-410-06（FR-06）：兩條路徑的請求 effort 為技能值、下一回合復原；設 `CLAUDE_CODE_EFFORT_LEVEL` 時用該值。

## 待決事項（預設做法）
- OQ-410-1：非使用者訊息開始的回合（背景通知、hook 續行）是否延續授權。CC 未實測；預設：hook 阻擋 `Stop` 的續行屬同一回合，背景通知開始新回合、授權失效。
- OQ-410-2：本回合啟動的子代理是否繼承暫時授權與 `disallowed-tools`。CC 未實測；預設：`disallowed-tools` 繼承，`allowed-tools` 不繼承。
- OQ-410-3（PM）：`model` 換模型跨供應商時的限制。預設：沿用 FR-323-09（專案來源不得換供應商）。
- **PM 裁決（2027-01-01）：** 採用。FR-410-03 核准為安全例外（比 CC 嚴格）：未受信任資料夾的專案技能不得授權。OQ-410-1～3 照預設。
- **PM 裁決（2027-01-01，SPEC-next5 R7-4）：** 專案與外掛技能只在信任層級 `Exact` 時授權；回合中插入使用者訊息時清除 allow、保留 deny。

## 範圍、相依、規模
- 範圍外：`context: fork`、`agent`、`hooks`、`paths`、plan／auto 模式下 `model` 的行為。
- 相依：REQ-291、REQ-302、REQ-293（信任）、REQ-175（允許清單）。
- 建議分批：(1) FR-01～04（權限）、(2) FR-05～07（model／effort）。Medium；M。
