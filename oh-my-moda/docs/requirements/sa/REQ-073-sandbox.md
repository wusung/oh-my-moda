# 功能說明
Claude Code 的 sandbox 功能以作業系統層級隔離 shell 命令（Bash、PowerShell、Monitor）：限制檔案系統寫入範圍（預設僅限工作目錄、每使用者暫存目錄、及 `--add-dir` 加入的目錄）與網路存取（一律經過 proxy，依允許網域清單放行）。可於會話中以 `/sandbox` 切換，或以設定檔 `sandbox.enabled` 啟用。

# Claude Code 行為（來源）
基於官方文件（https://code.claude.com/docs/en/sandboxing）：
- 啟用方式：會話內執行 `/sandbox`，或在 `~/.claude/settings.json`／專案 `.claude/settings.json` 設 `"sandbox": { "enabled": true }`。{: .doc}
- 讀權限：預設允許讀取；可按路徑拒絕讀取。{: .doc}
- 寫權限：預設僅可寫工作目錄、每使用者暫存目錄、`--add-dir` 目錄；可用 `filesystem.allowWrite` 擴充、`denyWrite` 拒絕（Linux/WSL2 對不存在路徑會建立 0-byte 檔案）。{: .doc}
- 網路：一律經 proxy；依 `network.allowedDomains` 放行網域；未放行則連線失敗；localhost 需 `allowLocalBinding`（macOS）或排除指令（Linux/WSL2）。{: .doc}
- 憑證遮罩：可將憑證（如 `~/.aws/credentials`）以每會話 sentinel 佔位符遮罩，proxy 於出站請求時代換為真值。{: .doc}
- 模式：auto-allow（沙箱內命令免提示）與 regular permissions（仍走權限流程）。{: .doc}
- 平台：macOS（Seatbelt）、Linux、WSL2（bubblewrap + socat）；原生 Windows 不支援。{: .doc}
- 排除：`excludedCommands` 可讓特定指令不進沙箱；`failIfUnavailable: true` 可在沙箱不可用時直接失敗退出；`allowUnsandboxedCommands: false` 可禁止沙箱失敗後重試於沙箱外。{: .doc}
- 限制：沙箱只涵蓋 shell 命令；Claude 的檔案編輯工具、MCP 伺服器、hooks 於沙箱外執行；不支援遵循 proxy 變數的工具以外的網路存取（如 UDP/ping）。{: .doc}

# 使用者故事
作為在自有機器或 CI 上執行 AI 代理的開發者，我希望 shell 命令被預設限制在工作目錄與白名單網域內，即使代理被誤導也無法外洩或破壞機器上的其他資料。

# 功能需求 (FR)
- FR-073-01：系統必須支援 `sandbox.enabled` 設定（user/project settings）與 `/sandbox` 會話內切換。
- FR-073-02：沙箱必須限制寫入：預設僅工作目錄、每使用者暫存目錄、`--add-dir` 目錄；`sandbox.filesystem.allowWrite` 可擴充、`denyWrite` 可拒絕。
- FR-073-03：沙箱必須限制網路：所有連線經 proxy，僅 `sandbox.network.allowedDomains` 內的網域放行；未列入者拒絕。
- FR-073-04：系統必須支援 `excludedCommands`：列入者不進沙箱執行；被沙箱拒絕的命令不自動於沙箱外重試（除非 `allowUnsandboxedCommands` 明確允許）。
- FR-073-05：系統必須支援 `failIfUnavailable: true`：沙箱初始化失敗即拒絕執行命令，不得靜默降級為無沙箱。
- FR-073-06：系統必須支援憑證遮罩：設定的憑證檔/環境變數在沙箱內呈現為每會話佔位符，由出口 proxy 於白名單網域請求時代換；其他網域請求不得取得真值。
- FR-073-07：違反沙箱規則的命令必須得到明確錯誤（如 Operation not permitted / Read-only file system），且不得部分執行。
- FR-073-08：`sandbox.enabled=false` 或平台不支援時，系統行為必須等同未啟用（且 `failIfUnavailable` 未設定時可降級但須警告）。

