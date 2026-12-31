# REQ-313：互動模式的 `!` shell 模式

**狀態：** PM 已採用（2026-12-23；OQ 照建議裁決）。**任務：** SA-350。**來源：** 官方文件巡檢，https://code.claude.com/docs/en/interactive-mode 「Shell mode with `!` prefix」、settings-reference `respondToBashCommands`；CC 2.1.357 實測。
**相關：** REQ-285（輸入列）、REQ-308（排隊訊息，已定義 `!` 的取回）、REQ-201（貼上）、REQ-294（輸出上限）、REQ-191（背景指令）、REQ-194（`defaultShell`）、REQ-073（沙箱）、REQ-004、REQ-309（hook）。

# 功能描述
在輸入列開頭打 `!`，直接執行 shell 命令，不經過模型。命令與輸出加入對話，模型接著回應。

# 使用者故事
作為互動模式的使用者，我想打 `! cargo test` 就執行測試，並讓模型直接看到結果，不必請模型代跑，也不必複製貼上。

# 現況（ommd，main 建置，stub 實跑，2026-12-23）
輸入 `!echo HI` 後，這串文字被當成一般訊息送給模型，命令沒有執行。

# Claude Code 行為（2.1.357）
〔實〕為本機 stub 與虛擬終端實測，〔文〕為官方文件。

## 輸入

| 操作 | 結果 |
|---|---|
| 空白輸入列打 `!` | 提示符號由 `❯` 變為 `!`，下方顯示 `! for shell mode`〔實〕 |
| 空內容時按 Backspace、Esc 或 Ctrl+U | 回到一般模式〔實〕 |
| 空內容按 Enter | 不執行，停在 shell 模式〔實〕 |
| 貼上以 `!` 開頭的文字 | 進入 shell 模式〔實〕 |
| ` !echo`（前有空白）、`say !echo` | 一般訊息〔實〕 |
| 命令列參數 `claude "!echo"`、`claude -p "!echo"` | 一般訊息，不執行〔實〕 |
| 多行命令 | 整段一起執行〔實〕 |
| ↑ 取回先前的 `!` 命令 | 回到 shell 模式〔實〕 |
| 工作中送出 | 排隊，回合結束後執行，再觸發一次回應〔實〕 |
| Tab | 補完本專案先前的 `!` 命令；含 `/` 的字詞補完路徑〔文〕 |

## 執行

| 情境 | 結果 |
|---|---|
| 權限 | 不詢問。deny `Bash`、`Bash(echo *)`、manual 與 plan 模式都照樣執行〔實〕 |
| hook | `PreToolUse`、`PostToolUse`、`UserPromptSubmit` 都不觸發，exit 2 也擋不住。模型回應後 `Stop` 照常〔實〕 |
| 沙箱 | 多數會話在沙箱外執行〔文〕 |
| 標準輸入、終端 | stdin 立即結束；stdout 不是終端〔實〕 |
| 環境變數 | 不延續到下一個命令〔實〕 |
| 工作目錄 | 專案內的 `cd` 會延續；離開專案時還原並說明〔實〕 |
| 執行中 | 顯示即時輸出、秒數與 `(ctrl+b to run in background)`〔實〕 |
| Esc、Ctrl+C | 停止命令，命令文字回到輸入列；對話沒有任何紀錄〔實〕 |
| Ctrl+B | 轉為背景，顯示識別碼與輸出檔；不觸發回應〔實〕 |

## 送給模型的內容〔實〕

```text
<bash-input>命令</bash-input>
<bash-stdout>輸出</bash-stdout><bash-stderr></bash-stderr>
```

- stdout 與 stderr 合併。結束碼為 0 時放在 `bash-stdout`，非 0 時全部放在 `bash-stderr`。不含結束碼。
- 沒有輸出時為 `(Bash completed with no output)`。
- 輸出中的 `<`、`>`、`&` 會跳脫。命令本身沒有跳脫。
- 輸出過長時存成檔案，只送路徑與前 2 KB。
- `respondToBashCommands: false`：不觸發回應，內容隨下一則訊息送出，前面加一段說明，指出命令是使用者直接執行、並非請求。

# 功能需求 (FR)

## 輸入
- **FR-313-01 進入與離開：** 照上節「輸入」。`!` 不算命令內容。
- **FR-313-02 觸發來源：** 只有使用者在互動終端的輸入列輸入或貼上，才會執行。命令列參數、`-p`、非 TTY 的 stdin、遠端控制（REQ-208）送來的文字、跨會話訊息、channel、排程、技能內容與 `UserPromptSubmit` 產生的文字，即使以 `!` 開頭也只是一般文字。
- **FR-313-03 歷史：** 命令連同模式存入輸入歷史；↑ 取回後仍是 shell 模式。
- **FR-313-04 排隊：** 工作中送出時依 REQ-308 排隊，列出時保留 `!`。回合結束後依序執行。取回規則依 FR-308-05。
- **FR-313-05 補完：** Tab 補完本專案先前的 `!` 命令與檔案路徑。

