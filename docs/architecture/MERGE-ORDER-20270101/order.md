# 進行中分支的合併順序（2027-01-01）

作者：architect。**本輪（第八輪）只看 A 節**，它已取代第四～七輪。後面的第 0～4 節是前三輪的紀錄，與 A 節不同時以 A 節為準。

## A. 第八輪：測試清單加分隔行，納入 #1167～#1173

**方法：** 以 `git merge-tree` 對 70 個分支兩兩比對，再依 A.1 的順序模擬逐一合併，物件寫在暫存目錄。每個分支都先模擬併入 `07e207d15`，清單衝突依字母序解好。沒有併任何分支，沒有編譯，也沒有跑測試。基準 main `a7c18afdd`（產品程式與 `ec22e5b09` 相同，#1149 已合入）。

**五個重點：**

1. **分隔行有效。** 全部併入後，測試清單的衝突由大量降為 0，剩 29 組程式與文件衝突。掃描時還沒有任何 PR 併入它。
2. **第一張帶分隔行的 PR 合入後，沒併入的分支會衝突，包括目前可以合併的 10 張 PR。** 重推清單少了 14 張，見 A.0。
3. **#1172 現在重推；#1173 等 #1172 合入後只推一次。** D-433、D-375、SA-199 見 A.0 的表。
4. **D-433 與 D-375 現在有兩個測試檔衝突**，兩邊的測試都要留。產品程式可以自動合併，讀過合併後的行為，沒有發現問題。
5. #1167～#1171 與其他分支沒有新的程式衝突。其中只有 #1169 需要併入分隔行。

測試通過不代表組合通過：放行腳本只要沒有文字衝突就不併入 main，合併閘門只補做編譯檢查。A.3 的組合必須由後合者先執行 `git merge main` 再測。#1131（D-120）仍不要合，原因見 A.4。

### A.0 重推清單

**五張沙箱分支：**

| 分支 | 現況 | 要做的事 |
|---|---|---|
| **#1172 D-429** | 與 main 只有測試清單衝突 | **現在重推一次**，併入 `07e207d15`。與 D-433、D-375、SA-199 都沒有衝突，之後不必再推 |
| **#1173 D-426** | 測試清單衝突；另與 #1172 衝突於 `policy.rs` | **等 #1172 合入後，執行一次 `git merge main` 再推。** 現在推的話，#1172 合入後還要再推一次。解法見 A.2 |
| **D-433**（未開 PR） | 測試清單衝突；與 D-375 衝突於兩個測試檔 | 開 PR 前併入 `07e207d15`。與 #1172、#1173 沒有衝突，不必等。與 D-375 誰後合誰再推一次 |
| **D-375**（未開 PR） | 目前與 main 沒有衝突，但分隔行合入後會有 | 開 PR 前併入 `07e207d15`。與 #1172、#1173、SA-199 沒有衝突 |
| **SA-199 第 1 張**（未開 PR） | **已與 main 衝突於 `agent/src/lib.rs`**（SA-203 已合入）；另與 #1173 衝突於 `policy.rs`、`policy/tests.rs` | 功能尚未啟用，等 #1173 合入後，執行一次 `git merge main` 再開 PR |

不衝突不等於不用重測，組合測試見 A.3。

**其他 PR：**

| 狀態 | PR |
|---|---|
| 已在 platform 的重推清單 | #1127、#1136、#1138、#1146、#1147、#1150、#1151、#1153、#1154、#1155、#1159、#1163、#1164、#1165 |
| **要加入：現在就與 main 衝突** | 立刻推：#1169（D-428）、#1172。等前一張合入再推：#1162（D-422，另有 `loop_setup.rs`）、#1166（D-413）、#1173 |
| **要加入：現在可合併，分隔行合入後會衝突** | #1097、#1133、#1139、#1142、#1143、#1144、#1148、#1157、#1158 |
| 不需要併入 | #1108、#1126、#1128、#1131、#1134、#1135、#1140、#1141、#1145、#1152、#1156、#1160、#1161、#1167、#1168、#1170、#1171 |

- **#1159 目前可以合併，其餘 13 張已與 main 衝突。** 加上上表第三列的 9 張，就是重點 2 說的 10 張。
- 第三列的 9 張若能在第一張帶分隔行的 PR 之前合入，就不必重推，但彼此仍可能在清單衝突。建議下次有其他理由要推時一併併入。
- 已知還要解程式衝突的 PR，等前一張合入後併 main 一次即可，不要先單獨推分隔行：#1166 等 #1153、#1162 等 #1164、#1154 等 #1166、#1173 等 #1172。
- 尚未開 PR 的分支，開 PR 前都先併入 `07e207d15`。不受影響的只有 D-188 第 2 張、SA-441、D-341、D-095、D-374、SA-187 第 3 段。
- 本機比 PR 新、還沒推的分支：#1140、#1143、#1144、#1146、#1154。以本機版本重推。
- **解清單衝突時，把自己的 `mod` 放在同編號的分隔行下方。** 每個分支的編號都有對應的分隔行。接在檔尾或別人的分隔行下方，會再次互相衝突。

### A.1 建議順序

同一組可以同時測試。箭頭表示先後，其餘誰先通過誰先合。

| 組 | 分支 | 說明 |
|---|---|---|
| 0 工具 | #1128、#1134、#1135、#1160、#1161、#1168 | 彼此沒有衝突，也不必併入分隔行。分隔行已解決清單衝突，#1128 不再是前提 |
| **1 安全** | D-418 → D-413；#1136（D-383）；D-409 → D-411；D-405 C1 → D-405 C2；D-406；#1169（D-428）；D-416；**#1172（D-429）→ #1173（D-426）→ SA-199 第 1 張**；**D-375、D-433（誰先好誰先合）**；SA-437；#1147（D-387）；#1146（D-401）；D-382 → D-422 | D-405 C2 已包含 C1 的 commit。#1173 要等 #1172；SA-199 要等 #1173 |
| **1 安全，較晚就緒** | D-414 | 測試還沒通過。**不要讓別的分支等它**；誰後合誰照 A.2 解 |
| 2 權限與技能 | #1140（D-346）、SA-416、#1142（SA-415）、#1141（D-372）、D-407、D-400、D-408、D-405 C2 → SA-138 | D-346 排在 D-387、D-405 C1 之後；C2 還沒好時不必等，由 C2 解衝突。D-407 排在 D-413 之後 |
| 3 MCP | SA-416 → SA-139 → SA-420 PR 1 → SA-420 PR 1b | PR 1b 已包含 PR 1 的全部 commit。PR 1 若還沒開，可以只開 PR 1b |
| 4 外掛與啟動 | #1127（D-366）→ D-358 → #1145（D-340）→ #1139（SA-220）→ SA-384 → SA-050 | SA-050 與四個分支衝突，放最後只解一次 |
| 5 互動 | #1108（SA-116）、SA-170、D-188 第 2 張、SA-187 第 2 段 → 第 3 段、#1144（SA-396）→ D-425、SA-304 B1 | D-425 已包含 D-423、D-424 的 commit，兩者都就緒時只開 D-425；SA-187 第 3 段同樣已包含第 2 段；SA-304 B1 與 SA-396 誰先合都可以，衝突很小 |
| 隨時 | #1143（SA-369）、#1138（D-390）、#1097（SA-366）、#1133（D-230）、#1126（D-331）、D-420、D-432、D-353、SA-370 第 1 張、#1148（D-150，只加測試） | #1133 的 CI 失敗、#1127 的 `build-test` 失敗，要先修 |
| 最後 | #1131（D-120） | 排在 SA-050 之後，先處理 A.4 |

