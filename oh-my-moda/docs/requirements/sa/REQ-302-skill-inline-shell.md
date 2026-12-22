# REQ-302：技能與自訂命令的內嵌 shell 與變數

**狀態：** 已採用（PM，2026-12-23），OQ 已裁決。**任務：** SA-331。
**相關：** REQ-304（唯讀 Bash，D-172）、REQ-293（資料夾信任，D-114）、REQ-291（Skill 工具與參數展開，D-103）、REQ-296（`-p` 斜線指令）、REQ-113（`PreSkillShellCommand` hook，依賴本 REQ）、REQ-153（權限）、REQ-165（`allowed-tools` 來源限制）、REQ-294（Bash 輸出上限）。

# 功能描述
技能本文可用 `` !`命令` `` 或 ` ```! ` 區塊，在送給模型前先執行命令並換成輸出；也可用變數取得技能目錄、會話 ID 等。管理者可用 `disableSkillShellExecution` 關閉執行。

# 現況（ommd）
讀碼（2026-12-23）：`crates/oh-my-moda-agent/src/skills.rs` 的 `execute_skill` 對沒有腳本的技能直接回傳本文，沒有任何替換；`crates/` 內沒有 `disableSkillShellExecution`。模型會收到字面的 `` !`git diff` ``。REQ-113 只規範把關 hook，假設內嵌 shell 已存在，但沒有任何 REQ 定義本體。

# Claude Code 行為
**文件：** https://code.claude.com/docs/en/skills 「Inject dynamic context」「Available string substitutions」；https://code.claude.com/docs/en/settings-reference 「disableSkillShellExecution」。

**實測：** CC 2.1.356，2026-12-23，隔離 HOME、假金鑰、斷網、本機 stub，專案技能 `sk`。除 S13 外都以 `-p "/sk …"` 觸發。

| # | 本文／條件 | 結果 |
|---|---|---|
| S1 | `` X !`echo hi` Y `` | `X hi Y` |
| S2 | `` K=!`echo no` `` | 保留原文，不執行（`!` 前面必須是行首或空白） |
| S3 | ` ```! ` 區塊兩行 echo | 整塊換成 `one`、`two` 兩行，圍欄移除 |
| S4 | 命令只寫 stderr | 輸出併入 |
| S5 | 沒有輸出的命令 | `(Bash completed with no output)` |
| S6 | `echo hi`，沒有 `allowed-tools`，預設模式 | 執行（唯讀命令本來就放行） |
| S7 | `touch zz`，預設模式 | 整個技能中止，不送請求，結束碼 1：`Shell command permission check failed for pattern "…": <原因>` |
| S8 | deny `Bash(echo *)`，`allowed-tools` 允許 echo | 中止，訊息同上；deny 優先 |
| S9 | `echo bad; exit 3`，bypassPermissions | 中止，不送請求，結束碼 1：`Shell command failed for pattern "…": [stderr]` 加輸出 |
| S10 | `grep` 沒有符合（結束碼 1） | 不算失敗，得到 S5 的文字 |
| S11 | `disableSkillShellExecution: true`（專案層） | 換成 `[shell command execution disabled by policy]`，技能照常送出 |
| S12 | managed 為 `true`、local 為 `false` | 仍停用 |
| S19 | 使用者層 `true`、專案層 `false` | 停用：專案不能取消使用者的設定 |
| S20 | 使用者層 `false`、專案層 `true` | 停用 |
| S21 | 使用者層或專案層 `true`、local 層 `false` | 執行：local 可取消 |
| S22 | 專案層 `false`、local 層 `true` | 停用 |
| S13 | 模型以 `Skill` 工具呼叫，命令未獲准 | 工具結果 `is_error: true`，文字同 S7；會話繼續 |
| S14 | `` !`echo $ARGUMENTS` ``，參數 `a;id` | 先代入參數再執行：`id` 也被執行（唯讀命令） |
| S15 | `${CLAUDE_SKILL_DIR}`、`${CLAUDE_SESSION_ID}`、`${CLAUDE_PROJECT_DIR}`、`${CLAUDE_EFFORT}` | 換成技能目錄、會話 ID、專案目錄、effort 值；`$HOME` 保留原文 |
| S16 | frontmatter `arguments: [issue, branch]`，本文 `$issue`、`$branch`，參數 `12 dev` | `12`、`dev` |
| S17 | 參數 `"hello world" second`；本文 `$0`、`$1`、`$2`、`$ARGUMENTS` | `hello world`、`second`、`$2`（原文）、`"hello world" second` |
| S18 | 沒有參數；本文 `$ARGUMENTS`、`$0` | 空字串、`$0`（原文） |