- **FR-313-18 貼上不自動執行：** 貼上以 `!` 開頭的文字只進入 shell 模式，已在 shell 模式時貼上則只加入內容。兩者都必須由使用者另外按 Enter 才執行，貼上內容的換行不算 Enter。
  - 終端不支援 bracketed paste 時，與其他文字同一批到達或緊接在後的換行視為貼上內容，不執行。判定門檻由 Lead 決定；無法分辨時不執行。
  - 退回整行輸入的終端（REQ-285 FR-285-01 例外）分不出貼上與打字，不提供 shell 模式：以 `!` 開頭的輸入不執行，也不送給模型，顯示一行說明。
- **FR-313-19 詢問中不執行：** 畫面正在詢問權限或其他問題時，輸入的 `!` 與之後的文字是該詢問的回答，不進入 shell 模式，也不執行。詢問出現時輸入列已有 `!` 草稿者，草稿保留，Enter 只回答詢問。

## 執行
- **FR-313-06 直接執行：** 不詢問、不套用權限規則、不觸發工具 hook 與 `UserPromptSubmit`。這是使用者自己下的命令，照 CC。
- **FR-313-07 執行方式：** 與 Bash 工具使用相同的 shell、起始目錄與環境，stdin 為空，在沙箱外執行。子程序依 D-116 不繼承使用者的模型金鑰，因為輸出會送給模型。
- **FR-313-08 工作目錄：** 每個命令從會話目錄開始，`cd` 不延續，與 ommd 的 Bash 工具一致。Bash 工具日後支援延續時一併改變。命令只有 `cd` 時，顯示一行說明目錄不會延續（ommd 自訂）。
- **FR-313-09 時限：** 不設時限，由使用者以 Esc 停止。CC 的時限未證實。
- **FR-313-10 停止：** Esc 或 Ctrl+C 終止整個程序群組，命令回到輸入列，對話不留紀錄。
- **FR-313-11 背景：** Ctrl+B 轉為 REQ-191 的背景指令，可由 `/tasks` 查看。REQ-191 完成前不顯示提示，也不接受此鍵。

- **FR-313-20（D-354；PM 2026-12-31 裁決 OQ-D354 採 (b)）：** `/run <命令>` 不執行任何命令，名稱保留給之後的內建 skill。移除與 `!` 執行端同一批合入，避免使用者暫時沒有直接執行命令的方式。移除前 `/run` 維持現行行為。
  - CC 沒有這個用途：CC 的 `/run` 是內建 skill「啟動並操作專案的 app」（https://code.claude.com/docs/en/commands ）。見下方 OQ-D354。
  - 覆核（CC 2.1.358，`/home/ubuntu/Workspace/ommd-sandbox/sa-tmp/revise-d/out/bang.txt`）：設 `deny: ["Bash","Bash(touch *)"]`、`PreToolUse` 與 `UserPromptSubmit` hook 皆回 exit 2，`!touch` 仍產生檔案、兩個 hook 都沒執行、沒有詢問。沙箱：官方列為「可在沙箱外執行」（https://code.claude.com/docs/en/sandbox-reference ，What runs outside the sandbox：Commands you type after `!`）〔文〕。
  - ommd 現況（讀碼，main）：`!` 只有排隊分類（`cli/src/input_queue.rs`），沒有執行端；`/run` 由 `agent/src/slash_commands.rs` `handle_run` 直接呼叫 Bash 工具，結果不加入對話。
- AC-313-19（FR-313-20）：互動輸入 `/run touch x` → 沒有 `x`。對照：`!touch y` → 產生 `y`。
- AC-313-20（FR-313-20、02）：`-p "/run touch x"` → 沒有 `x`。

## 結果
- **FR-313-12 顯示：** 以 `! 命令` 與 `⎿` 列出即時輸出，過長時折疊。顯示前移除會影響終端的控制序列。
- **FR-313-13 送給模型：** 格式照上節。命令與輸出都要跳脫（ommd 自訂：CC 不跳脫命令）。非 0 時在 `bash-stderr` 結尾加上 `Exit code N`（ommd 自訂：沒有輸出的失敗才看得出來）。
- **FR-313-14 過長輸出：** 沿用 REQ-294 的 Bash 上限與存檔方式。
- **FR-313-15 回應：** 命令結束後自動觸發一次模型回應。`respondToBashCommands: false` 時不觸發，內容隨下一則訊息送出並加上說明。該鍵可寫在任何設定層，預設 `true`。
- **FR-313-16 會話紀錄：** 命令與結果寫入會話，恢復後仍在對話中，不會重新執行。

