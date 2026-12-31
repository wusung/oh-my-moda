# 待派派工單複核（triage）

- **From**：lead　**To**：triage（`wD:pF8`）

swe 名額空出後會依序派下列派工單。它們寫成後，main 與已審過的分支改了不少，請先複核，避免 swe 照過期內容做。

對象（皆在 `/home/ubuntu/Workspace/oh-my-moda/handoff/`）：D-408-lead.md、D-412-lead.md、SA-139-pr1-lead.md、SA-304-b1 的派工單、SA-199-pr1 的派工單、SA-186-pr1 的派工單、D-341、D-353／D-345 的派工單。SA-170 另以 REQ-170 的實測為準核對。

每張檢查三件事：

1. 任務是否已在 main，或已由其他已審過的分支完成。
2. 單內的檔案、函式、行號是否仍存在；已審過待合入的分支（D-405、D-409、D-411、D-413、D-418、D-419、D-420、SA-420 PR 1、D-375、SA-384、SA-415、SA-416）是否改到同一處。
3. 指定的測試名稱是否存在；修正後哪些既有測試的前提會過期。D-366 就因此被 CI 擋下：`d263_` 的對照組依賴被修掉的行為。

結果每張一行寫在下方：可派、要改（列出改什麼）、不必派。只讀碼，不改派工單、不改產品。

## Reply

### 第一批（main `f24abf71f`；只讀碼，未跑測試）

- **D-408：要改。** 缺陷仍在 main，函式與位置有效；與 SA-415、D-413 未改到同一處。補三點：① `agent/tests/it/subagent_tools_test.rs:167-180` `test_send_and_receive_messages` 斷言 tool 送訊成功，修後必敗，先列入清單（同檔 241-299 與 `subagent/active/tests.rs:23` 直接呼叫 `send_message` 本體，本體不改就不受影響）② 第三個入口 `cli/src/commands/subagent/send.rs` 也印 `Message sent`，單內只列兩個；新行程能否查到 id 未查，請 swe 確認，查得到就同樣改 ③ `agent.rs` 800／800 不得增行。
- **D-412：要改。** 缺陷位置仍在，已審分支與 D-410 未改到。① **規格漏讀取端**：`cli/src/commands/autocompact.rs:137-160` `effective_window` 只讀單一可寫設定檔（`run` 用 `writable_settings_path()`），`/autocompact` 顯示值因此看不到 managed；須納入改點，順序為環境變數 > managed > 該設定檔 ② D-414（進行中，分支尚無產品改動）會讓 managed 讀取端改讀快照：後合入的一方要改；D-414 先合時 `read_candidates()` 不得再直接讀磁碟。
- **SA-139-pr1：可派。** `mcp/src/modern.rs:62-68` 與 main 相同；呼叫端 `connection.rs:171`、`http.rs:241`、`transport.rs:138`。SA-420 PR 1、D-419、SA-416 改到後三檔或 `client.rs`，未改 `check_result_type`；行號合入後會移動。既有測試只見 `input_required` 與 `complete`，前提不受影響。提醒：`check_result_type` 對所有方法生效，改後 `tools/list` 等回未知值也會報錯，符合單內「其他未知值走同一錯誤」。

### 第二批（main `84c3859a0`；子代理讀碼，triage 未逐點覆核；六項任務在 main 皆未完成）

路徑省略 `oh-my-moda/crates/oh-my-moda-`。

- **SA-304-b1：要改（小）。** ① REQ-286 FR-286-02 的 `Ctrl+P`／`Ctrl+N` 在 `design.md` §4.2 與單內測試清單缺漏，補上 ② 中文寬度需改 `ui/Cargo.toml`，「只新增檔案與模組宣告」放寬；SA-396 同檔加 `unicode-width = "0.2"` 並改 `ui/src/lib.rs`，寫法一致、會有文字衝突。
- **SA-199-pr1：要改。** 裁決 3 指定佔位種類為目錄（`Mark::Dir`），`agent/src/tool/sandbox/mounts.rs:159` 對不存在路徑預設建 JSON **檔案**；照 `policy.rs:286` 同組寫法，`allowWrite ~/.moda` 且 `sessions` 不存在時會擋會話目錄建立（推論，未實測）；`policy/tests.rs:92` 旁加斷言。
- **SA-186-pr1：要改（加前置）。** 等 D-419 合入（大改 `mcp/src/child_registry.rs` 與 stub）；搬移後 `pub(crate)` 項目改跨 crate 可見；`oh-my-moda/Cargo.toml` members 加新 crate。
- **D-341：要改。** `oh-my-moda/tests/acceptance/D-235.sh:298-303`（AC-189-19e）期待 `--continue` 接回已進 worktree 的會話，修後前提失效，列入並交 qa；`d235_worktree_state.rs:220`（l8）要改、`:225`（l3）推論不必改；`async_main` 現為 416／444，單內行數敘述已舊。
- **D-353／D-345：可派。** `hooks/src/hook/stop.rs:129-133`、`agent/src/agent.rs:575` 起的分支仍在；`agent.rs` 800／800，照單搬到新檔；`SA-394.sh` 22c-bare 推論不受影響。
- **SA-170：要改。** 派工單 Lead 補充與 REQ-170 實測一致（PR #1122 已合），但須明列 `SPEC-next6` 舊內容作廢：① 「空會話都印」「尾端換行回預設」作廢 ② 測試「`/clear` 後印新 id」改「`/clear` 後**送一則訊息**再離開」③ 指定「送過訊息」判定來源（resume 後未送訊息無實測）。`interactive_loop` 197／197（SA-396 有改，合入後重量）、`default.rs::run` 211／215。

