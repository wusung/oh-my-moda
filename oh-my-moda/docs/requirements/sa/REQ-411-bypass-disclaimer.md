# REQ-411：略過權限模式的首次責任確認與 `--bg` 限制（SA-438）

## 功能描述

首次在互動模式啟用 `bypassPermissions` 時顯示責任確認，接受後記在使用者設定；未接受時背景工作階段拒絕啟動。相依：REQ-019（旗標、root／停用限制，SA-019 PR B 先做、同版出）、REQ-036（`--bg`、`respawn`）。

## 現況（ommd）

沒有同意紀錄與對話框（`crates/` 無 `skipDangerousModePermissionPrompt`）；旗標或使用者層 `defaultMode` 直接生效（讀碼；triage 交接單 `SPEC-next6-20270101-triage.md` SA-438 節）。

## Claude Code 行為（2.1.358 實測）

證據：`docs/architecture/SA-438/`（全新 HOME、不預置同意鍵、PTY、bwrap 斷網）。官方文件 permission-modes「Bypass permissions acceptance」。

| 項目 | 實測 |
|---|---|
| 全文 | `WARNING: Claude Code running in Bypass Permissions mode`／`In Bypass Permissions mode, Claude Code will not ask for your approval before running potentially dangerous commands.`／`This mode should only be used in a sandboxed container/VM that has restricted internet access and can easily be restored if damaged.`／`By proceeding, you accept all responsibility for actions taken while running in Bypass Permissions mode.`／`https://code.claude.com/docs/en/security` |
| 選項 | `❯ No, exit`（預設）、`Yes, I accept`；`enter to confirm · esc to cancel` |
| 結束 | Enter（No）→ 1；Esc → 0；Ctrl+C（一次、兩次）與數字鍵無作用，框仍在 |
| 接受 | 寫 `~/.claude/settings.json` 的 `skipDangerousModePermissionPrompt: true`（保留他鍵），下次不問 |
| 觸發 | `--dangerously-skip-permissions`、`--permission-mode bypassPermissions`、`--allow-dangerously-skip-permissions`、使用者層 `defaultMode` |
| 不顯示 | 專案／local 的 `defaultMode`（本就不生效）；已停用 bypass；`--permission-mode auto`。`IS_SANDBOX=1` 仍顯示 |
| 各層同意鍵 | 算：使用者、local、`--settings`、managed（`true` 與字串 `"true"` 都算）。不算：專案 `settings.json`、值為 `false`、`--setting-sources` 不含 `user` 時的使用者鍵。`~/.claude.json` 舊鍵 `bypassPermissionsModeAccepted: true`：不問，並寫入新鍵 |
| 專案 `env` 改 `HOME`／`CLAUDE_CONFIG_DIR` | 仍顯示 |
| 順序 | 信任框在前，接著本框；停在框上時 SessionStart hook、專案 MCP、模型請求皆未發生，Yes 後才跑 |
| 非 TTY | `-p`、stdin／stdout 皆管線：不顯示、不寫設定 |
| `--bg` 無同意 | 三個旗標皆 exit 1：`--bg with bypassPermissions requires accepting the disclaimer first. Run `claude --dangerously-skip-permissions` once interactively.`；不建 job、不建 worktree。鍵只在專案層或 `--settings`：同樣拒絕 |
| `--bg` 鍵只在 local | 啟動成功、請求被忽略（`Bypass permissions was requested at launch and ignored · if that was you, ~/.claude/settings.json needs "skipDangerousModePermissionPrompt": true`） |
| `--bg` 僅使用者層 `defaultMode`、無同意 | **不拒絕**：啟動、忽略、同上提示 |
| `--bg` 同意在使用者或 managed | 正常啟動（使用者層一例確認以 bypass 執行） |
| 撤回同意後 `respawn` | exit 1、同拒絕訊息；**執行中的舊行程已被停掉**（`state: stopped`）。`attach` 喚醒同樣拒絕（`Couldn't wake <id> — …`） |

## 使用者故事

身為使用者，第一次啟用略過權限時我要明確確認風險，且 repo 內的檔案不能替我同意。

## 功能需求（FR）

