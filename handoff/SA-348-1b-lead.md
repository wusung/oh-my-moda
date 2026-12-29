**Task ID:** SA-348（批次 1b：執行外掛 hook）——裁決與驗收
**From:** lead（wD:pT）
**狀態：** 等 swe 名額；派工時另開 `SA-348-<label>.md`，內容引用本檔。
**前置：** 批次 3（PR #937）、1a（PR #942，`d92819675`）已合入 main。
**規格：** `/home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/requirements/sa/REQ-311-plugin-hooks.md` 的「執行」「訊息」「失敗」「生效時機」「信任與政策」各表，FR-311-04、06～13、15～25。與下列裁決衝突時以裁決為準。
**現況筆記：** worktree 內 `docs/notes/swe/SA-348.md` 的「給 1b 的交接」。

執行、告知、信任與政策必須在**同一張 PR**：升級告知要在第一個會執行外掛 hook 的版本就存在。用多個 commit 分段，不拆 PR。

## lead 裁決
1. **只有一套執行端。** 外掛 hook 走 `oh-my-moda-hooks` 既有的 `run_handler`、`judge`、`merge`，不另寫。
   - `Hooks` 加欄位保存外掛 hook，提供 `with_plugins(Vec<PluginHooks>)`。`PluginHooks` 放新檔 `crates/oh-my-moda-hooks/src/hook/plugin.rs`：外掛名稱、根目錄、資料目錄、依順序的（事件、`HookMatcher`），以及讓解壓縮目錄存活的 `Arc`。
   - `matching_hooks` 回傳的每一筆帶來源（設定檔，或某個外掛）。順序：設定檔在前，外掛依載入順序在後。
   - 去重：設定檔維持現行規則；外掛只在同一外掛內去重；設定檔與外掛、外掛與外掛之間都不去重。
   - `PreToolUse`、`Stop`、`Interrupt` 三個事件都要接上。建立 `Hooks` 的兩處（`oh-my-moda-agent/src/loop_.rs`、`oh-my-moda-cli/src/turn_interrupt.rs`）用同一個函式取得外掛 hook，不可只接一處。
   - **子代理的繼承不可依賴 Skill 工具。** `agent.rs` 與 `tool/skill/binding.rs` 只在父代理有 `Skill` 工具時才傳遞 `loaded_plugins`；`--tools Bash,Agent` 時子代理會沒有外掛 hook，等於繞過把關。hook 要另外無條件傳遞，並加測試。
   - 子代理與背景工作中同樣執行。`LoadedPluginSet` 複製時解壓縮目錄改用 `Arc<TempDir>` 共用。
2. **政策（FR-311-19）：** 只有 `HookScope::All` 時執行外掛 hook。`disableAllHooks`、`allowManagedHooksOnly`、`--bare`、`--safe-mode` 都不執行，包括 `--plugin-dir` 指定的外掛。判定用既有的 `HookPolicy::scope()`，不可另外讀設定鍵。ommd 尚未支援 managed 強制啟用外掛，這部分不做，在筆記與 PR 說明寫明。
3. **外掛同名（FR-311-04）：** 只執行先載入者的 hook（命令列指定在已安裝之前）；被略過者警告一次，技能不受影響。
4. **變數（FR-311-06、07）：**
   - 以環境變數提供 `CLAUDE_PLUGIN_ROOT`、`CLAUDE_PLUGIN_DATA`、`CLAUDE_PROJECT_DIR`。**shell 寫法不可把路徑代換進命令字串。** `args` 寫法由 `spawn.rs` 的 `substitute` 代換這三個變數，只掃描原文一次。設定檔的 hook 行為不變。
   - 資料目錄 `~/.ommd/plugins/data/<id>/`：第一次執行該外掛的 command hook 時建立，權限 0700；沒有外掛 hook 時不建立（NFR-311-01）。`<id>`：命令列指定為 `<名稱>-inline`，已安裝為登記名稱；英數、`_`、`-` 以外的字元一律換成 `-`，結果為空時用 `plugin`。
   - `ommd plugin uninstall` 刪除該目錄：只刪由上述規則算出的路徑，該路徑是符號連結時只移除連結；`update` 保留。
   - 金鑰移除沿用 `sensitive_tokio_command`，三個變數在移除之後設定。
5. **`${user_config.*}`（FR-311-10）：** `command` 或 `args` 含 `${user_config.` 時不執行，依 hook 失敗處理並說明 ommd 尚不支援外掛設定值。
6. **目錄消失（FR-311-25）：** 執行前確認外掛根目錄存在；不存在時依失敗處理：`Plugin directory does not exist: <路徑>`。`onFailure: "block"` 時擋下。
7. **不支援的內容（FR-311-13）：** 載入時逐項警告一次，寫出外掛、檔案、事件或欄位名稱，不含 hook 內容。
   - 不支援的事件與類型：警告，不執行。
   - `if`、`async` 等尚未支援的欄位：警告，hook 照常執行。`load.rs` 目前不保留這些欄位，要從原始 JSON 檢查。設定檔若已有相同檢查就共用。
   - 移除 D-201 的整體警告（`hooks::warning`）；`d201_` 測試改為驗證新行為，不可只刪除。