**D-422 若先就緒，可以先合**，改由 D-382、SA-050 各自解衝突，解法相同。

依此順序模擬到 D-120 之前，`module_lint` 為 `MODULE-LINT OK 1798`；測試清單 579 個 `mod`，沒有重複，也沒有漏登記。D-353 把一段程式移出 `agent.rs`，合併後為 785 行。D-120 沒有納入。

### A.2 文字衝突：後合者要改的地方

| 後合者 | 對象 | 檔案 | 解法 |
|---|---|---|---|
| D-413 | D-418 | `cli/src/commands/plugin/install/tests.rs` | D-418 刪除整個檔。**採刪除**；D-413 只是移除其中的舊欄位 |
| D-407 | D-413 | `docs/usage.md` | 保留 D-407 的新增項；`run.sh` 那一條用 D-413 的，不可留下「`.claude/skills` 內的…」舊句 |
| D-411 | D-409 | `docs/usage.md` | 第一條用 D-409 的，再加 D-411 的第二條 |
| SA-420 PR 1b | SA-416 | `mcp/src/client.rs` `send_tool_call` | 簽章與 `conn.tool_call(…, renewed)` 用 SA-416 的；預設時限由 `timeouts.request` 改成 **`timeouts.tool_call`**。漏改時不會有編譯錯誤，但工具呼叫會沿用一般請求的時限 |
| SA-139 × SA-420 PR 1、PR 1b、SA-416 | — | 沒有衝突 | `check_result_type` 多一個遮蔽參數；三個呼叫處在模擬結果中都已更新，由編譯檢查確認 |
| D-340 | D-414 | `cli/tests/it/d179_broken_settings_mcp.rs`（9 處） | managed 檔損毀的案例一律用 D-414 的 `assert_aborted`。「兩個檔」那一例用 D-414 的檔名，呼叫補上 D-340 的第三個參數 `None` |
| SA-384 | D-414 | 同上，「外掛」一段 | 保留 SA-384 的對照（`DENY_BAD` 時外掛伺服器會啟動），最後一行改成 `assert_aborted` |
| SA-384 | D-340 | 同上 | SA-384 段落中的 `session` 呼叫都補第三個參數 |
| SA-369 | D-414 | `cli/src/setup/version_gate.rs` | `pub(super) fn can_recover`，內容用 `Commands::Doctor { .. }`；只取一邊會編譯失敗 |
| SA-384 | D-366 | `cli/src/commands/plugin/state.rs` | 採 D-366，刪掉建立新 `InstalledPlugin` 的 `else` 分支 |
| SA-220 | D-358 | `cli/src/commands/session/mod.rs` | 採 SA-220，刪掉舊實作；確認 `--bare` 會傳到頂層命令的路徑 |
| SA-050 | D-382 | `agent/src/repo_git.rs` `command_at` | 受限模式與一般模式兩條路徑都要停用 hook 與 `core.fsmonitor` |
| SA-050 | D-358 | `cli/src/setup.rs`、`background/daemon.rs`、`background/trust.rs` | 條件取聯集：`blocked`、`strict_mcp_config`、`bare`、受限模式；`keep_bare` 與 `keep_restricted` 都保留 |
| SA-050 | SA-384 | `cli/src/commands/plugin/hook_notice.rs` | 簽章用 SA-384 的 `(names, field)`，第一行保留 SA-050 的 `check_write()` |
| D-423 | SA-396 | `cli/src/interactive/queued.rs`、`queued/tests.rs` | 以 SA-396 的結構為準，重做兩個行為：單行上限只套用在打字內容；快取遺失的通知只印一次 |
| D-120 | SA-050 | `cli/src/commands/background/attach.rs` | D-120 移除了 `--resume` 行程；受限模式要在背景行程本身維持，不能只刪掉 SA-050 的旗標 |

| **D-422** | D-382 | `agent/src/repo_git.rs` | 見下方，不能只取兩邊文字 |
| D-422 | main（SA-203 已合入） | `agent/src/agent/loop_setup.rs` | `let mut tools`，先 `bind_plan_files(&mut tools)`，再取 `skill_listing`，最後呼叫三個參數的 `system_prompt_parts` |
| SA-050 | D-422 | `agent/src/repo_git.rs` | 採 D-422 的 `plan_at` 結構；`plan_at` 的條件改為 `level != Untrusted && !restricted::active()`。只改 `command_at` 會漏掉非同步路徑 |
| D-405 C2 | D-346 | `hooks/src/hook/permission_request.rs` | 保留 D-346 的 `let mut first_allow`；迴圈用 C2 的四個欄位與 `judge(&hook, outcome).limited(approves)`。`limited` 必須在記錄 `first_allow` 之前，否則範圍外的核准會生效 |

| **D-426（#1173）** | D-429（#1172） | `agent/src/tool/sandbox/policy.rs` `protected` | 見下方 |
| SA-138 | D-405 C1、C2 | `config/src/settings/hook_command.rs` | `condition` 與 `background` 兩個欄位都留，`Default` 也各補一行。C2 時 `condition` 保留 `deserialize_with = "present"` |
| SA-138 | D-405 C2 | `hooks/src/hook.rs`、`hook/post_tool.rs`、`hook/permission_request.rs` | 保留 C2 的 `condition::applies` 判斷，`run_handler` 用 SA-138 的三個參數。`permission_request.rs` 回傳的四個欄位（含 `approves`）不可少，否則範圍外的核准會生效 |
| SA-304 B1 | SA-396 | `ui/Cargo.toml`、`ui/src/lib.rs` | 兩個模組宣告都留。`unicode-segmentation` 與 `unicode-width` 各留**一行**；`unicode-width` 重複會讓整個 workspace 無法解析 |