- FR-411-01：互動 TTY 下，因上表「觸發」任一途徑進入 bypass 且無有效同意時顯示確認框（全文照上，產品名改 ommd、網址改本專案文件）；預設 No；Enter（No）→ 1，Esc → 0。
- FR-411-02：位置：資料夾信任判定之後；worktree 建立、hooks、MCP 啟動、模型請求之前。
- FR-411-03：Yes → 寫使用者層 `~/.ommd/settings.json` 的 `skipDangerousModePermissionPrompt: true`（lead 裁決），保留其他鍵；寫入失敗時只本次有效、不覆蓋壞檔。
- FR-411-04（有效來源）：使用者層（`~/.ommd`、`~/.claude` settings）與 managed。**不算：**專案、local、`--settings`／`OMMD_SETTINGS_FILE`、設定檔 `env`、舊鍵。local 與 `--settings` 不算是 **ommd 自訂（PM 裁決：local 可被 repo 提交、`--settings` 可指向 repo 檔）**。`--setting-sources` 不含 `user` 時使用者鍵不算。
- FR-411-05：`-p`、stream-json、非 TTY、子代理、一般子命令不要求也不寫入（PM：非 TTY 視同 `-p`）。
- FR-411-06：`--bg` 帶三個旗標任一且無有效同意 → exit 1、訊息照上（指令名改 ommd），不建紀錄與 worktree。
- FR-411-07：`--bg` 僅由使用者層 `defaultMode` 要求 bypass 且無同意 → 啟動，忽略 bypass（落到未指定時的模式），在工作階段顯示上表提示。
- FR-411-08：`respawn`／喚醒時重查；不通過 → exit 1、同訊息，工作階段不以 bypass 執行。**lead 裁決（2027-01-01，OQ-2）：`respawn` 在停止舊行程之前檢查，不通過時保留舊行程（ommd 自訂，CC 是停掉舊行程；理由：避免工作中斷）。**
- FR-411-09：bypass 停用、受限模式、root 拒絕時不顯示，走 REQ-019 既有拒絕。
- FR-411-10：日後新增「會話中切到 bypass」的途徑時，切換點須查同意。

## 非功能需求

- NFR-411-01：同意狀態直接讀上列檔案，不得經會混入專案層的合併結果。

## 驗收條件（AC；隔離 HOME，對照只改一項）

- AC-411-01：全新 HOME、PTY、`--dangerously-skip-permissions` → 框出現、直接 Enter → exit 1、0 請求、使用者設定未建立。對照：使用者層預置 `true` → 無框。
- AC-411-02：Esc → exit 0。
- AC-411-03：Down＋Enter → 進 bypass、鍵寫入且既有鍵保留；再啟動不問。
- AC-411-04：專案 `settings.json`、`settings.local.json`、`--settings` 各放 `true` → 仍問。對照：同內容放使用者層 → 不問。
- AC-411-05：managed `true` → 不問。
- AC-411-06：專案 `env` 把 `HOME` 指到含 `true` 的目錄 → 仍問。
- AC-411-07：未信任資料夾 → 先信任框後本框；停在本框時 SessionStart hook 與專案 MCP 未啟動。對照：選 Yes 後兩者執行。
- AC-411-08：`-p --dangerously-skip-permissions` → 無框、照常執行、設定未寫。
- AC-411-09：`--bg` 三旗標各一例 → exit 1、無紀錄、`--worktree` 時無 worktree。對照：預置 `true` → 啟動。
- AC-411-10：`--bg` 僅使用者 `defaultMode`、無同意 → 啟動、非 bypass、有提示。
- AC-411-11：背景工作階段停止後移除鍵 → `respawn` exit 1。對照：不移除 → 成功。舊行程仍在執行時 `respawn` 被拒 → 舊行程仍在。

## 開放問題（預設即上文）

| # | 問題 | 預設 | 裁決者 |
|---|---|---|---|
| OQ-1 | triage 草案寫「`--bg` 僅 `defaultMode` 也拒絕」，實測 CC 是啟動並忽略 | 照 CC（FR-411-07） | PM |
| OQ-2 | 草案要求 `respawn` 在終止舊行程前檢查、舊行程保留；CC 實測舊行程被停掉 | 照 CC 結果可接受；保留舊行程亦可，由 lead 定 | lead |
| OQ-3 | managed 的字串 `"true"`：CC 接受，草案要求不接受 | 照 CC 接受 | PM |
| OQ-4 | `--setting-sources` 不含 `user`：CC 只顯示同一個框；草案另印第二則訊息 | 不加訊息 | PM |

## 未測

`sudo`、Windows、遠端控制、`claude agents` 的同一框、壞 JSON 的使用者設定。