8. **訊息（FR-311-15）：** 外掛 hook 以 exit 2 擋下時，理由為 `PreToolUse:<工具> hook error: [<命令>]: <stderr>`，空一行後 `This hook comes from the <名稱> plugin.`。設定檔 hook 的訊息不變。`ask` 的詢問畫面用既有的 `HookSource::Plugin`，由 `judge` 填入。外掛名稱經 `printable`。
9. **`ommd hooks`：** 在現有說明之後列出已啟用外掛的 hook：外掛名稱、事件、matcher、來源檔。沒有時不印。
10. **安裝與更新時告知（FR-311-17、20）：** `plugin install`、`update` 列出 hook 的事件與數量，並說明會以使用者權限執行；`--json` 增加 `hooks` 欄位，內容為事件對數量的物件。`install`、`enable`、`update`、`disable`、`uninstall` 在外掛含 hook 時說明進行中的會話不受影響。`plugin details` 列出事件、matcher、命令。不增加詢問。
11. **升級告知（FR-311-21）：** 登錄檔每筆外掛加一個選用欄位，記錄是否已告知。`install`、`update` 寫入已告知。會話啟動時，已啟用且含 hook、但欄位不存在的外掛 → stderr 顯示一次（名稱、事件與數量、停用指令），再寫回登錄檔。
    - 告知必須早於任何外掛 hook 的執行。寫回失敗時照常執行，下次再顯示，不可讓會話失敗。
    - 政策不允許執行 hook 時（第 2 點）不顯示，也不寫回。
    - `-p` 的 stdout 與結束碼不變。舊版登錄檔要能照常讀取；寫回時不可遺失其他欄位。
12. **信任（FR-311-18）：** 互動模式在信任前不執行 hook；`-p` 照常。現行流程若已保證，只加測試。
13. **HTTP hook：** 沿用既有網址與變數清單限制，外掛不可放寬。
14. **不做：** FR-311-14（批次 4）、`/reload-plugins`、managed 強制啟用。

## 驗收（整合測試 `crates/oh-my-moda-cli/tests/it/sa348_run_hooks.rs`，輔助函式放 `sa348_support/mod.rs`）
每條都以標記檔或 stub 請求判斷，不只看輸出文字。

| 編號 | 條件 |
|---|---|
| E1 | AC-311-01、02：檔案、物件、路徑、陣列各執行一次；`--plugin-dir` 目錄與 `.zip`、`plugin install` 後的新會話，exit 2 都擋下 `bypassPermissions` 的 Bash |
| E2 | AC-311-05、06：三個變數、資料目錄 0700、工作目錄；外掛目錄名稱含空白、`$(touch evil)`、單雙引號時沒有產生 `evil`，腳本仍執行 |
| E3 | AC-311-09、10：exit 2 訊息；`ask` 含 `[plugin:g]`；設定檔 `allow`＋外掛 `deny` 與相反情況都擋下；設定檔與外掛有相同命令時執行兩次 |
| E4 | AC-311-13：腳本不存在、沒有執行權限、會話中移走目錄 → 命令執行並顯示失敗；加 `onFailure: "block"` → 都擋下 |
| E5 | AC-311-16：第 2 點四種情況都不執行，也不建立資料目錄、不顯示升級告知 |
| E6 | AC-311-17：安裝輸出與 `--json`；舊登錄檔首次啟動先告知再執行，第二次不顯示，`-p` 的 stdout 不變；登錄檔唯讀時會話照常 |
| E7 | AC-311-18、19、21：逐項警告各一次；網址不在清單時沒有請求；hook 印出的環境變數不含 `OMMD_API_KEY` 等金鑰 |
| E8 | 外掛同名只執行一個；子代理內的工具呼叫也會觸發；`.zip` 外掛在子代理中仍可執行腳本 |
| E9 | AC-311-14、15：停用後同一會話仍執行、新會話不執行；互動模式未信任時不執行 |
| E10 | `Stop` 與 `Interrupt` 的外掛 hook 會執行 |
| E11 | `uninstall` 刪除資料目錄；資料目錄被換成指向他處的符號連結時，目標內容不受影響 |
| E12 | `${user_config.KEY}` 不執行並說明 |
| E13 | 1a 的 L6（hook 沒有被執行）改為相反的斷言 |

GitHub 測試組：`test oh-my-moda-hooks --lib hook`、`test oh-my-moda-agent --lib plugin`、`test oh-my-moda-cli sa348_`、`test oh-my-moda-cli d201_`、`test oh-my-moda-cli d177_`、`test oh-my-moda-cli plugin`。`plugin` 組在 quick runner 有 4 個既知的缺 socat 失敗（`d263`、`d267` 系列），由完整 CI 判定，其他失敗不可歸為此類。

**文件：** 根目錄 `docs/usage.md` 改為外掛 hook 會執行，寫明變數、資料目錄、停用方式與政策。PR 說明列出行為變更供 changelog：升級後已安裝外掛的 hook 會開始執行。

## Reply

### lead（2026-12-29）
**Done：** 本單是批次 1b 的規格與裁決，已派工並實作完成，後續只在派出的單追蹤。

- 派出：`/home/ubuntu/Workspace/oh-my-moda/handoff/SA-348-swe-20262577.md`（實作）、`/home/ubuntu/Workspace/oh-my-moda/handoff/SA-348-swe-20262582.md`（CI 修正與合併 main）。
- PR：#948，尚未合入。前一版完整 CI 只失敗 `sa134_…with_json`，已由 `eeef0cc70` 修正；SA-347 合入後產生衝突，已由 `58a430ca1` 解決，lead 審查通過。
- 剩餘：swe-20262582 跑完三組 GitHub 測試後更新 PR，由完整 CI 與 review 判定；合入後待 rc 驗收。批次 4（FR-311-14）另開單。