| **SA-199 第 1 張** | D-426 | `policy.rs`、`policy/tests.rs` | 見下方；測試兩邊都留 |
| SA-366 | D-433 | `agent/src/tool/sandbox/credentials.rs` | 用 D-433 的格式，加一行 `(".ommd/chatgpt", Absent::PrivateDir)`。寫成其他種類也能編譯，但會變成檔案 |
| D-433 × D-375 | 誰後合誰解 | `config/src/credentials/tests.rs`、`agent/src/tool/sandbox/placeholder/tests.rs` | 兩邊的測試都留；衝突標記把函式結尾的 `}` 留在外面，兩個測試函式之間要補上一個 `}` |
| SA-441 | D-400 | `agent/src/approval_prompt/dialog/tests.rs` | 兩邊的測試都留，同樣補 `}` |
| D-350 | D-405 C2 | `hooks/src/lib.rs` | `extern crate` 與 `mod condition;` 兩行都留，`extern crate` 在前，巨集才能用於後面的模組 |
| SA-199 第 1 張 | main（SA-203 已合入） | `agent/src/lib.rs` | 兩個 `mod` 都留，`nofollow` 保留 `#[cfg(unix)]` |
| D-353 | SA-050 | `docs/usage.md` | 兩段都留 |
| **D-425** | SA-396 | `cli/src/input_queue.rs`、`interactive/queued.rs`、`queued/tests.rs`、`restore_input.rs` | 見下方 |

先後對調時，由實際的後合者照同一欄處理。

**四張沙箱分支合併後，`protected` 這一段的最終內容**（SA-353 的巢狀 repo 那一段不變）：

```rust
    // D-429：四個都是檔案，留在 `out`，佔位用預設的 JSON 檔。
    out.extend(ctx.home.iter().flat_map(|h| [oh_my_moda_config::trust::list_path(h), h.join(".ommd.json"), h.join(".claude.json"), h.join(".claude/mcp.json")]));
    // D-426：兩者都是目錄，只放進 `git_marks`。
    git_marks.extend(ctx.home.iter().map(|h| (crate::tool::worktree_access::state::dir_in(h), Mark::Dir)));
    git_marks.extend(ctx.home.iter().map(|h| (oh_my_moda_config::inline_settings::dir_in(h), Mark::Dir)));
    // SA-199：會話目錄。
    let custom = oh_my_moda_config::env::lookup_env("OMMD_SESSIONS_DIR").map(PathBuf::from);
    git_marks.extend(session_dirs(ctx.home, ctx.cwd, custom).into_iter().map(|dir| (dir, Mark::Dir)));
```

| 步驟 | 文字衝突 | 應保留的內容 |
|---|---|---|
| 1. D-429 | 無 | — |
| 2. D-426 | `policy.rs` | `out.extend` 只留 D-429 的四項版本；兩個狀態目錄改用 `git_marks`，不可同時留在 `out` |
| 3. D-433 | 無 | `Policy::new` 的 `mut marks` 與 `add_credential_placeholders` 自動併入 |
| 4. SA-199 第 1 張 | `policy.rs`、`policy/tests.rs` | 行內設定那一行用 D-426 的 `git_marks` 版本，**不可退回** SA-199 那一側的 `out.extend`；再接會話目錄兩行 |

原本的註解照各分支保留，上面為了說明而縮短。D-433 是安全修正；SA-199 的功能尚未啟用，所以排最後。

**只解文字衝突會漏掉的事：**

1. 丟掉 D-429 的兩個檔案時，其他分支的測試與所有單元測試仍會通過。請在 `policy/tests.rs` 的 `settings_are_protected_in_every_writable_root` 加 `has("home/.claude.json")` 與 `has("home/.claude/mcp.json")`，不需要 `bwrap` 就能擋下。
2. 步驟 4 退回 `out.extend` 時，行內設定目錄會再次被佔位成 JSON 檔；D-426 的單元測試會失敗，所以 agent `--lib` 不可省。
3. `d429_`、`d426_`、`d433_` 在沒有 `bwrap` 時會印 `SKIPPED` 並算通過。後合者要確認 log 有 `bwrap self-check: PASS`。

**四張合起來的核對**（讀碼，沒有實測）：

| 疑慮 | 結論 |
|---|---|
| 同一路徑登記兩種佔位 | 沒有。D-429 的四個檔、D-426 的兩個目錄、D-433 的八個位置、SA-199 的會話目錄彼此不同 |
| `~/.moda/auth.json`（D-433）與 `~/.moda/sessions`（SA-199）同在 `~/.moda` | 不會互相覆蓋。上層存在時各自掛載；上層不存在時，以 `~/.moda` 目錄佔位，兩者一起擋下。主機端可以照常寫入，寫過的目錄不會刪除 |
| `~/.claude/mcp.json`（D-429）與 `~/.claude/mcp-credentials.json`（D-433） | 同上 |
| D-433 對已存在的憑證加了唯讀掛載，是否蓋掉隱藏 | 不會。同一路徑的掛載順序是唯讀在前、隱藏在後 |
| `MARKS` 索引錯位 | 不會。四張中只有 D-433 新增內容，加在最後（索引 3）；`Mark::content` 沒有萬用分支，新增種類時漏寫就無法編譯 |
| D-230 的第二份清單 | D-230 在 `config/src/sandbox_placeholder.rs` 的 `MARKS` 仍是 3 項，D-433 是 4 項。D-230 目前只用來判斷設定檔，結果不受影響，但它註明要同步。後合者補上，或照下一段改成共用一份 |

**D-375 × 佔位檔（已修，`e9459c4ea`）：**

- 寫入者改取共享鎖，與佔位持有者並存；寫入者之間另以記錄鎖互斥。上一輪提出的問題已解決，lead 已放行。
- **與 D-433 合併後的行為（讀碼）：** 憑證庫位置是佔位時，D-433 的 `has_store` 視為不存在，因此會進入舊憑證庫遷移；遷移最後呼叫 D-375 的 `save`，看到檔案存在就原地寫入，掛載不會被卸下。佔位釋放時內容已不同，檔案會保留。
- **`migrate_legacy_store` 的條件要保留 D-433 的 `has_store` 版本。** 改回 `path.exists()` 時可以編譯，但命令執行期間不會遷移。
- **後合者補一個端到端案例：** 沙箱命令執行中執行 `auth login` → 寫入成功，命令讀不到，命令結束後憑證仍在。D-433 現有的 `d433_host_writes_during_a_command_survive` 直接用 `std::fs::write`，抓不到這條路徑。