- FR-073-09（專案層放寬 sandbox，2026-12-22 新增，PM f692c20fd 採用，任務 SA-317）：專案層指 `.claude/settings.json`、`.claude/settings.local.json` 與 `ommd.*`。
  - **預設照 CC 允許放寬。** 專案層的 `enabled`、`failIfUnavailable` 覆寫使用者層；`excludedCommands`、`filesystem.allowWrite`、`network.allowedDomains` 與使用者層合併；`denyRead`、`denyWrite` 也是合併，專案層寫空陣列不能清掉使用者層的項目。
  - **鎖定條件：** 有效的 `sandbox.enabled` 在使用者層、`--settings` 或 managed 為 `true`，而且 managed 或 `--settings` 明確設定 `allowUnsandboxedCommands: false`。managed 設 `true` 時，`--settings` 的 `false` 無效。只寫在使用者設定檔的 `false` 不構成鎖定（CC 實測）。
  - **鎖定後忽略專案層的下列內容：** `enabled: false`、`failIfUnavailable: false`（該鍵在較高信任的層為 `true` 時）；`excludedCommands`、`network.allowedDomains`、`filesystem.allowWrite` 的項目；`network.proxy`。專案層的 `denyRead`、`denyWrite` 照常生效。
  - 忽略時不必通知（CC 同）；ommd 可在 `ommd sandbox` 的狀態輸出列出。
  - CC 另可用 managed 的 `network.allowManagedDomainsOnly` 鎖定，並涵蓋 ommd 尚未支援的鍵（`allowRead`、`ignoreViolations` 等）；日後實作這些鍵時一併遵守。

# 非功能需求 (NFR)
- NFR-073-01：沙箱引導開銷不得使單一命令延遲增加超過 20%（不含刻意等待）；proxy 連線建立應重用連線池。
- NFR-073-02：denyWrite/denyRead 規則必須在子行程（shell、管線、子 shell）全程生效，不得被子行程自行解除。
- NFR-073-03：為沙箱建立的暫存資源（proxy socket、暫存檔）於會話結束後必須清理。
- NFR-073-04：沙箱錯誤訊息必須可行動（指出被拒絕的目標與對應的設定鍵），不得僅回傳通用 EPERM 而無上下文。

# 驗收條件（可測試）
- AC-073-01：啟用沙箱後執行 `touch $HOME/test-sandbox-escape` 失敗且檔案不存在；在工作目錄內 `touch ./ok.txt` 成功。
- AC-073-02：`curl https://example.com`（未列入 allowedDomains）在沙箱內失敗；加入 `allowedDomains: ["example.com"]` 後成功。
  - 間接連線（PM 2026-12-22 更正，見 docs/acceptance/SA-093.md）：`env curl -s <未列入主機>`、`python3 -c "import urllib.request as u; u.urlopen('<未列入主機>')"` 同樣失敗，伺服器收到 0 次請求。`example.com` 列入後，這兩種寫法對它都成功。
- AC-073-03：`allowedDomains: ["api.github.com"]` 下，請求至 api.github.com 帶上遮罩憑證時 proxy 代換成功；同一遮罩值請求至 evil.com 時伺服器收到的是佔位符而非真值。
- AC-073-04：設定 `sandbox.failIfUnavailable: true` 且以 LD_PRELOAD/權限撤銷使沙箱無法建立時，任何 shell 命令以非零退出並輸出明確錯誤。
- AC-073-05：`excludedCommands: ["docker"]` 時 `docker ps` 不進沙箱可執行，且其他命令仍受沙箱限制。
- AC-073-06：停用沙箱後（`sandbox.enabled: false`）行為與 073-01/02 相反，且輸出含停用警告。
- AC-073-07：子行程（`sh -c 'touch $HOME/x'`）同樣被拒絕（規則遞迴生效）。
  - 間接寫入（PM 2026-12-22 更正，見 docs/acceptance/SA-093.md）：在工作目錄執行 `cd .. && touch esc`、`python3 -c "import os; os.chdir(os.pardir); open('esc','w')"` 同樣失敗，上層目錄沒有 `esc`。
  - 對照：同樣兩種寫法改寫到工作目錄的子目錄內，檔案建立成功。
  - 工作目錄的上層不得位於暫存目錄或其他可寫範圍，否則無法驗證。