**只有文件依據：**
- 命令在會話目前目錄執行，逾時與輸出上限同 Bash 工具（預設 2 分鐘）。
- 輸出不再掃描 `` !`…` ``，命令不能藉輸出產生下一個命令。
- 載入時不會詢問權限；PreToolUse hook 不觸發，改用 `PreSkillShellCommand`。
- auto 模式中，需要核准的命令不中止，改由模型自行執行。
- 內建技能與 managed 技能不受 `disableSkillShellExecution` 影響。

# 功能需求（FR）
- **FR-302-01 語法**：行內 `` !`命令` ``，`!` 必須在行首或空白之後；多行用 ` ```! ` 開頭的區塊，整塊視為一個命令。不符合者保留原文。
- **FR-302-02 展開順序**：
  1. 代入參數與變數；參數值中的 `$1`、`$ARGUMENTS` 等文字不再展開。
  2. 執行內嵌命令並代入輸出；輸出不再掃描。

  只有技能檔原文中的 `` !`…` `` 可以執行。參數值若含 `` !`…` ``，一律視為文字（ommd 自訂的安全要求；CC 未證實）。
- **FR-302-03 執行**：與 Bash 工具共用執行、逾時、輸出上限、環境變數清理與沙箱設定，不另寫一套。stderr 併入輸出。沒有輸出時代入 `(Bash completed with no output)`。
- **FR-302-04 權限**：每個命令代入參數後，執行前依 REQ-153 判定，並計入該技能 `allowed-tools` 的規則（受 REQ-165 限制）。只有「允許」才執行，其他結果一律中止，不詢問。deny 與 ask 規則優先於 `allowed-tools`。所有命令先判定完才開始執行，避免做到一半才中止（ommd 自訂）。
- **FR-302-05 失敗**：結束碼非 0、逾時或無法啟動時，中止整個技能。`grep`、`rg`、`find`、`diff`、`test` 等搜尋與比較命令的結束碼 1 不算失敗，清單與 Bash 工具相同。
- **FR-302-06 中止的呈現**：
  - 使用者以 `/<名稱>` 觸發：不送請求，顯示 `Shell command permission check failed for pattern "…": <原因>` 或 `Shell command failed for pattern "…": <輸出>`；`-p` 結束碼 1，互動模式回到輸入。
  - 模型以 `Skill` 觸發：相同文字作為 `is_error` 的工具結果，會話繼續。
- **FR-302-07 `disableSkillShellExecution`**：任何一層設定檔可設，依序判定（S12、S19～S22）：managed 為 `true` → 停用；否則 local 有設 → 以 local 為準；否則使用者層或專案層任一為 `true` → 停用；其餘 → 執行。`--settings` 的優先序 CC 未測，ommd 視同 local 之上的一層。啟用時每個命令換成 `[shell command execution disabled by policy]`，技能照常送出。適用使用者、專案、外掛與 `--add-dir` 來源的技能與自訂命令；內建與 managed 技能不受影響。非布林值在 managed 層視為 `true` 並警告，其他層忽略並警告（ommd 自訂）。
- **FR-302-08 變數**：支援 S15 的四個變數，名稱沿用 `CLAUDE_`，讓既有技能不必修改；外掛技能另支援 `${CLAUDE_PLUGIN_ROOT}`、`${CLAUDE_PLUGIN_DATA}`。`allowed-tools` 的 Bash 規則也代入同一組變數。其他 `$名稱` 保留原文。
- **FR-302-09 具名參數**：支援 frontmatter `arguments`，依序對應。依 S17，參數以 shell 引號規則切分，沒有對應參數的索引保留原文。`$ARGUMENTS`、`$N` 與附加規則仍以 REQ-291 FR-291-11 為準。
- **FR-302-10 信任**（ommd 自訂的呈現方式）：
  - 互動模式在資料夾未受信任時（REQ-293），不執行專案技能與專案自訂命令的內嵌命令。每個命令換成 `[shell command not run: this folder is not trusted]`，技能照常送出，並在畫面顯示一行說明。使用者層、內建與 managed 技能不受影響。
  - `-p` 沒有信任詢問，依 FR-302-04 的權限判定執行。
  - D-114 合入前沒有信任狀態可查，互動模式也只依 FR-302-04 判定；`allowed-tools` 仍可讓專案技能自行放行命令，這是 D-114 合入前的已知風險。D-114 合入時必須接上本條。
- **FR-302-11 hook 接點**：REQ-113 的 hook 位於權限判定之後、執行之前。REQ-113 尚未實作時不影響本 REQ。
- **FR-302-12 auto 模式**：需要核准的命令也依 FR-302-04 中止。CC 改由模型自行執行；這是**暫時差距**，D-133 完成後補上。

# 非功能需求（NFR）
- NFR-302-01：互動模式執行期間可用 Esc 中止，並清除子程序。
- NFR-302-02：debug log 記錄技能名稱、命令、判定結果與耗時，不記錄輸出內容。

# 驗收條件（AC）
以隔離 HOME 與本機 stub，檢查送出的請求。D-172 完成前，`echo`、`grep` 等唯讀命令在預設模式會被拒，所以除非條目另有說明，測試技能一律加上 `allowed-tools: Bash(echo *), Bash(grep *)`；S6（沒有 `allowed-tools` 也執行）等 D-172 合入後才驗。
- AC-302-01：S1～S5 各一次 → 請求中的本文與表中結果相同。
- AC-302-02：`touch zz`，預設模式 → 沒有請求，`zz` 不存在，結束碼 1，訊息含命令原文；加上 `allowed-tools: Bash(touch *)` → 執行並送出。
- AC-302-03：deny `Bash(echo *)` 且 `allowed-tools` 允許 → 中止。
- AC-302-04：第一個命令允許、第二個不允許 → 兩個都沒有執行。
- AC-302-05：`exit 3` → 中止且顯示輸出；`grep` 無符合 → 照常送出。
- AC-302-06：`disableSkillShellExecution: true` → 本文為停用文字，命令沒有執行（以寫檔命令加 bypassPermissions 確認）。S12、S19～S22 的組合各執行一次 → 與表中結果相同。
- AC-302-07：stub 回傳 `Skill` 呼叫，技能含未獲准命令 → 工具結果 `is_error: true`，會話繼續到下一次請求。
- AC-302-08：命令輸出含 `` !`touch p1` ``、參數值為 `` !`touch p2` ``，bypassPermissions → `p1`、`p2` 都不存在，兩段文字原樣出現在本文。
- AC-302-09：`` !`echo $ARGUMENTS` ``、`allowed-tools: Bash(echo *)`、參數 `a;touch p3` → 判定對象是代入後的完整命令，中止，`p3` 不存在。
- AC-302-10：S15～S18 各一次 → 與表中結果相同。
- AC-302-11：命令 `sleep 300`（bypassPermissions），逾時設 2 秒 → 中止，沒有殘留程序。
- AC-302-12：外掛技能與自訂命令（`.claude/commands/`）各執行一次 AC-302-01、AC-302-06。
- AC-302-13（pty，D-114 合入後）：未受信任的資料夾，專案技能含 `` !`touch p4` `` 且 `allowed-tools` 允許 → `p4` 不存在，請求中的本文為 FR-302-10 的替代文字；使用者層的相同技能 → 執行。

# 不做
- frontmatter `shell: powershell`；`-p` 或互動模式一次疊加多個技能。

# 已裁決（PM，2026-12-23）
- **OQ-1**：先做本 REQ；SA-122（REQ-113）依賴 SA-331。
- **OQ-2**：auto 模式先中止，列為暫時差距，D-133 完成後補（FR-302-12）。

# 建議里程碑
開放線，P2，M。前置 D-103（Skill 工具與參數展開）。

# 變更紀錄
- 2026-12-23：初版。來源：官方文件巡檢（README「待下輪查證」的 `disableSkillShellExecution`）與 CC 2.1.356 實測。
- 2026-12-23：PM 採用並裁決 OQ-1、OQ-2。補測設定層衝突（S19～S22），修訂 FR-302-07、FR-302-10、FR-302-12 與 AC 前提，新增 AC-302-13。