**D-433 × SA-366：** `Absent` 沒有預設值，漏填無法編譯。`create_hidden_dirs` 與 D-433 的佔位目的相同，合併後以 D-433 為準，並加一個「命令的 `HOME` 與真正的 HOME 不同」的案例。

**SA-396 × D-425 的做法：**

- SA-396 讓送出的內容改走 `Unit.full`，不再由佔位符文字展開；D-425 的標記則加在 `resolve` → `mark::compose`。只取 SA-396 時，閒置時送出的貼上不經過 `mark`，標記與跳脫都會消失。
- `Unit::composed`：把輸入項目轉成 `mark::Segment`（`Item::Paste` 且 `is_oversized` 為折疊段，其餘為一般段），以 `mark::render` 產生 `full`。
- 排隊項目的 `item.full()` 已在 `Item::new` 經過 `mark::render`，直接送出，不可再標記或跳脫一次。
- SA-396 的 `admit` 把單行上限套在完整內容上，會讓 D-423 失效。上限只套在使用者打的部分。
- `restore_input::encode`：以 `mark::original` 取回分段，每段用 SA-396 的 `edit::pasted(next_paste_n(), 文字)` 放回。
- 使用者自己打出的 `[Pasted text #N …]` 仍是一般文字，不可展開（SA-396 的既有要求）。
- **補測試：** 閒置與排隊各送一次長貼上，請求內容都恰好有一組標記；超過 64 KiB 的貼上不截斷。

**D-422 × D-382 的做法：**

- D-382 的 `config_hooks()` 直接呼叫 `.output()`，受信任與未受信任的路徑都會經過。`plan_at` 內保留它，D-422 的 10 秒上限與中斷都管不到這一步。
- 把查詢與解析拆開：查詢命令放進 `Plan`，讓同步的 `command_at` 直接執行，非同步的呼叫端以 `run(…, deadline)` 執行。讀不到設定時仍不執行 git。
- `code_conventions/prompt.rs` 的 `sample_async` 呼叫同步的 `repo_git::command`，合併後也會先跑這個查詢，要一起改。
- `d422_slow_git.rs` 的假 git 只停在 `status`。**補一個停在 `config` 的案例**，否則這個問題會通過測試。

### A.3 沒有文字衝突，但必須重跑的組合

「加跑」是後合者除自己的測試外要加的篩選字；沒有註明 crate 的都在 `oh-my-moda-cli`。篩選字都已確認有對應的測試；對方還沒合入時會是 0 項，腳本會判失敗，所以要先併入含對方的 main。

