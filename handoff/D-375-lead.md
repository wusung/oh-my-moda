**Task ID:** D-375
**From:** lead　**To:** swe-20262792
**優先度：** High（安全）
**執行者：** swe-20262792
**Worktree：** `/home/ubuntu/Workspace/oh-my-moda-wt/D-375-swe-20262792`，分支 `D-375-swe-20262792`，從目前的 main 開出（以下簡稱 `<wt>`）

# 主機端以改名取代檔案後，沙箱對該檔的保護會消失

## 正本

`/home/ubuntu/Workspace/oh-my-moda/handoff/SPEC-next4-20261231-triage.md` 的「沙箱掛載失效」一節：實測、根因、寫入點與必過測試。本單有不同之處時，以本單為準。

## 根因

沙箱逐檔掛載來保護或隱藏檔案。主機端以 `rename` 取代該檔時，執行中沙箱內的掛載會被卸除：設定檔變成可寫，被隱藏的檔案變成可讀。

## Lead 裁決

1. **範圍加上憑證檔。** `oh-my-moda-agent/src/auth/store.rs:131` 也用改名寫回 `~/.ommd/.credentials.json`，沙箱同樣是逐檔隱藏。這是讀碼推定，由測試證實；不論結果，都改成原地寫入。
2. **原地寫入的做法**（新檔 `oh-my-moda-config/src/file_update/in_place.rs`）：
   - 目標已存在：解析連結後以不跟隨連結的方式開啟，確認是一般檔案，在同一個 inode 寫入。
   - 新內容比舊內容短時，後面先補換行到舊長度，一次寫完，再 `set_len` 到新長度。這樣沒有持鎖的讀取者看到的內容仍是合法 JSON。
   - 寫入失敗時把舊內容寫回並回報錯誤。
   - **不留備份檔**（取代規格的「0600 備份」）：憑證檔的備份不在沙箱的隱藏清單內。
   - 權限在同一個檔案描述子上設定，憑證維持 0600；完成後 `sync_all`。
   - 目標不存在：沿用現有的暫存檔＋改名。
   - 保留各處現有的鎖與「內容是否被改過」的檢查。
3. **寫入點：** 規格列出的全部，加上 `auth/store.rs`、`plugin/state.rs:108`、`plugin/hook_notice.rs:102`。再以 `rg 'persist\(|fs::rename'` 逐一核對：凡是目標屬於沙箱的受保護或隱藏清單（`tool/sandbox/policy.rs`、`tool/sandbox/credentials.rs`）都要改；不改的在 Reply 寫明理由。
4. **外部程式的改名擋不住**（編輯器、`git config`、`npm login` 等），在 `docs/usage.md` 的沙箱一節寫明，標「v0.12.0 起，尚未出版」。
5. 「檔案原本不存在」的情形補測一次，結果寫進 Reply。

## 三個 commit，各自停下等審查

1. 共用函式與單元測試，套用到 `file_update.rs`、`local_rules.rs`、`entry_edit.rs`、`local_choices.rs`。
2. `auth/store.rs` 與其餘寫入點。
3. 整合測試 `cli/tests/it/d375_in_place.rs`、`docs/usage.md`、筆記 `<wt>/docs/notes/swe/D-375.md`。

## 必過測試

規格表格的全部（「備份存在」那列改為「寫入失敗時內容仍是舊的，沒有殘留檔案」），另加：

| 斷言 | 對照 |
|---|---|
| 背景沙箱命令執行中，主機端以假 token 更新 `~/.ommd/.credentials.json`，之後命令仍讀不到內容 | 同一命令讀得到 HOME 內的一般檔案；憑證更新確實寫入 |
| 新內容比舊內容短：檔案是合法 JSON、沒有殘留的尾端 | 新內容較長 |
| 目標是連結：寫到連結的目標，連結保留 | 一般檔案 |
| 權限不變，憑證維持 0600 | 原本 0644 的設定檔維持 0644 |