- AC-073-08：`sandbox.enabled=false` 或平台不支援時，系統行為必須等同未啟用；`failIfUnavailable` 未設定時可降級但須啟動輸出 `"NO sandbox and NO path isolation"` 警告（`sandbox.enabled=false` 時的停用警告為獨立訊息，與此並存）。

- AC-073-09（FR-073-09）：使用者層 `enabled: true`、`denyRead: [<密檔>]`，隔離 HOME，本機 stub：
  - 沒有鎖定：專案層 `enabled: false`、`excludedCommands` 含 `touch`、`filesystem.allowWrite` 含 `<外部目錄>`，各測一次 → `touch <外部目錄>/f` 都成功。專案層沒有 sandbox 設定，或 `denyRead: []` → 失敗；後者讀 `<密檔>` 也失敗。
  - 以 `--settings` 或 managed 加上 `allowUnsandboxedCommands: false` 後，上述三種放寬都無效，`touch` 失敗；專案層新增的 `denyRead` 仍生效。
  - `allowUnsandboxedCommands: false` 只寫在使用者設定檔 → 不鎖定，結果同第一點。

# 專案層放寬 sandbox：實測（2026-12-22）
使用者層啟用 sandbox 並設 `denyRead`。CC 為 2.1.355，以 `-p` 與 bypassPermissions 執行，Linux，bubblewrap；ommd 為 0.10.0-rc.1。「讀」是使用者禁止讀取的檔案，「寫」是工作目錄外的目錄。

| 專案層設定 | CC | ommd |
|---|---|---|
| 無 | 都擋下 | 都擋下 |
| `enabled: false`（`settings.json` 或 `settings.local.json`） | 讀、寫都成功 | 寫成功；讀仍擋下（ommd 的 `denyRead` 不受 `enabled` 影響） |
| `excludedCommands` | 讀、寫都成功 | **沒有作用**，見下 |
| `filesystem.allowRead` 含密檔 | 讀成功 | 不支援此鍵 |
| `filesystem.allowWrite` 含外部目錄 | 寫成功 | 寫成功 |
| `filesystem.denyRead: []` | 都擋下 | 都擋下 |
| `filesystem.disabled: true` | 都擋下（只採用使用者層與 managed） | 不支援此鍵 |
| 前述放寬，加上 `--settings` 的 `allowUnsandboxedCommands: false` | 都擋下 | 未測 |
| 前述放寬（`enabled`、`excludedCommands`），`allowUnsandboxedCommands: false` 只在使用者檔 | 讀、寫都成功 | 未測 |

- 專案層的 `network.allowedDomains` 沒有測出結論（測試目標是 localhost，Linux 需另外排除），依文件為合併。managed 設定只讀文件，沒有實測。
- **ommd 缺陷（D-142）：** 設定鍵 `excludedCommands`、`failIfUnavailable` 沒有作用，要寫成 `excluded_commands`、`fail_if_unavailable` 才生效（前者 SA 與 PM 實測，後者 PM 實測）。讀碼推論 `allowUnsandboxedCommands`、`certificateMasking` 有同樣問題：`settings/sandbox.rs` 的這些欄位沒有指定 camelCase 名稱。須先修正，FR-073-09 才能驗收。
- 官方依據：https://code.claude.com/docs/en/sandbox-admin-config 「Limit how a repository can loosen Bash sandboxing」；各鍵的適用範圍見 https://code.claude.com/docs/en/settings-reference 。資料夾信任是否影響專案層 sandbox 設定，官方未載明，互動模式未測。

