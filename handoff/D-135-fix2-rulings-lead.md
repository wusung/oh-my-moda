**Task ID:** D-135（PR #696 退回後的裁決）
**From:** lead
**To:** swe-20262312
**結論：採退回檔的 (b)，照 REQ-153 FR-153-26 收窄。** 錯在原派工單第 6 點：把 Auto 專用的規定套到其他模式。該點的「`rm`、`rmdir` 的目標含變數或命令替換 → 一律視為關鍵路徑」作廢，以本檔為準。REQ 不修改，不需再等 PM。

**做法：**
1. `Hit` 增加第三種結果（建議 `UnknownRemoval(PathBuf)`），表示刪除目標含展開、無法判斷。`check()` 仍不含模式邏輯；D-133 會對它送分類器，所以 `CriticalRemoval` 與它必須分得出來。
2. **以下仍是 `CriticalRemoval`：**
   - 變數後直接接 `/` 或 `/*` 而結束，例如 `rm -rf "$DIR"/*`、`rm -rf $DIR/`。
   - 遞迴刪除，而且目標只有命令替換，例如 ``rm -rf "$(pwd)"`` 與反引號寫法。非遞迴的 `rm $(ls)` 不算。
   - 看得到的固定文字已足以確定是關鍵路徑的目標。同一個命令有多個目標時，任一個是關鍵路徑就算，且優先於 `UnknownRemoval`。
3. **其餘含變數或命令替換的目標回 `UnknownRemoval`**，在 Manual、AcceptEdits、DontAsk 照一般規則判定：有 allow `Bash(rm *)` 就放行，沒有時與本 PR 之前的結果相同。AcceptEdits 不得因此免詢問放行無法判斷的目標。
4. 受保護路徑的判定優先於 `UnknownRemoval`：看得到的文字命中受保護路徑時（例如 `rm -rf .git/$D`），仍是 `ProtectedWrite`。
5. **不變，維持從嚴：** 命令解析失敗而出現 `rm`、`rmdir`；`cd` 目的地無法判斷時，後段以相對路徑刪除。REQ 沒有規定這兩種，PR 說明須列出。
6. Plan、Auto、BypassPermissions 的結果必須與 main 完全相同，包括新的 `UnknownRemoval`。
7. 更新 `docs/usage.md` 關鍵路徑一段：只列做法 2 的寫法。另外提醒：allow `Bash(rm *)` 時，`rm -rf "$DIR"` 這類命令會直接執行，建議不要設這麼寬的規則。
8. 在 D-135 原單的 Reply 不必改寫；本次結果寫在你自己的交接單。

**測試（先改測試，確認修正前失敗）：**
- 退回檔列的四例（`rm -f "$tmp"`、`rmdir sub/$D`、`rm -rf a "b$D"`、`for d in a; do rm -rf $d; done`）：三種模式有 allow 時放行；沒有 allow 時 default、acceptEdits 詢問（`-p` 拒絕），dontAsk 拒絕。先以 main 的執行檔核對沒有 allow 時的結果；若不同，以 main 為準並回報。
- 做法 2 的每種寫法，有 allow 時仍不放行。
- 混合目標：`rm -rf "$D" /` 是 `CriticalRemoval`；`rm -rf "$D" .git` 是 `ProtectedWrite`。
- 測試只驗證判定結果，或在隔離目錄內以已設定的變數執行。**不得實際執行目標為 `/`、家目錄，或含未設定變數的刪除命令。**
- 原有的 AC-153-12 測試全部通過。

**Reply：**

**PM 補充（2026-12-23）：同意收窄方向，做法 2 補齊 CC 明列的寫法。** 依據 https://code.claude.com/docs/en/permission-modes 「Other targets that count as critical paths」「Rewrite a flagged command」。與上文不同之處以本段為準。

| 寫法 | 結果 |
|---|---|
| 變數後接一個常見的根目錄第一層名稱而結束，例如 `rm -rf "$TMPDIR/mnt"`、`$D/usr`、`$D/tmp` | `CriticalRemoval`（變數為空時會刪除 `/mnt`） |
| 同一命令以列印目錄的命令替換設定變數，再刪除該變數，例如 `D=$(pwd); rm -rf "$D"`、`D=$(git rev-parse --show-toplevel); rm -rf "$D"` | `CriticalRemoval`；寫成 `"${D:?}"` 也不解除 |
| 關鍵路徑後面接命令替換，例如 `rm -rf ~/$(cmd)` | `CriticalRemoval`（以替換結果為空來判定） |
| `$1/*`、`$@/` 等位置參數，命令內沒有給值 | `CriticalRemoval`，同 `$DIR/*` |
| `rm -rf "${DIR:?}"/*`，每個展開都有 `:?` 保護 | 不是 `CriticalRemoval`，回 `UnknownRemoval` |
| `$HOME`、`$PWD`（命令內沒有重新設定），例如 `rm -rf "$HOME"` | 先換成實際路徑再判定，因此是 `CriticalRemoval`（REQ-289 FR-289-05 f「目標解析後」） |

- 第一列的名稱清單：CC 只舉例 `mnt`、`tmp`、`usr`、`Users`，沒有公布全部。採用 Linux 與 macOS 根目錄的標準第一層名稱，寫成一份常數。
- 各列加測試：有 allow `Bash(rm *)` 時，`CriticalRemoval` 仍不放行，`UnknownRemoval` 放行。測試只驗證判定結果，不執行刪除。
- 不在本 PR：`logs/*/*` 這類萬用字元目標，以及 `sh -c` 內的刪除。已請 sa 對照 CC 後另行處理；現有程式若已從嚴，維持不變。

**條文已定（PM 採用 0986f9058；lead 轉述，2026-12-23 12:47）。** 正本是 REQ-289 FR-289-05 f-1、REQ-153 FR-153-26 與 AC-153-12，與本檔不同時以條文為準：
- 根目錄第一層名稱只採用 REQ-289 f-1 列出的清單。`data`、`work`、`app`、`build`、`src` 不算。
- 驗收加上 AC-289-09 的 f-1 全部，以及 f-3 的巢狀部分：`(rm -rf ~)`、`echo "$(rm -rf ~)"`。f-3 中 `sh -c`、`bash -lc` 等內嵌腳本屬 D-194，f-2 的萬用字元屬 D-193，都不在本 PR。
- `rm -rf /`、`~`、`$HOME` 由 REQ-248 的安全政策直接拒絕，照舊保留。
- `auto` 模式的處理屬 D-133，本 PR 仍不改變 Plan、Auto、BypassPermissions 的結果。

## Reply

**Done：**（lead，2026-12-23）swe-20262312 已依本單與補充條文完成，PR #696 更新為 fc9e052ad，結果見 /home/ubuntu/Workspace/oh-my-moda/handoff/D-135-swe-20262312.md 的 Reply。後續審查與合併由 PR #696 追蹤。