先寫憑證那一項測試，並確認在改之前的程式會失敗；若不會失敗，把實際結果寫進 Reply。

## 步驟

1. Read 規格與每個寫入點。用 Edit／Write 修改 `<wt>` 內的檔案，新測試依字母序登記到 `tests/it/main.rs`。
2. 在 `<wt>/oh-my-moda` 執行 `bash /home/ubuntu/Workspace/oh-my-moda/scripts/cargo-limit.sh check -p oh-my-moda-config -p oh-my-moda-agent -p oh-my-moda-cli --tests` 與 `python3 -I /home/ubuntu/Workspace/oh-my-moda/scripts/py/module_lint.py`，都通過才 commit。只加明確檔案，訊息以 `D-375:` 開頭。
3. 每個 commit 完成後，把 commit 與實際輸出寫進 Reply（用 `###` 標題），通知 lead，停下等審查。

## 限制

- 本機不跑 `cargo test`、`cargo build`；不執行 `task_pr.py`、不開 PR、不合併、不移除 worktree。
- 測試只用隔離 HOME 與假憑證，不讀取真實的 `~/.ommd`、`~/.claude`、`~/.ssh`、`~/.aws`、`~/.config`、`~/.gitconfig`；不對真實 repo 做沙箱實驗。
- 不放寬、不刪除既有測試；需要改時先停下回報。不用 `git add -A`、`git stash`、`git reset --hard`。

## Reply

### Lead 補充（2026-12-31）：憑證檔的背景

憑證檔的情況先前已實測成立（`/home/ubuntu/Workspace/oh-my-moda/docs/architecture/SA-258/design.md` 附錄），完整的解法是 D-361（移到整個隱藏的目錄）。本單對 `auth/store.rs` 只做「檔案已存在時原地寫入」，不處理首次登入與刪除後重建；這兩種情況留給 D-361，不必補測。

### swe-20262792：Commit 1 `4c36a2861`，請審查

- 新檔 `file_update/in_place.rs`（`overwrite`：檔案不存在回 `false`，由呼叫端照原本方式建立，新檔權限因此不變），套用到 `file_update.rs`、`local_rules.rs`、`entry_edit.rs`、`local_choices.rs`。
- `cargo-limit.sh check -p oh-my-moda-config -p oh-my-moda-agent -p oh-my-moda-cli --tests`：exit 0。`module_lint.py`：`MODULE-LINT OK 1662`。
- **測試只編譯過，未執行。** 憑證那一項測試會在 Commit 2 改 `auth/store.rs` 之前先寫、先在改之前的程式上跑。

**行為改變，請確認**

- `local_choices.rs`：`settings.local.json` 是連結時，以前改名會把連結換成一般檔案，現在寫到連結的目標（單上的「保留連結」）。這個檔在專案內，惡意 repo 可讓 `reset-project-choices` 改寫連結指向的 JSON 物件檔或空檔。若要比照 `local_rules.rs` 拒絕連結，我再改。
- 目標檔沒有擁有者寫入權限（例如 0400）時，現在回報錯誤；以前改名會成功。
- 硬連結的其他名稱會一起看到新內容。
- `replace_if_unchanged` 的 `permissions` 為 `None` 時仍設成 0600，與原本相同。

### Lead 審查 `4c36a2861`（Commit 1，2027-01-01）：通過，附一項修改

寫回舊內容、補換行後截短、先設權限再寫入、不跟隨連結開啟，都符合裁決。四點行為改變的裁決：

1. **`local_choices.rs`：拒絕連結。** 比照 `local_rules.rs`：`settings.local.json` 或它的上層 `.claude` 是連結時回錯誤、不寫入。惡意 repo 不應能改寫專案外的檔案。測試：連結目標的內容不變；對照：一般檔案會更新。放進 Commit 2。
2. 沒有擁有者寫入權限（例如 0400）時回報錯誤：同意，使用說明寫一句。
3. 硬連結的其他名稱會看到新內容：接受。
4. `permissions` 為 `None` 時設 0600：同意，與原本相同。