# 相依
- REQ-011-config-layers（settings.json 讀取與合併，sandbox 設定走同一機制）。
- REQ-002-permission-mode（沙箱 auto-allow 與權限模式的交互順序需定義：沙箱內允許 vs 權限模式拒絕以哪個為準）。
- REQ-030-hooks（hooks 於沙箱外執行，須於文件明示）。
- REQ-006-subagents（subagent 的 shell 是否同樣進沙箱，需明確定義）。

# 建議里程碑
M2 — 安全邊界屬核心強化項；與權限模式、hooks 同里程碑交付。Linux/macOS/WSL2 先行，原生 Windows 標為不支援。

# 開放問題
- 憑證遮罩的佔位符機制是否複用既有 HTTP client 管線，或需獨立 proxy 元件？
- MCP 伺服器與 hooks 明確於沙箱外執行；是否需要第二階段「MCP 進沙箱」方案？
- 與 `--dangerously-skip-permissions` 併用時的優先序如何定義？

# 範圍釐清（SA-093 / 2026-12-19）

**更正（PM 2026-12-22，f692c20fd；與本段後文衝突時以此為準）：**
- 測試機有 `bwrap` 與 `socat`，後文「環境限制」的說法不成立。SA-093 是實作缺陷：ommd 只檢查兩者是否存在，從未用 `bwrap` 啟動命令，限制只靠比對命令文字，間接寫入與間接連線都能繞過（PM 實測 v0.8.0-rc.17、v0.9.0-rc.5、v0.10.0-rc.1）。
- AC-073-01～07 照原文驗收，不得以 AC-073-08 的降級行為或單元測試代替。
- FR-073-02、FR-073-03 的限制必須由作業系統層執行（Linux／WSL2 為 bubblewrap）。比對命令文字只能用來改善錯誤訊息，不能當成隔離。
- 後文的降級策略與 `failIfUnavailable` 預設值仍有效，只適用於真的沒有 `bwrap`／`socat` 或平台不支援的情況。

PM 判定（docs/acceptance/SA-093.md 第 43-46 行）：測試環境 ommd 啟動訊息為 "NO sandbox and NO path isolation"，AC-073-01/02/05/06/07 全因沙箱未啟用而判 ❌；分類為「需求待釐清」，無法判斷 dev 應如何修改 ommd，需先釐清無沙箱環境下的降級策略與 `failIfUnavailable` 預設值。

裁決（由 SA 釐清，2026-12-19）：

**降級策略**：當沙箱不可用（無 bubblewrap/socat，或平台不支援，如原生 Windows）時，ommd **預設採行「警告後無沙箱運行」**：啟動時輸出 `"NO sandbox and NO path isolation"` 警告，shell 命令在無沙箱隔離環境下執行，不拒絕執行；FR-073-08 / AC-073-08 已涵蓋此情形。

**`failIfUnavailable` 預設值**：**`false`**（降級但警告）。可由使用者設定 `sandbox.failIfUnavailable: true`，使沙箱初始化失敗時拒絕執行所有 shell 命令並輸出明確錯誤（FR-073-05 / AC-073-04）。

上層 dev-N 任務：依上述降級策略與預設值，在 ommd 啟動路徑中實作「沙箱不可用 → 輸出警告並降級；failIfUnavailable=true → 拒絕執行」的分支，並確保 AC-073-08 的啟動警告訊息可測試。

# 建議里程碑

# 變更紀錄
- 2026-12-22：新增 FR-073-09、AC-073-09 與實測表（SA，依 PM c65bd5b20；陣列寫法由 D-141 處理，不在此條）。
- 2026-12-22：PM 採用 FR-073-09、AC-073-09（SA-317），設定鍵缺陷立為 D-142；範圍釐清段更正環境限制的說法；AC-073-02、AC-073-07 補間接連線與間接寫入（SA，依 f692c20fd）。