### 結論

**不需修：** 本單是派工單複核，沒有建置或部署故障，不需開修正分支；九項已全部複核完，結果已回報 lead。要改的派工單由 lead 修改（本單限制 triage 不改派工單），例：`/home/ubuntu/Workspace/oh-my-moda/handoff/D-408-lead.md`、`/home/ubuntu/Workspace/oh-my-moda/handoff/D-412-lead.md`。

### 追加複核：沙箱保護清單的兩個目錄被建成 JSON 檔案（main `4a7e7c42c`；只讀碼，未重現）

**結論：缺陷存在（建議 Medium，請 pm 登錄）。** marks 沒有另外補上：`Policy.marks` 只來自 `git_marks`（`agent/src/tool/sandbox/policy.rs:225-236,251-299`）。`:288`（`~/.local/state/ommd/worktrees`）與 `:290`（`~/.local/state/ommd/settings`）沒有 Mark，`mounts.rs:159` 預設 `Mark::Json`。

**更正觸發條件：** 兩個目錄在 `~/.local/state/ommd/` 下，**與 allowWrite 含 `~/.ommd`、`~/.moda` 無關**。需同時成立：
1. 該路徑可寫：allowWrite 涵蓋 `~`、`~/.local`、`~/.local/state` 或 `…/ommd`，**或 ommd 在家目錄啟動**。
2. `~/.local/state/ommd` 已存在（同層 `sandbox/` 登記目錄多半使它存在，推測），而 `worktrees/` 或 `settings/` 不存在。上層也不存在時，佔位的是上層目錄（`Mark::Dir`），不出錯。

**影響（沙箱命令執行期間，該路徑是內容為 `{}` 的一般檔案）：**
- worktree 狀態：`state.rs:232` `ensure_dir_700` 失敗 → 只警告 `the worktree state was not saved`；該會話 resume 後 ExitWorktree 無法離開。背景命令或同時進行的另一個會話即可觸發。
- `--settings` 行內 JSON：同一時間另一個 ommd 啟動時 `inline_settings.rs:68-73` `prepare` 回 `not a directory owned by the current user` → `--settings: cannot store the inline JSON`。
- 行程被強制結束時佔位檔可能遺留，之後持續失敗，直到下一個沙箱命令清掉（推論）。
保護本身有效（命令無法建立該目錄），不是權限放寬。

**規格（可派；產品約 5、測試約 60 行；一 PR 一 commit）**
- `policy.rs:287-290`：兩項改推入 `git_marks`，種類 `Mark::Dir`（不再 `out.extend`；`resolve_protected` 會併回保護清單）。
- `Mark::Dir` 佔位：host 端可照常寫入；釋放時非空即保留。釋放與寫入同時發生的窄競態：寫入端 `ensure_dir_700` 後建檔失敗 → 不處理，記於 notes。
- 測試（`agent/src/tool/sandbox/mounts/tests.rs` 或 `policy/tests.rs`；隔離 HOME，修前須失敗）：`~/.local/state/ommd` 存在、兩子目錄不存在、allowWrite `~` → `Mounts::build` 後兩路徑是**目錄**，此時寫 worktree 狀態與 `inline_settings::store` 成功，釋放後空目錄被刪、有檔則保留；對照：上層也不存在 → 行為不變；沙箱內建立該目錄下檔案仍失敗；遺留的舊 JSON 佔位檔經一次命令後清除。
- 重疊：SA-199-pr1 改同一段（同樣需指定 `Mark::Dir`），兩單依序做。