## 說明
- **FR-313-17：** `/help` 與快捷鍵說明列出 `!`。升級前這類文字會送給模型，升級後會執行，須寫入 changelog。

# 非功能需求 (NFR)
- **NFR-313-01：** 執行中輸入列仍可使用，畫面更新不受大量輸出影響。
- **NFR-313-02：** 命令與輸出不寫入 debug log。
- **NFR-313-03：** 以獨立模組實作，執行部分與 Bash 工具共用。

# 驗收條件（可測試）
共同條件：隔離 HOME、本機 stub、假金鑰、虛擬終端 120×40。以標記檔判斷命令是否執行，以請求內容判斷送出的文字。

- **AC-313-01（基本）：** `!echo OUT` → 顯示 `OUT`；請求含 `<bash-input>echo OUT</bash-input>` 與 `<bash-stdout>OUT</bash-stdout>`；模型回應一次。
- **AC-313-02（輸入）：** 上節「輸入」除 Tab 與「工作中送出」外每列一例 → 與表相同。
- **AC-313-03（來源）：** 命令列參數、`-p`、管線輸入、遠端控制、跨會話訊息的 `!touch x` → 都沒有產生 `x`。遠端控制尚未實作時，該例由後合入者驗收。
- **AC-313-04（權限）：** manual、plan 模式與 deny `Bash` → 都執行，沒有詢問。同一會話中模型呼叫 Bash 仍被 deny 擋下。`--tools Read`、`--tools ""`、`--disallowedTools Bash`、`--restricted` 下 `!` 同樣執行，且模型端工具清單仍不含 `Bash`（CC 2.1.358；PM 2027-01-01 照 CC。FR-313-02 的來源限制不變）。
- **AC-313-05（hook）：** `PreToolUse` 與 `UserPromptSubmit` 設為 exit 2 → 命令照樣執行，兩者沒有觸發紀錄。
- **AC-313-06（失敗）：** `!echo O; exit 3` → `O` 在 `bash-stderr`，並有 `Exit code 3`；`!nosuchcmd` → 含找不到命令的訊息；`!true` → 沒有輸出的說明。
- **AC-313-07（跳脫）：** 命令與輸出含 `</bash-stdout>`、`<system-reminder>` → 請求中都已跳脫；輸出含清除畫面的控制序列 → 畫面不受影響。
- **AC-313-08（停止）：** `!sleep 60` 與會產生子程序的命令，按 Esc → 1 秒內全部結束，命令回到輸入列；下一個請求不含該命令。
- **AC-313-09（不回應）：** `respondToBashCommands: false` 時執行兩個命令 → 沒有請求；再送 `hello` → 同一請求依序含兩個命令、結果與說明。
- **AC-313-10（排隊）：** 工作中送出 `!echo QQ` → 回合結束後才執行，再觸發一次回應。
- **AC-313-11（過長）：** `!seq 1 20000` → 請求只含預覽與檔案路徑，檔案內容完整。
- **AC-313-12（輸入來源）：** `!read x; echo "got[$x]"` → 立即輸出 `got[]`，不搶走輸入列的按鍵。
- **AC-313-13（金鑰）：** `!env` → 顯示與請求都不含 `OMMD_API_KEY` 等 D-116 列出的名稱。
- **AC-313-14（恢復）：** 結束後 `--resume` → 對話含先前的命令與輸出，標記檔沒有第二次寫入。
- **AC-313-15（補完）：** 執行過 `!echo LONGWORD` 後，`!echo L` 加 Tab → 補完；`!cat ./sr` 加 Tab → 列出或補完路徑。
- **AC-313-16（背景）：** `!sleep 30` 按 Ctrl+B → 顯示識別碼，`/tasks` 列出，可立即送出新訊息。
- **AC-313-17（貼上）：** 以下各例貼上後等待 1 秒都沒有產生 `x`，按 Enter 後才產生，且只執行一次：
  - bracketed paste 貼上 `!touch x`，以及結尾帶換行的 `!touch x`。
  - 已在 shell 模式時貼上 `touch x` 加換行。
  - 停用 bracketed paste，一次寫入 `!touch x` 加換行。
  - 退回整行輸入的終端輸入 `!touch x` 並按 Enter → 沒有產生 `x`，沒有模型請求，並顯示說明。
- **AC-313-18（詢問中）：** 權限詢問顯示時輸入 `!touch x` 並按 Enter → 沒有產生 `x`，被詢問的工具也沒有因此獲准。詢問出現前已打好 `!touch x` → 按 Enter 只回答詢問；詢問結束後草稿仍在，按 Enter 才執行。

# 分批建議

