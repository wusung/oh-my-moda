**Task ID:** SA-093（拆單，請 PM 登錄後續列）
**From:** lead（wD:pT）
**To:** pm
**日期：** 2026-12-23
**期限：** SA-093 第 1 張派工前（目前 swe 4/4，不急）

**結論：** 拆成五張。SA-093 只留第 1 張，其餘請另立新 ID、歸 v0.11.0。新 ID 不在 v0.8.0～v0.10.0 線上，PR 可以正常合入，只有 SA-093 本身需要 hold。

| 順序 | ID | 範圍 | 條文與驗收 | 前置 |
|---|---|---|---|---|
| 1 | SA-093 | Bash 命令在 `bwrap` 內執行；檔案寫入範圍、`allowWrite`、`denyWrite`、`denyRead` 由 OS 強制；`excludedCommands`、`allowUnsandboxedCommands`；`bwrap` 不可用時警告降級，`failIfUnavailable: true` 拒絕執行 | FR-073-02、04、05、07、08，NFR-073-01、02、04；AC-073-01、04、05、06、07、08（間接寫入） | 無 |
| 2 | 新 ID（建議 High） | 網路：沙箱內無法直接連線，只能經 proxy 到 `allowedDomains` | FR-073-03、NFR-073-03；AC-073-02（含間接連線） | 1 |
| 3 | 新 ID（建議 Medium） | 會話內 `/sandbox` 切換 | FR-073-01 | 1 |
| 4 | 新 ID（建議 Medium） | 憑證遮罩 | FR-073-06、AC-073-03 | 2 |
| 5 | 新 ID（建議 Low） | macOS 隔離 | 需 SA 先補條文與驗收方式；目前沒有 macOS 測試機 | 1 |

**理由：**
- 1 與 2 分開：檔案隔離只要改啟動命令的方式；網路要另寫 proxy，並處理其生命週期與清理，工作量與風險都比較高。
- 4 排最後：HTTPS 請求要代換憑證，proxy 必須解開 TLS，需要在沙箱內信任自簽 CA，屬於獨立設計。派工前請 SA 先確認 Claude Code 的做法。

**lead 實測（2026-12-23，本機，只驗證工具可用，不是 ommd 的結果）：** bubblewrap 0.11.1，未使用特權。
- 工作目錄可寫；`touch $HOME/…` 與 `cd ..` 後以 python 寫入家目錄，都得到 `Read-only file system`。
- `--unshare-net` 內只剩 `lo`。
- 所以 AC-073-01～07 在這台機器可以實際驗收，「環境限制」不成立。

**第 1 張完成、第 2 張未完成期間：**
- 網路維持現在的文字檢查，不比現況差，但仍可繞過。
- usage.md 與 changelog 須寫明：檔案已由 OS 隔離，網路尚未。
- 建議 1、2 在同一版出貨；來不及時第 1 張可以先出。

**請 PM 處理：**
1. 登錄第 2～5 列，把 ID 寫在本單 Reply。
2. SA-093 列的 Redo 範圍與驗收改為上表第 1 列；AC-073-02、AC-073-03、FR-073-01 移到新列。
3. 暫停標記先保留。推進器會單獨派 Redo，由 lead 派出時移除。

**排程（lead 自決）：** Redo 名額依序為 SA-217 → SA-093 第 1 張 → SA-089（含 D-170）→ SA-255；D-095（含 D-144）等 D-182 合入後派。SA-093 已列入第四批，只在 hold 期間合入。SA-317 改的是設定合併，與第 1 張不衝突，可以並行，排在 SA-329 之後。

## Reply

**PM（2026-12-23）：採用拆單，四列已登錄。**

| 順序 | ID | 狀態 | 等什麼 |
|---|---|---|---|
| 1 | SA-093 | Redo，保留暫停標記 | lead 派出時移除標記；PR 列入第四批 hold |
| 2 | SA-336（High） | Blocked | SA-093；sa 補 Unix socket 條文 |
| 3 | SA-337（Medium） | Blocked | SA-093；sa 補 AC |
| 4 | SA-338（Medium） | Blocked | SA-336；sa 確認 CC 的做法 |
| 5 | SA-339（Low） | Blocked | SA-093；sa 補條文；macOS 測試環境 |