| 組合 | 互相影響的地方 | 加跑 |
|---|---|---|
| **D-414 × 既有測試** | 損毀的 managed 檔由「照常啟動、從嚴處理」改為中止啟動。`d174_safe_mode_policy.rs:520` 與 `sa359_mcp_http.rs:110` 都寫入損毀的 managed 檔，`777ff89b2` 已改斷言，腳本也已加入這兩組 | `d174_`、`sa359_` |
| **D-422 × D-382 × SA-050** | 都改 `repo_git.rs`：非同步執行、停用設定式 hook、受限模式 | `d422_`、`d114_`、`d382_`、`d385_`、`sa050_`、`sa377_`、agent `--lib` |
| **SA-437 × D-346** | D-346 讓 `--permission-prompts none` 與 `denyInsteadOfPrompting` 下的詢問先交給 `PermissionRequest` hook；SA-437 在這兩種情況直接拒絕，hook 不會執行。結果較嚴，不是繞過；要不要一致由 pm 決定，並寫進使用說明 | `sa437_`、`sa346_`、`d387_`、agent `--lib` |
| SA-437 × D-387 | 合併後仍以命令本身判斷能否由 hook 或 `auto` 核准，SA-437 改寫原因不會放寬關鍵刪除 | `sa437_`、`d387_`、`d183_` |
| SA-437 × D-383、D-413、D-372 | 技能的內嵌命令走同一個權限判定 | `sa437_`、`d383_`、`d413_`、`d320_` |
| SA-437 × D-428 | 讀取範圍包含專案記憶目錄，D-428 改變它的位置 | `sa437_`、`sa172_`、`sa178_`、`d428_` |
| D-405 C2 × SA-415 | C2 的比對共用 `permission_rules`；SA-415 沒有改 C2 用到的函式簽章 | `d405_`、`sa415_`、config `--lib` |
| D-405 C2 × D-406、D-346 | `if` 不相符時整個 hook 不執行，`defer` 與核准都不會發生 | `d405_`、`d406_`、`sa346_`、hooks 全部 |
| SA-170 × SA-116、SA-396 | 都改互動回合的入口；提示只在本次送過訊息時才印 | `sa170_`、`sa116_`、`sa396_`、`d124_`、`sa110_` |
| D-420 × SA-346 既有 hook 測試 | SessionStart 的過長內容改為存檔 | `d420_`、`d202_`、`sa346_` |
| **D-429 × D-426 × D-433** | 都改沙箱保護清單與佔位種類 | `d429_`、`d426_`、`d433_`、`sa353_`、`sa093_`、`d268_`、agent `--lib` |
| **D-433 × SA-366、D-230** | 見 A.2：目錄的佔位種類、佔位內容清單 | `d433_`、`sa366_`、`d230_`、agent `--lib`、config `--lib` |
| **D-375 × D-433、D-429、D-230** | 見 A.2：佔位檔與原地寫入並存、舊憑證庫遷移 | `d375_`、`d433_`、`d429_`、`d230_`、`d426_`，加上 A.2 要補的案例 |
| **SA-199 × D-426、D-433** | 會話目錄的佔位種類；同在 `~/.moda` 的憑證檔 | `d426_`、`d433_`、`sa353_`、agent `--lib` |
| **SA-396 × D-425** | 貼上的標記、單行上限、取回輸入列 | `sa396_`、`d423_`、`d425_`、`sa201_`、cli `--lib` |
| D-425 × SA-116、SA-170 | 都改 `input_queue.rs` 或互動回合入口 | `d425_`、`sa116_`、`sa170_` |
| D-353 × D-358、SA-050 | 都改裸模式或受限模式下的代理 | `d345_`、`d358_`、`sa050_`、agent `--lib` |
| D-353 × D-405 C2、SA-138 | 都改 hooks crate；`Stop` 警告只印一次 | `d353_`、`d405_`、`sa138_`、hooks 全部 |
| SA-187 第 3 段 × SA-396、D-188 | 提問卡的按鍵讀取，與訊號結束時的終端還原 | `sa187_`、`sa396_`、`d188_`、ui `--lib` |
| D-429 × D-375 | 主機端 `mcp add` 改寫 `~/.claude.json`；原地寫入後，執行中命令的保護不會失效 | `d429_`、`d375_` |
| SA-138 × D-405 C2 × D-346 | 三張都改 `PermissionRequest` 的迴圈 | `sa138_`、`d405_`、`d406_`、`sa346_`、hooks 全部、config `--lib` |
| D-188 × SA-138、D-405 C2 | 都改 hook 的執行流程；`Interrupt` 改在背景執行，輸出等待也改寫 | `d188_`、`sa138_`、`d405_`、`sa118_`、`sa348_`、hooks 全部 |
| D-188 × SA-170、SA-116 | 都改 `turn_interrupt` 或互動模式的結束流程 | `d188_`、`sa170_`、`sa116_`、`d217_`、`d218_` |
| D-188 × D-422 | D-422 讓組系統提示時也能中斷，因此多一個會觸發 `Interrupt` hook 的時機 | `d188_`、`d422_`、`sa348_` |
| D-432 × D-382、D-422、SA-050 | 預設分支的判斷會執行 git | `d432_`、`d152_`、`d114_`、`d249_`、agent `--lib` |
| SA-187 × D-346、SA-415 | 提問工具的標頭與結果改由工具印出，hook 核准或拒絕時走另一條顯示路徑 | `sa187_`、`sa346_`、`sa415_`、`d023_` |
| D-414 × D-409 × D-411 | 同一個鍵 `deniedModels`，同一個檔 `provider/policy.rs`。D-414 把字串改寫成單項清單，另兩者判斷封鎖 | `d409_`、`d411_`、`d414_`、config `--lib` |
| D-413 × D-383 | D-413 把 `skills.paths` 與 `/skill load` 的技能視為專案技能；D-383 要求資料夾本身受信任，`allowed-tools` 才有效。合起來後，使用者自己設定的技能在只由上層取得信任的資料夾中也不能靠 `allowed-tools` 放行 | `d413_`、`d383_`；後合者在使用說明的遷移寫法註明這個前提 |
| D-413 × D-372 | 都改 `tool/skill/binding.rs`。D-372 只清空技能目錄；`skills.paths` 的技能走另一條路，safe mode 下 `/<名稱>` 仍會把內文送給模型 | `d413_`、`d103_`、`d174_`（D-372 沒有 `d372_` 開頭的測試）；處理方式見 A.4 |
| D-413 × D-407 | D-413 新的讀取路徑共用 D-407 改過的布林判斷 | `d413_`、`d407_`、`d320_` |
| D-346 × D-387 | 同一個檔 `permission_request.rs`。`auto` 不得核准關鍵刪除；D-346 讓更多情況先問 hook。讀合併結果，兩者共用 `hook_may_approve`，方向一致 | `d387_`、`d183_`、`sa346_`、agent `--lib` |
| D-346 × D-405 | 帶 `if` 的 hook 不算核准；D-346 改採最先完成的核准。帶 `if` 的先完成時不可佔掉名額 | `d405_`、`sa346_`、hooks 全部 |
| D-405 × D-406 | 同一個 `PreToolUse` 流程：`if` 取消核准，`defer` 仍要拒絕 | `d405_`、`d406_` |
| SA-416 × D-346、D-387 | 標記的工具只能由人核准；hook 與 `auto` 都不行 | `sa416_`、`sa346_`、`d387_` |
| SA-415 × D-346 | 都改 `skill_call.rs`；ask 規則命中後由 hook 回答 | `sa415_`、`sa346_`、`sa354_` |
| SA-415 × D-408 | `sendmessage` 的參數表與新加的輸入結構，欄位名稱相同 | `sa415_`、`d408_` |
| D-418 × D-382、SA-384、D-358 | 都改安裝與更新流程，同時涉及 git 複製、`InstalledPlugin` 欄位、裸模式的代理 | `d418_`、`d382_`、`d385_`、`d266_`、`sa384_`、`d358_` |
| D-366 × SA-384 | SA-384 新增欄位 `mcp_notified`；D-366 的測試以 `..test_plugin()` 補齊，靠編譯檢查確認 | `d366_`、`d263_`、`sa384_`、cli `--lib` |
| D-375 × SA-050、D-230、D-414 | 都改設定檔的讀寫：原地寫入、受限模式禁寫、寫入位置、managed 快照 | `d375_`、`sa050_`、`d230_`、`d414_`、config `--lib` |
| SA-203 × D-346 | plan 檔案豁免與 `ExitPlanMode` 的核准流程 | `sa203_`、`d314_`、`d135_`、`sa346_` |
| D-372 × SA-384 | 都改 `cli/src/tools.rs`；safe mode 保留 `Skill`，但不可載入外掛的 MCP | `d174_`、`d103_`、`sa384_` |
| SA-416 × SA-420 PR 1、PR 1b | 都改送出與重試 | mcp 全部、`sa416_`、`sa420_`、`sa359_` |
| D-390 × D-411 | 都改 `chat_completions/client.rs`；封鎖錯誤要維持原本的分類 | `d390_`、`d411_`、`d216_`、model `--lib` |
| SA-396 × SA-116 | 都改 `input_queue.rs` | `sa396_`、`sa116_`、`sa201_`、`d236_` |
| SA-369 × SA-415 × D-414 | 都改 `doctor` 的輸出 | `doctor`、`sa369_`、`sa415_`、`d414_` |

其他新分支的測試沒有使用 D-390 移除的 `error_during_execution`，也沒有依賴 D-418 的 `install` 命令。

**合入後會失效的既有測試：**

| 分支 | 結果 |
|---|---|
| SA-437 | 讀過其他開啟讀取封鎖的測試（`d172_`、`d148_`、`sa172_`、`sa314_`、`sa329_`）：沒有找到會失效的。`d172_` 是唯一以 Bash 讀外部檔案的，預期仍是拒絕。放行腳本沒有跑它們，請加跑 `d172_`、`sa172_` |
| D-428 | 前提失效的是 `memory/tests.rs` 的兩個假 worktree，`41742db48` 已改成合法結構。`d250_`、`d235_` 用到 `--separate-git-dir` 與 bare repo，但不檢查記憶 |
| SA-170 | 沒有找到要求互動模式最後一行是特定內容的測試。`req285_ac14_` 比的是終端控制碼，不受多印兩行影響 |
| D-422 | 沒有找到失效的；`d114_` 檢查未受信任資料夾的 git 行為，必須重跑（腳本已有） |
| D-405 C2 | C1 的「帶 `if` 的 hook 不能核准」被 C2 取代，C2 已更新同一組測試 |
| D-420、D-150 | 沒有找到 |
| D-429、D-426 | 沒有找到。`settings_are_protected_in_every_writable_root` 對兩個狀態目錄的檢查在合併後仍成立 |
| D-432 | `d152_` 的 fresh 案例前提失效，`eaf3cfcee` 已改；其他 worktree 測試的 HEAD 都在主分支，不受影響 |
| D-188 | 讀 hook 輸出檔的測試不能再假設回合結束時 hook 已跑完。`d188_`、`d217_`、`d218_` 已改。讀過 `sa348_interrupt`（使用 `-p`，仍等 hook 結束）與 `sa347_compact_interactive`（會等標記檔出現），前提都還成立；兩者不在放行腳本內，由 PR 的 CI 涵蓋 |
| SA-187 | 只有 `sa187_` 使用提問工具，放行腳本已有 |
| SA-304 B1、SA-370 第 1 張 | 只新增元件，沒有接到任何命令 |