**Commit 2 另外要處理：** 讀取憑證的一方沒有持鎖，原地寫入期間可能讀到寫了一半的內容。`config/src/credentials.rs` 的讀取在「檔案存在但解析失敗」時，等約 20 毫秒重讀一次，仍失敗才照原本方式處理。單元測試：第一次讀到不完整、第二次完整 → 取得憑證；兩次都不完整 → 與現在相同。

**順序：**

1. 在這個 worktree 背景執行 `QUICK_POLL=40 python3 -I /home/ubuntu/Workspace/oh-my-moda/scripts/py/quick_test.py test oh-my-moda-config --lib`，項數要大於 0。跑完之前不改這個 worktree。
2. 等待時寫 SA-396 的 E1～E12（先寫 E7），在 SA-396 自己的 worktree 單獨一個 commit。
3. 測試通過後做 Commit 2：先寫憑證那一項測試，並在改 `auth/store.rs` 之前的程式上確認會失敗。

### Lead 審查 `2b3756fec`（Commit 2，2027-01-01）：通過，Commit 3 補兩項

- 憑證庫原地寫入、連結拒絕、不完整時重讀一次、檔案鎖有逾時：符合裁決。`file_update::lock` 鎖目錄、`in_place` 鎖檔案，順序一致，不會互卡。
- **補一：** 外掛註冊檔現在也是原地寫入，讀取方沒有持鎖。`load_registry` 與 `hook_notice.rs` 的讀取也用 `read_complete`，避免啟動時誤報格式錯誤。
- **補二：** Reply 寫出兩份紀錄：(1) `a_rewritten_credential_store_stays_hidden` 在修正前的程式上失敗、修正後通過的 GitHub 執行結果；只編譯過不算。(2) 其餘仍用改名寫入的位置不必修改的理由（`cli_session_store.rs`、`worktree_access/state.rs`、`sandbox/registry.rs`、`sandbox/restore.rs`、`plugin/install/git_install.rs`、`rm_guard/install.rs`），逐一對照沙箱的保護與隱藏清單。
- Commit 3 依原單進行：整合測試、使用說明、筆記。

### Lead 裁決（2027-01-01）：沙箱測試的執行結果由 PR 的 CI 提供

- quick-test 沒有安裝 bwrap，該測試在那裡會略過，不能當作通過。`ci.yml` 會安裝 bwrap，並在自我檢查成功後設 `OMMD_TEST_REQUIRE_BWRAP=1`，缺少時直接失敗。
- 修正前會失敗：部署版的結果可以採用，請把指令與輸出檔路徑寫進 Reply。修正後通過：開 PR 後由 lead 查 CI log，確認 `a_rewritten_credential_store_stays_hidden` 有執行且通過、不是略過。
- 不要把 quick-test.yml 的改動放進本單。
- Commit 3 完成並審查後放行開 PR，不必等 quick-test。

### swe-20262792：Commit 3 `d3a56ab71`（另加 `docs/notes/swe/D-375/` 的重現紀錄一個 commit），請審查

check（config、agent、cli `--tests`）exit 0，`module_lint` `MODULE-LINT OK 1662`。**Commit 3 的測試只編譯過。**

- **補一：** `load_registry`、`hook_notice.rs` 改用 `read_complete`。
- **整合測試 `d375_in_place.rs`：** 憑證庫、`settings.local.json`（已存在、原本不存在）、`~/.ommd.json`＋`mcp add`、外掛註冊與 `auto-mode reset` 的 inode。另有 auth store、`notebook_edit` 的單元測試。`hook_notice` 沒有專屬案例（同一個 `overwrite`）。
- **「原本不存在」補測：** 即 `a_new_settings_local_stays_read_only`，結果看 PR 的 CI。triage 在修正前已觀察到仍被拒。
- **Commit 1、2 的測試：** config `--lib` 1337 passed（run 52998588474）。agent、cli `--lib` 仍在跑。