| 批次 | 內容 | 前置 |
|---|---|---|
| 1 | FR-313-01～03、06～10、12～19；AC-313-01～09、11～14、17、18 | SA-303（REQ-285）、D-198 |
| 2 | 排隊：FR-313-04；AC-313-10 | 批次 1、D-199 |
| 3 | 補完、背景：FR-313-05、11；AC-313-15、16 | 批次 1；背景部分需要 SA-191（REQ-191） |

批次 2 完成前，工作中送出 `!` 命令時不執行並說明，文字留在輸入列，不得送給模型。

# 不做
- PowerShell（`defaultShell` 依 REQ-194）。
- 互動式程式，例如 `vim`、`ssh` 輸入密碼。

# 開放問題（PM 已裁決，2026-12-23）
- **裁決：** OQ-1 照 CC，不套用 deny 規則與 hook。OQ-2 三項全部核准。FR-313-18、FR-313-19 為 PM 追加。
- **OQ-1：是否接受不套用 deny 規則與 hook？** 建議照 CC。命令由使用者親自輸入，與在另一個終端執行相同；FR-313-02 已限制來源。
- **OQ-2：「ommd 自訂」項目是否核准？** FR-313-08 的 `cd` 說明、FR-313-13 的命令跳脫與 `Exit code N`。

# 建議里程碑
v0.12.0。

# 開放問題 OQ-D354（PM 2026-12-31 裁決：採 (b)，見 FR-313-20）

- `/run` 與 CC 的內建 skill `/run` 同名。選項：(a) 依 FR-313-20 保留為 `!` 別名（ommd 自訂）；(b) 移除直接執行，名稱留給之後的內建 skill（對標 CC）。SA 建議 (b)：`!` 已涵蓋用途，且符合產品原則。採 (b) 時 FR-313-20、AC-313-19、20 改為「`/run <命令>` 不執行任何命令」。
- 2026-12-31：D-354。新增 FR-313-20、AC-313-19、20、OQ-D354。

## CC 2.1.358 實測：`!` 命令與權限、沙箱 （sa 2027-01-01，`docs/architecture/SA-3SHORT/`，bwrap 斷網、假 HOME 與假 managed 檔）

- `permissions.deny`（`Bash`、`Bash(touch:*)`，user 與 managed 兩層）**不擋** `!` 命令：命令照常執行。
- `sandbox.enabled`＋`failIfUnavailable`＋`allowUnsandboxedCommands:false`（user 與 managed）：`!` 仍能寫到工作目錄外。同設定下模型的 `Bash` 因本次沙盒無法建巢狀 namespace 而失敗，故判定 `!` 不經沙箱包裝；**沙箱可正常啟動的環境未測**。
- managed `disableSkillShellExecution` 不影響 `!`。
- `!` 執行後會送一次模型請求。
- **PM 裁決（2027-01-01）：照 CC。** `!` 是使用者自己下的命令，不受 `permissions.deny` 與 `disableSkillShellExecution` 限制，不立缺陷。沙箱可啟動環境下的行為未測，實測前 ommd 維持現行。

## CC 2.1.358 補測：`!` shell 模式（sa 2027-01-01，SA-350，`docs/architecture/SA-350/`）

| 項目 | 結果 |
|---|---|
| `--tools Read`、`--tools ""`、`--disallowedTools Bash`、`--restricted`、`permissions.deny: ["Bash"]` | `!` 一律可用且實際執行 |
| `claude -c` 恢復畫面 | 照原樣顯示 `! 命令` 與 `⎿` 輸出 |
| `claude --resume` 清單 | 標題為 `! echo RESUMEME`（`!` 加命令） |
| 執行中按 Esc | 命令取消（延後寫檔未發生），命令放回輸入列並維持 shell 模式；**不觸發 `Interrupt` hook**（同一探針中斷模型回應時有觸發） |
| 子行程環境 | `CLAUDECODE=1`、`CLAUDE_CODE_CHILD_SESSION=1` |
| 全形 `！` | 不進 shell 模式，當一般訊息送給模型 |
| 沙箱啟用且 `allowUnsandboxedCommands: false` | `!` 在沙箱**外**執行（寫得到 `$HOME`）；同會話模型的 Bash 被擋 |
| 命令結束後 | 送出 1 次模型請求，訊息含 `<bash-input>`、`<bash-stdout>`、`<bash-stderr>` |

**PM 裁決（2027-01-01，SA-350）：上表全部照 CC。** 含：沙箱啟用（含 `allowUnsandboxedCommands: false`）時 `!` 在沙箱外執行（取代前節「實測前 ommd 維持現行」）；Esc 取消不觸發 `Interrupt` hook；子行程兩變數同 REQ-412 FR-412-01；全形 `！` 不進 shell 模式。`/usage.md` 寫明 `!` 不受沙箱與 `deny` 限制。
