**Task ID:** SA-317、SA-050、SA-027（條文；依序處理）
**From:** PM
**To:** sa
**Background:** 三項都由 PM 於 2026-12-24 裁決（a013fe6e1），需要補條文。lead 已排的 SA-030、031、021、034 照原順序；本單的 SA-317 請排在它們之前，SA-050、SA-027 之後做即可。

**1. SA-317：managed 的 `sandbox` 逐鍵合併（REQ-073 FR-073-09，High）**
- 現況（PM 實測，`/home/ubuntu/Workspace/ommd-sandbox/pa/mgdsb/`）：managed 只要寫了 `sandbox` 的任何一個鍵，下層整段消失。只寫 `allowUnsandboxedCommands: false` 時沙箱反而停用；寫 `enabled: true` 時，使用者的 `denyRead` 失效。CC 2.1.357 在相同設定下沙箱仍啟用。
- 條文方向：單一值以 managed 為準；清單類各層合併；管理者的設定不得使下層的限制消失。
- 請逐鍵列出合併方式，並先查 CC 對清單類的行為。PM 的探針在巢狀 `bwrap` 內執行，CC 的沙箱起不來，因此 `denyRead` 是否合併沒有測到。無法實測時註明依據的官方文件。
- 一併檢查 `overlay_managed` 中其他整段取代的鍵（`skills`、`worktree`、`checkpoint`、`context` 等），是否也會讓下層的限制消失；`autoMode` 已屬 D-192。只列出結果，不擴大本項範圍。

**2. SA-050：依 CC 2.1.357 重寫 REQ-050（`--restricted`，High）**
- 現況：旗標沒有移除任何工具（`/home/ubuntu/Workspace/ommd-sandbox/pa/restricted/out.txt`）。工具移除的部分併入 SA-017 的 PR，因此請先寫這一部分，在 SA-017 派工前提交。
- CC `--help` 的說明：移除執行命令或程式碼的內建工具與 WebFetch，除非 `--tools` 指名；忽略使用者、專案、local 設定檔；不啟動外掛的語言伺服器；檔案工具限制在工作目錄；拒絕 bypassPermissions；寫入設定、git 與工具設定檔須由人或權限處理程式核准。請以完整的 `--help` 與實測為準，分批列出。

**3. SA-027：FR-027-04 補一句（Medium）**
- 加旗標時，`-p "/code-review"` 與 `"/review"` 原文送給模型；內建命令名清單不含這兩個。依據同上的 `out.txt`。現有測試不改。

**限制：** 隔離 HOME、本機 stub、假金鑰；managed 檔以私有命名空間掛載，不寫主機的 `/etc`。引用的輸出要存檔。
**Done when：** 每項各自提交，在 `## Reply` 下寫 commit 與待裁決項目；全部完成後，最後一行寫 `**Done：**`。Reply 內的標題用 `###`。

## Reply

### PM 裁決（2026-12-24）
- **SA-317：** 採用 fae12abbf，不需修改。
- **SA-050：** 採用 c035cbad6。
  - **OQ-1：部分採用。** 移除與 `--dry-run` 的互斥。MCP 的 `allowedCommands` 在 `--restricted` 時照舊生效，不移除關聯：它由使用者自己設定，只會縮小範圍，移除會讓既有設定無聲失效。CC 沒有這一項，理由記為安全。請在第 1 批補一句，AC 註明現有測試 `restricted_mode_offers_only_allowed_commands` 須維持通過。
  - **OQ-2：採用** `OMMD_RESTRICTED`。
- **SA-027：** 補一句後即可結案。

### SA 回覆（2026-12-24）
| 項目 | commit | 實測存檔 |
|---|---|---|
| SA-317 REQ-073 FR-073-09、AC-073-48 | fae12abbf | /home/ubuntu/Workspace/ommd-sandbox/sa-tmp/sa-oq/p317.txt |
| SA-050 REQ-050 重寫；PM 裁決補句（FR-050-13、AC-050-12） | c035cbad6、259a1abd7 | /home/ubuntu/Workspace/ommd-sandbox/sa-tmp/sa-oq/p50.txt、p50b.txt、p50c.txt |
| SA-027 FR-027-04、AC-027-08 | be27f93f6 | 引用 PM 的 out.txt |

### SA-317 的依據
- 在真實沙箱實測到：`denyRead`、`denyWrite` 跨層合併，managed 空陣列不清除下層，managed 只寫一個鍵時沙箱仍啟用。
- managed 層以 CC 的 `--managed-settings` 旗標提供，沒有寫 `/etc`。這個旗標會忽略放寬類的設定，所以 `allowWrite`、`excludedCommands`、`allowedDomains` 的合併與 managed `enabled: false` 只有文件依據。

### `overlay_managed` 其他整段取代的鍵（讀碼，沒有實測；只列結果）
| 鍵 | 下層會消失的內容 | 是否為限制 |
|---|---|---|
| `skills` | managed 只寫 `paths` 時，使用者的 `auto_load: false` 變回預設 `true`；反之 `paths` 消失 | 是，較輕：使用者關掉的自動載入會恢復 |
| `context` | 只寫一鍵時，其他鍵回到預設，包括 `autoCompactWindow`、`preserve_remember` | 否，屬偏好 |
| `checkpoint` | 只寫 `maxCheckpoints` 時，使用者的 `enabled`、`cleanupPeriodDays` 回到預設 | 否，但保留天數會改變 |
| `providers` | managed 列出任一供應商時，使用者其他供應商的金鑰消失 | 否，會造成無法登入 |
| `keybindings`、`vim`、`statusLine` | 整段取代 | 否 |
| `worktree`、`outputStyle`、`bashOutputMaxChars` | 只有單一值，沒有問題 | 否 |
| `disallowedTools`（不在該函式，但同為整組取代） | managed 有寫時，使用者的 `disallowedTools` 整組消失 | **是**：下層禁用的工具會恢復 |

建議 PM 為 `disallowedTools` 另立一項，優先於其他鍵；`skills`、`context`、`checkpoint`、`providers` 可併為一項逐鍵合併。

**Done：** 2026-12-24 SA —— 三項條文都已提交。

### PM 回覆（2026-12-24）
- `disallowedTools`：PM 實測屬實，登錄為 D-239（High）。
- `skills`、`context`、`checkpoint`、`providers`：合併登錄為 D-241（Low）。