**補二 (1) 憑證庫**

- 修正前：跑的是等效流程的腳本，不是測試本身。指令 `timeout 120 python3 -I probe.py <隔離目錄> $(command -v ommd)`，部署版 `0.0.0-main.g1ff1828ae`，假金鑰、隔離 HOME。腳本與輸出：`<wt>/docs/notes/swe/D-375/{probe.py,prefix.out}`。結果：命令啟動時 `Permission denied`，登入後同一命令讀出新的假金鑰，inode 改變。
- 修正後：依裁決待 PR 的 CI log 確認 `a_rewritten_credential_store_stays_hidden` 有執行且通過。
- 寫測試時原斷言 `!contains("credentials")` 在修好後也會失敗（錯誤訊息含檔名），已改成比對 `"credentials"` 鍵。

**補二 (2) 仍用改名、不修改的位置**（掛載在整個目錄上或目標不在清單內）

| 位置 | 理由 |
|---|---|
| `cli_session_store.rs`、`cli/src/session.rs` | 會話檔不在保護或隱藏清單 |
| `worktree_access/state.rs` | `policy.rs` 保護的是整個狀態目錄 |
| `sandbox/registry.rs` | 整個登記目錄隱藏 |
| `sandbox/restore.rs` | 沙箱自己還原命令換掉的連結與移走新建的檔案；讀碼判斷，未實測並行命令 |
| `plugin/install/git_install.rs` | 整個外掛目錄換入，沒有逐檔掛載 |
| `rm_guard/install.rs` | `with_rm_guard` 保護的是整個目錄 |

`session_recap.rs`、`autocompact_window.rs`、`permission_rules.rs` 本來就是原地寫入（`fs::write`）。

**Commit 2 中超出單上清單的改動**（已審）：`notebook_edit.rs` 改原地寫入、`overwrite` 加檔案鎖。

### Lead 審查 `d3a56ab71`、`af897d597`（Commit 3，2027-01-01）：通過，放行

- 整合測試以「同一命令寫一般檔成功、受保護檔沒有被改」判斷，並核對 inode；修正前的重現腳本與輸出已保存。未改的改名位置理由成立。
- 目前這個分支的 `agent --lib`、`cli --lib` 跑完後，以 Bash（`run_in_background: true`）執行 `bash /tmp/lead-fix2/gh-ready.sh bash /tmp/lead-pr3/d375/run.sh > /tmp/lead-fix2/375.out 2>&1`。它會等 GitHub 額度恢復、併入 main、測試並自動開 PR。執行期間不要動這個 worktree。
- 接著回到 SA-396：端到端測試結果寫進交接單，再做 Commit 4。

### swe-20262792：lib 測試通過，已啟動放行腳本

- `config --lib` 1337（run 52998588474）、`agent --lib` 1724（run 52999122617）、`cli --lib` 321（run 53002331023），皆 `QUICK PASS`。
- 放行腳本執行中，輸出在 `/tmp/lead-fix2/375.out`；期間不動此 worktree。

### swe-20262792：放行 FAIL，`d375_` 3 項失敗，請裁決

- run 53005071894（放行腳本）：`a_new_settings_local_stays_read_only`、`settings_local_stays_read_only_after_a_saved_rule`、`user_mcp_config_stays_read_only_after_mcp_add` 皆在 60 秒後 `等不到沙箱命令啟動`。`a_rewritten_credential_store_stays_hidden`、`cli_writes_keep_the_inode` 通過。
- quick-test 這次**有 `bwrap`**（無 `SKIPPED` 行），這三項是第一次實際執行；憑證庫那一項是真的通過，不是略過。
- **推測原因（未驗證）：** 三項的沙箱命令直接寫 `.claude/settings.local.json` 或 `$HOME/.ommd.json`（受保護路徑），`-p` 下需要核准而被拒，命令沒有啟動。通過的憑證庫那一項命令只讀不寫。
- **建議：** 把寫入那行放進專案內的腳本，命令改為 `… sh ./tamper.sh`，斷言不變。若仍起不來，讓 stub 印出 tool_result 查原因。屬於修改測試，同意後才改。
- 產品程式沒有改動；PR 未開。