### A.4 掃描時看到的問題

1. **D-120（#1131）：**
   - `attach.rs` 以 `if !std::env::current_dir().is_ok()` 包住終端機檢查，所以只有目前資料夾不存在時才會檢查；一般情況下沒有終端機也會繼續連線。
   - CI 的 `build-test`、`lint`、`windows-build` 都失敗（第四輪查詢時）。
   - 在模擬結果中有 3 項 `module_lint` 違規：`agent.rs` 802 行（上限 800）、`default.rs::run` 220 行（基準 215）、`background/ipc.rs` 檔內測試 33 行（上限 30）。
2. **safe mode 仍會送出 `skills.paths` 的技能內文**（讀碼，沒有實測）。`resolve_skill` 不看 safe mode。這是 main 的既有行為，D-413 與 D-372 都沒有處理，但不符合 FR-051-10「自訂技能視為不存在」。建議另立缺陷，不擋這兩張 PR。
3. **D-414 的 `admin_default_models` 比 D-415 的裁決寬**（讀碼）：managed 的 `model.name` 與 `env.OMMD_MODEL` 同時存在時兩者都放行，而且用使用者的別名變數展開。只影響清單為空的情況。D-415 要移除這個欄位，改用 `default_model()`，不可兩套並存。

4. SA-437 蓋掉關鍵刪除警告文字的問題，lead 已要求改為兩個原因都列出。SA-437 改完後要重新比對。
5. **D-428 的使用說明有一處不準。** 用 `--separate-git-dir` 建立的 repo 本身沒有 `commondir`，原本就以自己的資料夾為鍵，行為不變；改變的只有它的 linked worktree。

### A.5 尚未納入的工作

D-431、D-434、D-439（兩段）還沒有可比對的產品 commit。D-439 第 1 段從 D-375 疊加，要排在 D-375 之後；第 2 段的位置見 `/home/ubuntu/Workspace/oh-my-moda/handoff/SANDBOX-remask-lead.md`。

**#1167、#1168、#1171 的 `lint` 失敗與 PR 內容無關：** 三張都停在 shellcheck 步驟。原因是我提交的 `docs/architecture/SANDBOX-RENAME/proto/socket.sh` 沒有 shebang，`bda7c91b1` 已修正。修正同步到遠端 main 後，重跑這三張的 `lint`。

### A.6 限度

- 衝突以掃描當時的分支 HEAD 為準。D-414、D-422、SA-437 還會再改，合併前要再比對一次。
- 模擬遇到衝突時帶著衝突標記繼續，之後的步驟是近似結果；行數檢查也是。
- A.3 與「會失效的既有測試」由讀碼得出，不保證找到全部。每組合完後，仍要看 main 的 CI 測試結果，再合下一組。
- 第 0～3 節提到的 SA-258、SA-063、SA-427、SA-304、SA-366（`-swe-20262787`）與 D-120 其他批次不在這次範圍，沒有重新比對。

---

# 前三輪紀錄

第 0 節為第三輪（main `c62c30036`），與第 1～4 節不同時以第 0 節為準。 第 1～4 節的基準為第一輪 main `8b049d5aa`、第二輪 main `e94d3d10d`。

**方法與限度：** 以 `git merge-tree` 做兩兩比對，再依建議順序模擬逐一合併（只寫暫存物件庫，沒有動任何 worktree）。沒有編譯，也沒有跑測試。模擬遇到衝突時帶著衝突標記繼續，所以衝突之後的步驟是近似結果。第一輪的合併樹跑過 `module_lint.py`，結果 `MODULE-LINT OK 1724`；`default.rs::run` 為 211 行（基準 215），`interactive_loop` 為 196 行（基準 197）。

## 0. 第三輪更新：加入新工作

方法與前兩輪相同。第二輪之後，main 只多了一項產品改動（SA-346，#1122）；第 0 組的工具 PR 也都已合入。

### 0.1 順序

| 組 | 分支 | 限制 |
|---|---|---|
| **1a 安全，新增** | D-401（含 D-402）、D-405 C1、D-406、D-409 | 四者彼此只有 `tests/it/main.rs` 的相鄰行衝突，誰先通過測試誰先合 |
| 1b 安全，原有 | D-387、D-383、D-375、SA-203、D-382 | 與 1a 沒有其他文字衝突，不必等 1a |
| 2 權限判定 | SA-416、SA-415、D-346 | 排在 D-405、D-406 之後；D-346 要補測試（0.3） |
| 2 之後 | **D-405 C2** | 分支疊在 C1 上，C1 合入後才開 PR |
| 3～5 | 照第 1 節；SA-346 已合入 | SA-384、D-358 現在就與 main 有衝突，可以先解 |
| 5 之前 | **SA-304 批 0** | 要搬動 `interactive.rs`，SA-384、SA-396、SA-366 也都改這個檔。**等 SA-384 與 SA-396 合入後再開始**，否則三個分支都要重解 |
| 6 ChatGPT | SA-366（#1097）→ **SA-258 PR-A** → SA-366（`-swe-20262787`） | SA-258 維持 lead 已定的順序 |
| 隨時 | **SA-369 PR-A** | 與其他新分支沒有文字衝突 |
| 隨時 | **D-120 批 2～5** | 新檔為主；彼此會在 `background/mod.rs` 的 `mod` 清單與 `Cargo.toml` 相鄰行衝突，兩行都留 |

SA-304 批 0 若已有人開始，改為先合入，再由 SA-384、SA-396 解衝突；兩種都可行，只是不要同時進行。

### 0.2 新的文字衝突

| 後合者 | 對象 | 檔案 | 解法 |
|---|---|---|---|
| SA-384 | main（SA-346） | `hooks/src/lib.rs` | 匯出清單取聯集：`create_data_dir` 與 `SessionEndInput` 都保留 |
| D-358 | main | `docs/usage.md` | 兩邊的文字都保留 |
| SA-258 | SA-366（#1097） | `cli/src/commands/auth/login.rs` 開頭的 `use` | 保留 #1097 的 `CHATGPT`、`PROVIDERS`、`Finished`；刪掉 `DeviceCodeFlowHandler`。`Settings` 是否仍使用以編譯檢查為準 |
| SA-258 | SA-366（#1097） | `docs/usage.md` | 保留 ChatGPT 帳號登入一節，並採用 SA-258 對裝置碼登入的刪改 |