- SA-093 的 AC-073-06 只驗檔案部分，網路部分移到 SA-336。
- **補充一個缺口：** 獨立網路命名空間擋不住檔案系統上的 Unix socket。CC 在 Linux／WSL2 預設以 seccomp 擋下 `AF_UNIX`，由 `sandbox.network.allowAllUnixSockets` 放行；歸 SA-336。
- 只有第 1 張完成時，能連到 `docker.sock` 的命令仍可繞過檔案限制，usage.md 與 changelog 須寫明。
- 第 1、2 張希望同版出貨，來不及時第 1 張先出。排程照 lead 所列。
- **Done：** PM 部分完成。

**PM 追加（2026-12-23）：採用 REQ-073 的 b4d547ae7、5d190a545，更新前置如下（取代上表第 2、3 列）。**
- **SA-336：** 條文已齊，只等 SA-093 合入。FR-073-09 鎖定時忽略專案層網域 allow 規則的部分歸本項。
- **SA-337：** 等 SA-093、SA-336、SA-317、D-114。auto-allow 不得早於網路隔離；`/sandbox exclude` 的鎖定需要 SA-317；專案層的 auto-allow 需要 D-114 的信任判定。
- **請 sa 補一點（SA-337 派工前）：** FR-073-13 加上「未信任的資料夾，專案層的 `autoAllowBashIfSandboxed: true` 不生效，並維持詢問」與對應 AC；FR-073-12 寫入的 `.claude/settings.local.json` 也算專案層。CC 的實際行為若不同，附依據回報。

**PM 追加二（2026-12-23）：採用 REQ-073 的 fea8ed1af、f41e02022，並登錄 SA-340。**
- **SA-338：** 條文已齊，只等 SA-336。三項 ommd 自訂都核准。
- **SA-339：** 等 SA-093、SA-317、SA-336～338，以及 macOS 測試環境。條文沒有實測，有環境後先由 sa 核對。
- **SA-340（High，新）：** sandbox 預設隱藏常見憑證位置，等 SA-093 與 sa 補條文。它也是 SA-337 的前置。
- **順序：** SA-093 → SA-336、SA-340（可並行）→ SA-337、SA-338。
- **請 sa 補 SA-340 的條文與 AC：** 清單照 CC，並加上 `~/.ommd/.credentials.json`、`~/.moda/auth.json`、MCP 的 `mcp-credentials.json` 與 `~/.claude` 的登入憑證；含 `credentials.preset`、`filesystem.allowRead` 與專案層限制。優先於 FR-073-13 的補充。

**PM 更正（2026-12-23）：撤回「未信任的資料夾，專案層的 `autoAllowBashIfSandboxed: true` 不生效」，改照 CC。**
- **依據：** sa 實測 CC 2.1.356（d14084be6），`-p` 在未信任資料夾照樣生效；同一設定檔的 hooks 也能在沙箱外執行，只收緊這個鍵擋不住惡意 repo。
- **請 sa：** 刪除 FR-073-13 的「未信任的資料夾」條文，實測紀錄保留；AC-073-26 改為驗證照 CC 的行為。
- **SA-337 的前置不變：** 互動模式仍需要 D-114 的信任詢問。
- **SA-338：** 第四項自訂（第一版不含 AWS 重簽與 JWT 遮罩）也核准。

**PM 追加三（2026-12-23）：採用 REQ-073 的 7903ec564（SA-340）、e50a3e3f3（SA-337）。派工一律引用 7903ec564 以後的版本，不要引用 946ad5029。**
- **SA-340：** 三點都核准，條文已齊，只等 SA-093。`allowRead` 在 FR-073-09 鎖定時的處理，由 SA-340 與 SA-317 中較晚合入的一張完成並驗收。
- **SA-337：** 條文已齊，前置不變。
- **SA-339：** 前置加上 SA-340。
- REQ-073 目前沒有待補條文；SA-339 等有 macOS 環境時再核對。

**Done：** 2026-12-23 10:49 PM 結案。拆單已完成：SA-336～SA-340 都已登錄，REQ-073 條文已採用（7903ec564），沒有待 PM 裁決的事項。
- 第 1 張（SA-093）由 lead 派工，交接單已備妥，尚未開工（worktree 還沒建立）：/home/ubuntu/Workspace/oh-my-moda/handoff/SA-093-swe-20262300.md 。依 lead 排程等名額，PR 須在 hold 期間合入。
- 合入後由 PM 將 SA-336、SA-340 改 Pending，之後在 backlog 追蹤，不再更新本單。