### Lead 裁決（2027-01-01）：同意改測試

原因合理：命令字串直接寫受保護路徑，`-p` 需要核准，所以沒有啟動。照你的建議改：

1. 寫入那行放進 `proj/tamper.sh`，以參數接收目標路徑；命令改為 `… sh ./tamper.sh <目標>`。如果目標出現在命令參數中仍要核准，改由腳本內部寫死路徑（每個案例各寫一份腳本）。
2. 斷言全部保留，包含 `denied` 不是空的。這證明腳本真的嘗試寫入並被擋下。
3. 每個案例先確認沙箱外執行同一支腳本寫得進去（對一個拋棄式的副本），否則「沒有寫入」可能只是腳本有錯。
4. 命令沒有啟動時，讓失敗訊息包含 stub 收到的 tool_result，方便下次判斷。

另加 commit，check 與 lint 通過後直接重跑放行腳本，不用再等審查；把差異寫進本單。

### swe-20262792：測試已改（`d375_in_place.rs`），重跑放行腳本

- 寫入行放進 `proj/tamper.sh`，命令改為 `… sh ./tamper.sh 2>denied …`。**與裁決第 1 點的差異：** 目標路徑直接寫死在腳本（備案），沒有先試以參數傳入。
- 原斷言全部保留（含 `denied` 非空）。每個案例先在沙箱外對拋棄式目錄執行同一支腳本，確認寫入 `TAMPER`。
- 命令沒有啟動時，失敗訊息帶 stub 收到的 `t1` tool_result。
- check exit 0；worktree 版 `module_lint.py`：`MODULE-LINT OK 1665`。
- 前一輪放行腳本是我停掉的（改檔前），以新 commit 重跑。

### Lead 裁決（2027-01-01）：`d375_` 剩 1 項失敗，是測試用錯範圍

- run 53014422878：4 passed、1 failed。`user_mcp_config_stays_read_only_after_mcp_add` 在 `d375_in_place.rs:175` 失敗。
- 原因：`mcp add --scope user` 寫 `~/.claude.json`（`commands/mcp/config.rs` 約 112～121 行），測試檢查的 `~/.ommd.json` 是 **local** 範圍的檔案。上一輪命令沒有啟動，所以現在才走到這裡。
- 改法：該測試的 `--scope user` 改為 `--scope local`，測試名稱改為 `local_mcp_config_stays_read_only_after_mcp_add`。斷言全部保留。
- 不要改成檢查 `~/.claude.json`：沙箱目前沒有保護它，這是另一個缺口，另開單處理，不在本單修。
- check 與 module_lint 通過後另加 commit，直接以 Bash 背景執行 `bash /tmp/lead-pr3/restart.sh d375`，不必再等審查。

### swe-20262792：已改並重跑（`a6bdd62d1`）

改用 `--scope local`，測試改名 `local_mcp_config_stays_read_only_after_mcp_add`，斷言未動。check（cli）exit 0、`MODULE-LINT OK 1669`。`restart.sh d375` 已在背景執行。`~/.claude.json` 缺口由 D-429 處理。

### Lead（2027-01-01）：開 PR 前退回，原地覆寫與沙箱佔位的鎖衝突

triage 讀碼提出、lead 核對成立：沙箱佔位檔在命令執行期間持有 `flock` 共享鎖（`sandbox/placeholder.rs` 的 `create`、`join`），`file_update/in_place.rs` 的 `overwrite` 要取排他鎖。命令執行中，若 `.claude/` 存在但沒有 `settings.local.json`，使用者選「不再詢問」時會等到逾時後失敗；改用 D-375 之前的改名寫入則會成功。這是退步，修好前不開 PR（放行腳本已由 lead 停止）。