第 2 節的其他衝突在這次模擬中仍然存在，解法不變。

### 0.3 沒有文字衝突但要重跑

| 組合 | 原因 | 後合者要有的篩選字 |
|---|---|---|
| D-405 × D-346 | 都改 `hooks/src/hook/permission_request.rs`。D-346 讓更多模式執行 hook，帶 `if` 的 hook 仍不可核准 | `d405_`、`sa346_` |
| D-405 × D-406 | 同一個 hook 可能同時帶 `if` 並回 `defer`；C1 只取消核准，`defer` 仍應拒絕 | `d405_`、`d406_` |
| D-406 × D-346、SA-416 | `PreToolUse` 的決策處理與標記工具 | `d406_`、`sa416_`、`sa346_` |
| D-409 × SA-258、SA-366（`-swe-20262787`） | 都改 `config/src/settings.rs` | `d409_`、`sa258_` 或 `sa366_`、config `--lib` |
| SA-258 × D-375 | 都改 `auth/store.rs`、`credentials.rs` | `d375_`、`sa258_` |
| SA-258 × SA-050 | `args.rs`、`proxy_check.rs`、config 的 `lib.rs` | `sa258_`、`sa050_`、`d245_` |
| SA-369 × SA-050、SA-220、D-358 | `args.rs`、`dispatch.rs`、`proxy_check.rs` | `sa369_`、`d245_` |
| D-120 批 5 × D-401 | 都屬 `purge` | `d401_`、`d402_`、`d120_` |

### 0.4 審查時看到的兩點

1. **D-406 的 `PermissionsSettings::remote` 沒有 `#[serde(skip)]`**，相鄰的 `headless`、`prompt_tool` 都有。設定檔因此可以寫 `permissions.remote`。目前寫 `true` 只會更嚴格，但它不該成為公開的鍵，請補上。
2. **`Cargo.lock` 被 `oh-my-moda/.gitignore` 忽略，沒有進版控。** D-120 批 3 的派工單要求「版本鎖定在 `Cargo.lock`」，無法照做；該批請改在 `Cargo.toml` 寫 `=0.25.1`。執行檔專案通常應提交 `Cargo.lock`，否則每次建置的間接相依可能不同；是否改變由 lead 決定。

### 0.5 限度

- D-409 模擬時還沒有 commit，重疊依工作目錄中已修改的檔案判斷。SA-304 批 0 與 D-120 批 2～5 也還沒有程式，依設計的檔案清單判斷。
- 部分分支的 HEAD 會因放行腳本併入 main 而改變，不影響上述衝突。
- 沒有編譯，也沒有跑測試。

## 1. 建議順序

同一組內可以同時測試；組內的合入先後只在「限制」欄有寫時才需要遵守。

| 組 | 分支 | 限制 |
|---|---|---|
| 0 工具 | #1123（降低 Actions API 用量）、#1113（合併前編譯檢查）先合；#1125、#1124、#1120、#1111、#1110 隨時 | 與產品分支沒有衝突 |
| 1 安全 | D-387、D-383、D-375、SA-203、D-382（含 D-385） | 彼此只有 `tests/it/main.rs` 的相鄰行衝突。D-387 先於第 2 組 |
| 2 權限判定 | SA-416、SA-415、D-346 | 沒有文字衝突，先通過測試的先合；後合的要加跑前面的篩選字（第 3 節） |
| 3 外掛與啟動 | D-366 → SA-384；D-358；最後 SA-050（`-swe-20262795`） | SA-050 與 D-382、D-358、SA-384 都有衝突，放最後只需解一次 |
| 4 接在第 3 組後 | SA-063、D-340、SA-346（#1122） | 都與 SA-384 有衝突 |
| 4 | SA-220 | 與 D-358 有衝突 |
| 5 互動層 | SA-396 → SA-357 → SA-420 PR 5a | SA-396 與目前 main 已有兩處衝突，可以先解 |
| 6 ChatGPT | SA-366（#1097）→ SA-366（`-swe-20262787`） | 後者疊在前者上；也排在 SA-116（#1108）與 D-390 之後 |
| 隨時 | D-275、D-331（#1126）、D-232、SA-116（#1108）、SA-420 PR 1、SA-427、D-390 | 沒有前置。SA-427 與 SA-415 在 `docs/usage.md` 衝突，後合者解 |

**D-346 不必等 SA-384。** 先前裁決把 D-346 排在 SA-384 之後；兩者沒有文字衝突，掃描也沒有找到共同修改的函式。

**不單獨合入：**

- `SA-050-swe-20262787`：commit 已全部在 `SA-050-swe-20262795`。
- `SA-366-swe-20262775`：commit 已全部在 `SA-366-swe-20262787`。
- `SA-053-swe-20262775`：已在 main。
- `D-312-swe-20262607`：落後 main 兩千七百多個 commit，模擬時 4 個檔有衝突。建議以目前的 main 重做。

**掃描時還沒有 commit：** D-372。它與 SA-384 都改 `cli/src/tools.rs`（不同函式），commit 後要再比對一次。

## 2. 文字衝突與解法

`tests/it/main.rs` 的衝突都是兩邊各加一行 `mod`，兩行都保留並依字母序排列，下表不列。