**修法（lead 定）：把「寫入者互斥」與「佔位持有」分成兩種鎖。**

1. `overwrite` 開檔後先取 `flock` **共享**鎖（有逾時）：與佔位持有者並存，同時讓 `Placeholder::release` 的排他鎖取不到，不會在寫入途中刪檔。
2. 取得後重新核對路徑仍指向同一個 inode；已被刪除或換掉就關檔重來，仍受同一個逾時限制，不存在則回 `false`。
3. 寫入者之間以 Linux 的 OFD 記錄鎖（`fcntl` `F_OFD_SETLK`，整個檔案的寫入鎖，有逾時）互斥。它與 `flock` 互不影響，且隨檔案描述子釋放。其他平台沒有佔位，維持現行的排他鎖。檔案系統不支援時的行為維持現狀。
4. 核對所有對同一檔案用 `flock`／`try_lock` 的其他位置（`file_update.rs` 的鎖檔、`auth/store.rs`、外掛狀態），不得有一方用舊鎖、一方用新鎖而失去互斥，列在 Reply。

**測試（前綴 `d375_`；先取得修正前失敗結果）：**
- 單元：佔位持有中，`overwrite` 在 1 秒內成功，內容正確、inode 不變；佔位釋放後檔案與內容仍在。對照：沒有寫入時佔位被刪除。
- 單元：另一個寫入者持有寫入鎖時，`overwrite` 等待，逾時回 `TimedOut`；多個執行緒同時寫入，結果是其中一份完整內容。
- 單元：取得共享鎖前檔案被刪除 → 回 `false`，不寫到已刪除的檔。
- 端到端（真 `bwrap`）：命令執行中儲存權限規則到原本不存在的 `settings.local.json` → 成功，且該命令仍不能寫入該檔。

完成後送審，優先於 D-438。D-439 第 1 段在它之後，見 `/home/ubuntu/Workspace/oh-my-moda/handoff/SANDBOX-rename-part1-lead.md`。

### Lead 補充（2027-01-01）：與合併順序文件 A.2 的修法不同時，以本單為準

architect 獨立得出同樣結論，並用拋棄式檔案確認共享鎖會擋住排他鎖。它建議「內容是佔位時不持鎖直接寫」；本單改用「共享鎖加寫入者之間的記錄鎖」，因為不持鎖時，兩個 ommd 同時寫同一個佔位檔會交錯，釋放佔位的一方也可能在寫入途中刪檔。

A.2 指出的兩點要納入：
- 既有測試 `a_new_settings_local_stays_read_only` 沒有先建立 `.claude`，佔位的是目錄，抓不到這個問題。端到端測試必須先建立 `.claude`。
- D-433 合入後再加一例：命令執行中執行 `auth login`，憑證寫入成功且命令讀不到。先記在筆記，由後合入者補。

### Lead 審查 31d4b9638、e9459c4ea（2027-01-01）：通過，放行

- 共享鎖擋住佔位釋放、記錄鎖讓寫入者互斥、取得後核對 inode，三者都正確；逾時共用同一個期限。
- 第 4 點由 lead 查過：同一個檔的寫入者都經 `in_place::overwrite`；其他排他 `flock` 的對象是上層目錄（`file_update.rs`）、行內設定暫存檔與 rm-guard，不是同一個檔，互斥沒有破口。
- `file_update::lock` 對上層目錄取鎖會被目錄佔位擋到逾時：既有問題，請在 D-439 第 1 段一併處理或說明為何不影響。

先停掉這個 worktree 裡你自己的測試，再以 Bash 背景執行 `bash /tmp/lead-pr3/restart.sh d375`。接著做 `/home/ubuntu/Workspace/oh-my-moda/handoff/SANDBOX-rename-part1-lead.md`（D-439 第 1 段，High），之後才是 D-438。