| 後合者 | 對象 | 檔案 | 解法 |
|---|---|---|---|
| SA-384 | D-366 | `cli/src/commands/plugin/state.rs` | 採 D-366：刪掉 `apply_plugin_redirects` 中建立新 `InstalledPlugin` 的分支。SA-384 在該分支加的 `mcp_notified: None` 一起刪 |
| SA-050 | D-382 | `agent/src/repo_git.rs` `command_at` | 條件用 SA-050 的（受限時走限制路徑），分支內容用 D-382 的（`ALWAYS` 與 `disable_config_hooks`）。兩條路徑都要停用 hook |
| SA-050 | D-358 | `cli/src/setup.rs` | 條件合併為 `blocked \|\| args.strict_mcp_config \|\| args.bare \|\| restricted::active()` |
| SA-050 | D-358 | `background/daemon.rs`、`background/trust.rs` | `keep_bare` 與 `keep_restricted` 的函式和呼叫都保留 |
| SA-050 | SA-384 | `cli/src/commands/plugin/hook_notice.rs` `mark_notified` | 簽章用 SA-384 的 `(names, field)`，第一行保留 SA-050 的 `restricted::check_write()` |
| D-340 | SA-384 | `cli/tests/it/d179_broken_settings_mcp.rs` | 保留 SA-384 新增的對照段落；D-340 的 `session` 多一個參數，該段兩個呼叫都要補第三個參數，否則編譯失敗 |
| SA-346 | SA-384 | `hooks/src/lib.rs` | 匯出清單取聯集：`create_data_dir` 與 `SessionEndInput` 都保留 |
| SA-220 | D-358 | `cli/src/commands/session/mod.rs` | SA-220 移除舊實作；D-358 在該段加的 `args.bare` 要確認新路徑仍會傳到 |
| SA-396 | 目前的 main | `cli/src/interactive/queued.rs` `submit` | 採 SA-396 的 `Unit` 版本，並保留 main `e1089c6d8` 的行為：整行模式留不住輸入時改印原文，通知只印一次 |
| SA-366（`-swe-20262787`） | D-390 | `model/src/chat_completions/client.rs` | 保留 SA-366 的憑證結構，錯誤改用 D-390 的 `ResponseError` |
| SA-366（`-swe-20262787`） | SA-116 | `cli/src/interactive/status_view.rs` | SA-116 移除了 `collect`；SA-366 的方案與帳號列移到新結構 |
| SA-366（`-swe-20262787`） | SA-366（#1097） | `agent/src/auth/chatgpt/test_server.rs`、筆記 | 同一任務的兩個版本，由原 swe 解 |
| SA-050、SA-063、SA-396、SA-427 | 先合入者 | `docs/usage.md` | 兩邊的文字都保留 |

## 3. 沒有文字衝突但必須重跑的組合

放行腳本會先併入 main 再測試，所以後合的分支測到的就是組合結果，前提是腳本含有對方的篩選字。下表是**後合者的腳本要補的篩選字**；「已有」是目前 `run.sh` 已列的。沒有註明 crate 的都在 `oh-my-moda-cli`。

| 組合 | 原因 | 要跑的篩選字 |
|---|---|---|
| D-387 × D-346 | 都改 `agent/src/loop_/permission_request.rs`。D-387 規定 `auto` 不得核准關鍵刪除，D-346 新增 hook 可以回答的情況 | D-346 補 `d387_`、`d183_`、`sa355_`（已有 `sa346_`、agent `--lib`） |
| SA-416 × D-387 × D-346 | SA-416 的標記工具必須由人核准；D-346 讓 `dontAsk` 與 `auto` 也執行 hook，hook 不得核准標記工具 | 後合者要有 `sa416_`、`sa346_`、`d387_` |
| SA-415 × D-346 | 都改 `agent/src/loop_/skill_call.rs` 的 `skill_permission` | 後合者要有 `sa415_`、`sa354_`、`sa346_` |
| D-375 × SA-050 | 都改 `save_registry`、`mark_notified`、`local_rules::add_allows`。模擬結果中 `check_write()` 在寫入之前，順序正確 | SA-050 補 `d375_` |
| D-375、D-366 × SA-384 | 登錄檔的寫入方式與欄位 | SA-384 補 `d375_`、`d366_` |
| D-382、D-358、SA-384 × SA-050 | 第 2 節的手動解衝突 | SA-050 補 `d382_`、`d385_`、`d358_`、`d359_`、`sa384_`、`sa348_`（已有 `d114_`、`d179_`、`d266_`） |
| D-366 × D-358 | 都改 `plugin/mod.rs` 的 `run` | 後合者要有 `d366_`、`d358_` |
| SA-384 × SA-346 | 都改 `default.rs::run` 與 `interactive_loop`；SA-346 把切換會話的函式改為 async | SA-346 補 `sa384_` |
| SA-396 × SA-346、SA-384 | 都改 `interactive_loop` | 後合者要有 `sa396_`、`sa346_`、`sa384_` |
| SA-427 × SA-415 | 都改 `agent/src/tool/agent.rs` | 後合者要有 `sa427_`、`sa415_` |
| SA-427 × D-390 | 都改 `agent/src/api_error.rs`，兩者各自判斷什麼是 API 錯誤 | 後合者要有 `sa427_`、`d390_`、`d216_`、`sa012_` |
| SA-416 × SA-420 PR 1 | 都改 MCP 的送出與取消 | 後合者要有 `oh-my-moda-mcp` 全部、`sa416_`、`sa420_` |
| D-358 × SA-220 | 裸模式傳到背景會話 | SA-220 補 `d358_` |
| D-375、D-366、SA-050 × SA-063 | 移除外掛時寫登錄檔 | SA-063 補 `d375_`、`d366_`、`sa050_` |
| D-390、SA-116 × SA-366（`-swe-20262787`） | 第 2 節的手動解衝突 | 要有 `sa366_`、`d390_`、`sa116_`、model `--lib` |

## 4. 減少重跑

**4.1 main 只多文件時不要重測。** 放行腳本在 main 有任何新 commit 時就併入，HEAD 因此改變；通過紀錄綁定 HEAD，全部測試重來。D-346 的紀錄已出現兩個不同的 HEAD。盤點時，15 個分支落後 3～163 個 commit，其中改到程式的是 0 個。

建議把腳本的併入條件改成「main 有新的測試輸入」：

```bash
INPUTS=(oh-my-moda docs/usage.md)
B=$(git merge-base main HEAD)
if git diff --quiet "$B" main -- "${INPUTS[@]}"; then
  echo "main 只多了文件，不併入"
else
  git merge -q --no-edit main > "$D/merge.log" 2>&1 || { git merge --abort; stop "併入 main 有衝突"; }
fi
```

- `docs/usage.md` 要列入，因為 `cli/tests/it/d330_providers.rs:36` 會讀它。
- `oh-my-moda/` 內也有需求文件與驗收腳本。要再減少重跑，可縮小為 `oh-my-moda/crates`、`oh-my-moda/Cargo.toml`、`oh-my-moda/Cargo.lock`、`oh-my-moda/.cargo`；上面「0 個」就是用這個範圍算的。
- 只有 `docs/usage.md` 改變時，只需重跑 `d330_`。

**4.2 `tests/it/main.rs` 自動取聯集。** 在 repo 根目錄加 `.gitattributes`：

```
oh-my-moda/crates/*/tests/it/main.rs merge=union
```

放行腳本在本機併入 main 時就不會因相鄰的 `mod` 行停下。已在暫存 repo 以兩個分支各加一行試過，兩行都保留。限度：GitHub 網頁端的合併是否採用這個設定沒有驗證；有人刪除或改名 `mod` 行時，聯集會把舊行留下，由編譯檢查發現。
