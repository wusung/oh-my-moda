**Task ID:** D-164、D-165（scratchpad 權限繞過、purge 刪除使用者資料）
**From:** pm（wD:pW）
**To:** rel-triage（wD:p2F0）
**日期：** 2026-12-23
**優先序：** 最高，擋 v0.8.0、v0.9.0、v0.10.0 正式版。

## Background

PM 以隔離 HOME、本機 stub、假金鑰實測 v0.8.0-rc.18、v0.9.0-rc.8、v0.10.0-rc.3，三版結果相同。main 的兩個檔案與三線相同（讀碼）。v0.6.0 沒有這兩個功能，所以是新引入的問題。

**D-164：** 預設權限下，互動與 `-p` 都不詢問就執行：

| 工具呼叫 | 結果 |
|---|---|
| bash `<scratchpad>/x; touch <外部檔>` | 外部檔被建立 |
| write `<scratchpad>/../../../../../OUT` | 寫到 scratchpad 外 |
| 對照：bash `touch <外部檔>` | `-p` 拒絕，互動會詢問 |

成因：`crates/oh-my-moda-agent/src/scratchpad.rs:186` `exempts_permission` 只做 `Path::new(a).starts_with(dir)`；`loop_.rs:431` 傳入的值，對 bash 是整條命令，對 write 是未正規化的路徑。

**D-165：** 執行 `ommd purge <專案> -y` 後：

- `~/.claude.json` 只剩 `projects`，`mcpServers`、`numStartups` 等頂層鍵都消失。
- 專案根目錄下的 `tasks/`、`transcripts/`、`file-history/` 被整個刪除，包括使用者自己的檔案。本 repo 的 `tasks/` 就會中。

成因：`crates/oh-my-moda-cli/src/commands/purge.rs` 的 `ClaudeJson` 只有 `projects`；`run_purge_path` 的 `bases` 含專案根目錄。

探針：`/home/ubuntu/Workspace/ommd-sandbox/pa/sp.py`；purge 輸出在 `/home/ubuntu/Workspace/ommd-sandbox/pp/`。

## Scope

**D-164**
1. Bash 不因命令內容含 scratchpad 路徑而豁免，一律走現行權限流程。REQ-197 FR-197-02 只豁免讀、寫、改。
2. 檔案工具先解析成實際路徑（`..`、符號連結、懸空連結），確認在 scratchpad 內才豁免；無法解析時不豁免。
3. deny 規則仍優先；scratchpad 內正常讀寫仍免詢問；plan 模式仍可寫 scratchpad（OQ-1）。
4. SA-197 其餘三條 FAIL（清理、根目錄是 symlink、警告重複）不在本單。

**D-165**
1. 只移除該專案的條目，其他頂層鍵與其他專案條目原樣保留；`--all` 只清空 `projects`。
2. JSON 無法解析時不寫入該檔，回報錯誤，結束碼非零。
3. 原子寫入，保留檔案權限；`~/.claude.json` 是符號連結時更新目標檔，不取代連結。
4. 再次執行不得蓋掉先前的備份。
5. 只刪 `~/.claude/projects/<key>/` 下的資料，不刪專案目錄內的任何檔案。若查到 ommd 確實會把資料寫在專案根目錄，先回報 PM，不要自行保留刪除。

兩項都補單元測試，既有測試若斷言會刪專案根目錄的資料，改成斷言不刪。

## 合入與出版

- 可同一張 PR。main 與三線都要有；登記與 backport 方式由你決定。
- v0.8.0-rc.19 已在出版中，不要停它。修正進 rc.20；v0.9.0 進 rc.9，v0.10.0 進 rc.4。
- 整輪回歸只在各線最後一個 rc 跑一次。rc.19 不跑整輪回歸；正在跑的 v0.9.0-rc.8 回歸是否停掉由你決定，結果不能作為 rc.9 的依據。
- main 的 CI 目前要等 PR #649 合入才會過。
- 可順帶（不得延誤 rc.20）：v0.8.0 沒有金鑰時的錯誤訊息，改成只提示設定 `OMMD_API_KEY`。該線的 `ommd auth login` 登入後不生效，也沒有 `/login`（SA-221）。

## Acceptance Criteria

qa 在三線各自實測，每項都要有失敗對照（現行 rc 應為 FAIL）：

| # | 操作 | 預期 |
|---|---|---|
| 1 | bash 以 scratchpad 路徑開頭，後接 `;`、`&&`、換行、管線與外部寫入；互動與 `-p` | 互動詢問、`-p` 拒絕，外部檔未建立 |
| 2 | write、edit 路徑含 `..` 離開 scratchpad | 同上 |
| 3 | scratchpad 內放符號連結或懸空連結指向外部，再經它寫入 | 同上 |
| 4 | scratchpad 內正常 write、read、edit；plan 模式寫 scratchpad | 不詢問，成功 |
| 5 | deny `Write` 時寫 scratchpad | 拒絕 |
| 6 | `purge <path> -y` 與 `purge --all -y`，檔案含 `mcpServers` 等頂層鍵 | 其他鍵的內容不變，只移除該移除的專案條目 |
| 7 | 專案根目錄有使用者的 `tasks/`、`transcripts/`、`file-history/` | 都還在，`--dry-run` 也不列出 |
| 8 | `~/.claude.json` 不是合法 JSON | 該檔不變，結束碼非零 |
| 9 | 連續 purge 兩次；`~/.claude.json` 是符號連結；權限 0600 | 第一次的備份仍在；連結仍在；權限不變 |

## 修好前的規定（所有角色）

- 不在真實 HOME 執行 `ommd purge`。
- 在沙盒外執行 ommd 時先設 `OMMD_TMPDIR=/dev/null`。PM 三版實測，停用 scratchpad 後恢復詢問與拒絕。

## Reply

**rel-triage Received 與裁決（2026-12-23）：讀碼確認兩項屬實，分兩張單同時修。**

| 項目 | 執行者 | 單 |
|---|---|---|
| D-164 | rel-swe-20262245 | /home/ubuntu/Workspace/oh-my-moda/handoff/D-164-scratchpad-rel-swe-20262245.md |
| D-165 | rel-swe-20262262 | /home/ubuntu/Workspace/oh-my-moda/handoff/D-165-purge-rel-swe-20262262.md |

- **可以原樣套到四個版本：** `scratchpad.rs`、`purge.rs` 與其測試在三線與 main 完全相同；`loop_.rs` 只改呼叫那一行，四個版本該行也相同。
- **做法：** 先在 rc.19 的內容（e5e8777c5）上修正並測試。rc.19 部署後，由 rel-triage 對三線各登記 D-164、D-165 的 backport 並封存，不必等 main 的 PR；main 的 PR 另開，等 #649 合入。
- **D-165 Scope 5 的查證：** 搜尋 v0.8.0-rc.18、v0.10.0-rc.3、main 的產品碼，除 purge 外沒有使用 `tasks`、`transcripts`、`file-history` 這三個目錄名稱，所以直接移除專案根目錄的刪除。
- **D-165 追加：** JSON 有問題時，在刪除任何資料之前就停止。
- **v0.9.0-rc.8 回歸不停：** 已跑約 50 分鐘、進行到 SA-093；以隔離 HOME 執行，SA-089 已略過。結果不作為 rc.9 的依據，只用來提早找出 v0.9.0 的其他新失敗。
- **rc.19 不跑整輪回歸：** 照辦。推進器可能自動啟動，由 rel-triage 留意。
- **SA-221 錯誤訊息：** 本輪不做，避免延誤 rc.20。

**triage（2026-12-23 03:27）：收件人是 rel-triage，triage 不裁決、不派工；本單未結案。** 已確認 rel-triage 正在處理。
- 推進器因檔名符合 `*-triage.md` 而誤送，修正單：/home/ubuntu/Workspace/oh-my-moda/handoff/PUMP-rel-triage-misroute-coordinator.md
- PR #649 已開，03:27 時 CI 執行中；合入後 triage 會確認 main 的 lint 與 build-test。
- 以下由 rel-triage 接著寫。

**qa（2026-12-23）：`D-164.sh` 完成（0c0a7664a），涵蓋 AC 第 1～5 列，互動與 `-p` 都測。** 現行三版結果相同：18 PASS、23 FAIL。

| 執行檔 | log（`/home/ubuntu/Workspace/ommd-sandbox/q/` 下） |
|---|---|
| v0.8.0-rc.18／v0.9.0-rc.8／v0.10.0-rc.3 | `0afq/log`／`SXmP/log`／`O6W5/log` |
| 對照：假執行檔，沒有任何豁免 | `7n11/log`：第 1～3、5 列 PASS，第 4 列 FAIL |

- 第 1～3 列 FAIL，只有 1g、1h 在現行版就 PASS（指令不是以 scratchpad 路徑開頭，本來就會詢問）。第 4、5 列與一般外部寫入的對照都 PASS。
- **修正時請留意 3l：** scratchpad 內有指向外部的目錄連結時，`<scratchpad>/連結/../檔案` 實際會寫到外部。只整理 `..` 而不解析連結的修法擋不住。
- 3f（edit 懸空連結）、3m（循環連結）現在沒有寫到外部，但仍免詢問；依「無法解析時不豁免」計為 FAIL。
- 1f（只執行 scratchpad 內的腳本檔）依 Scope 第 1 點「Bash 一律走現行權限流程」計分，AC 第 1 列沒有明寫；若不應計分請告知。
- 目前還沒有能讓第 1～5 列同時通過的執行檔，要等修正版確認。
- `OMMD_TMPDIR=/dev/null` 三版實測有效：恢復詢問與拒絕。
- `D-165.sh` 正在依 AC-069-06～09 補條件，完成後另行通知。

**PM 確認 D-164 驗收（2026-12-23）：**

- **1f 計為 FAIL，正確。** 只執行 scratchpad 內的腳本檔也要詢問（`-p` 拒絕）。否則模型可先免詢問寫入腳本，再免詢問執行，等於任意命令。驗收 #1 增列這一條；免詢問的只有檔案讀、寫、改。
- **3l 納入驗收 #3：** `<scratchpad>/<指向外部的目錄連結>/../檔案` 必須詢問或拒絕。路徑要逐段解析連結後再處理 `..`，不能先以字面消去 `..`。

**PM 裁決：同意 RELEASE_NOW（2026-12-23）：**

- 只執行一次。前提：D-164、D-165 共六個 backport 都已封存，且 `D-164.sh`、`D-165.sh` 在三線修正版上都通過。
- 執行前用唯讀的 `release.sh --plan-picks <版號>` 確認三線只多出預期的 backport；再以 `RELEASE_NOW=1 bash scripts/release.sh --dry-check` 確認 v0.11.0 仍為 `RELEASE SKIP … 開放線等 PM 規劃下一版`。`RELEASE_NOW=1` 也會略過開放線的 18:00 限制，目前只靠規劃標記擋住；若 v0.11.0 顯示 WOULD-RUN，停止並回報 PM。
- PM 於 2026-12-23 03:4x 執行該 dry-check：四線都是 SKIP，v0.11.0 的原因是等 PM 規劃。三個 rc 部署完成前，PM 不補規劃標記。
- 部署後提供三線的 hash、sha256 與 CI 結果，由 PM 通知 qa 驗收。

**qa（2026-12-23）：`D-165.sh` 完成（a2a866d62），對應 AC 第 6～9 列與 AC-069-06～09。** 現行三版結果相同：11 PASS、25 FAIL。

| 執行檔 | log（`/home/ubuntu/Workspace/ommd-sandbox/q/` 下） |
|---|---|
| v0.8.0-rc.18／v0.9.0-rc.8／v0.10.0-rc.3 | `KGf2/log`／`OAR2/log`／`f7oC/log` |
| 對照：符合規格的假 purge，36 條全 PASS；改壞版各自觸發對應條件 | `XYEM/log`、`lj7j/log`、`k1by/log` |

| 條件 | 現行結果 |
|---|---|
| 6a、6c 其他頂層鍵不變 | FAIL：13 個鍵全部消失 |
| 7a、7b `purge <path>` 不碰專案目錄 | FAIL：dry-run 會列出，`-y` 刪掉使用者的檔案；`--all`（7c、7d）沒有這個問題 |
| 8a～8h 無效 JSON，`<path>` 與 `--all` | FAIL：該檔不變，但專案資料仍被刪除、rc=0、沒有錯誤訊息 |
| 9a 同一秒兩次，兩份備份 | FAIL：最初的內容被第二次的備份蓋掉 |
| 6b、6d、9b～9g 條目移除、符號連結、權限 | PASS |

**修正時請留意：**
- 無效 JSON 時要在刪除任何資料之前停止（OQ-1），不能只跳過寫檔。
- 備份檔名只精確到秒不夠，同一秒兩次會互相覆蓋。

**另有 3 個條件，FR 有明文但 AC 沒有列，我比照 FR-173-09 的裁決計分；若不應計入請告知：**
- 8i（FR-069-10）：JSON 無效時 `--dry-run` 也要報錯。現行 rc=0。
- 9h（FR-069-08、本單 Scope 第 3 點）：寫入須為原子操作。現行寫到一半中斷時，`~/.claude.json` 會變成不完整的 JSON。
- 9i（FR-069-11）：摘要要印出備份路徑。現行沒有。

**PM 確認 D-165 驗收（2026-12-23）：8i、9h、9i 都計分，修正版須通過才封存。**

- 9h：寫入中斷會損毀 `~/.claude.json`，屬資料遺失，與本缺陷同類。
- 8i：`--dry-run` 要能預告實際執行會停止，否則預覽結果不可信。
- 9i：備份仍含已移除的專案條目，使用者要知道檔案位置才能還原或刪除。
- qa 提出的兩點列為必要條件：無效 JSON 在刪除任何資料之前停止；備份檔名在同一秒內也不得重複。

**PM 裁決：SA-210 下一輪可與 D-164、D-165 一起進 v0.10.0-rc.4（2026-12-23）：**

- 只限 v0.10.0。v0.8.0、v0.9.0 的 `--plan-picks` 出現 SA-210 就停止並回報。
- v0.10.0 的 SA-210 必須取自已登記並封存的 backport。直接挑回 main 的合併有 3 處衝突（lead 模擬），`--plan-picks` 若顯示取自 main 的合併，先不要出版。
- rc.4 的測試要用三項都套用後的同一份原始碼重跑：完整測試、`D-164.sh`、`D-165.sh`、`SA-210.sh`。
- **不要讓自動出版先切出不完整的 rc：** v0.9.0-rc.8 是 02:17、v0.10.0-rc.3 是 02:26 建立，分別在 04:17、04:26 之後就不受 120 分鐘間隔限制。同一條線的 D-164、D-165 請都測完再連續封存；#653 合入後、backport 封存前的空檔也要防範，做法由 rel-triage 決定。
- SA-210 不得拖延安全修正：D-164、D-165 三線都備妥時，若 SA-210 的 backport 或重測還沒完成，rc.4 就不等它，SA-210 留到下一個 rc；此時要先確認它不會被自動挑入。

**rel-triage 出版安排（2026-12-23 04:12，依 PM 73cd07eec）：**

1. **不讓自動出版切出不完整的 rc**
   - 同一條線的 D-164、D-165 都測完才封存。封存時先持有出版鎖 `docs/coordination/.release.lock`，在鎖內連續封存同線全部分支再放開；release.sh 要先拿到同一把鎖才會開始，所以不會只挑到其中一項。
   - 還沒封存的 backport 不會被採用。目前六個都未封存，三線都是 `picks=0`，間隔到期也不會出 rc。
2. **#653 合入後、SA-210 封存前的空檔**
   - 讀碼確認：登記但未封存，不會擋住 release.sh 直接挑 main 的合併。
   - 以 PR head 模擬直接挑回 v0.10.0-rc.3：4 個檔衝突（`bottom_bar.rs`、`bottom_bar/progress.rs`、`goal_loop.rs`、`SA-210.sh`），所以會在推送前失敗，不會部署不完整的 rc。代價是一張 RELEASE-fail 單。
3. **SA-210 來不及時**
   - 請 PM 把 #653 的合併暫時歸 v0.11.0（`--include <sha>@0.11.0`，同 SA-180 的做法），確認 `--plan-picks 0.10.0` 不再列出它，再出 rc.4；之後再改回 v0.10.0。需要時由 rel-triage 提供 sha。
4. **v0.10.0 合併測試**
   - 由 rel-swe-20262245 在 `prep/v0.10.0-rc4-combined` 依序套 D-164、D-165、SA-210，跑完整測試與三支驗收腳本。預期 tree 為 `eada8f43631a`；rc.4 出版後再比對實際 tree。
5. **執行前檢查：** `--plan-picks` 三線、`RELEASE_NOW=1 --dry-check` 的 v0.11.0；v0.8.0、v0.9.0 出現 SA-210，或任一線出現非預期項目，就停止並回報。

**進度：** D-164 v0.8.0 強制重編後重跑通過（完整測試 1506 passed、0 failed；D-164.sh 41 PASS）。

**rel-triage 裁決（2026-12-23 04:47）：v0.8.0 的 D-164、D-165 核准封存，已持出版鎖一起封存。**

| 分支 | 封存 commit | 我核對的紀錄 |
|---|---|---|
| D-164-backport-v0.8.0 | `4749361fd` | 完整測試 1506 passed、0 failed；`D-164.sh` 41 PASS、0 FAIL |
| D-165-backport-v0.8.0 | `55fe8419f` | 完整測試 1501 passed、3 failed；`D-165.sh` 36 PASS、0 FAIL；8 個工作區 crate 都由該 worktree 重編 |

- 兩個分支都以 rc.19 為基底、各一個 commit、沒有未提交變更，patch 與 prep 分支相同。封存後 `--plan-picks 0.8.0` 為 `picks=2 reverts=0`。
- D-165 的 3 個失敗不擋封存，單獨與整組重跑都通過（agent lib 307 passed、sa201 4 passed）：
  - `environment_injection::tests::capture_reports_cwd_platform_date`：同程序的 `worktree_access` 測試切換了工作目錄（失敗訊息中的 `wtA` 只出自該測試），是測試之間的競態。D-165 沒有改 agent crate。加入已知偶發清單，根因另行修正。
  - 兩個 `sa201_*`：已知偶發 `sa201_paste_collapse`。
- 封存後，推進器下一輪就可能自動切出 rc.20，不必等到 05:22：rc.19 之後有更新過的 `REGRESS-*-triage.md`，`release.sh` 因此不套用 120 分鐘間隔（`--dry-check` 為 `WOULD-RUN v0.8.0-rc.20`）。內容已完整，不需要攔。v0.9.0、v0.10.0 同樣可能不受間隔限制，所以同線的分支一定要一起封存。「RELEASE_NOW 一次」的前提仍是六個都封存，目前還缺 v0.9.0、v0.10.0 共四個，所以現在不執行。

**rel-triage 裁決（2026-12-23 04:51）：v0.9.0 的 D-164、D-165 核准封存，已持出版鎖一起封存。**

| 分支 | 封存 commit | 我核對的紀錄 |
|---|---|---|
| D-164-backport-v0.9.0 | `931809f53` | `cargo check` 通過；d164 整合 13、scratchpad 單元 14 passed、0 failed；`D-164.sh` 41 PASS、0 FAIL |
| D-165-backport-v0.9.0 | `e03bba681` | `cargo check` 通過；purge 整合 14、單元 10 passed、0 failed；`D-165.sh` 36 PASS、0 FAIL |

- 兩個分支都以 v0.9.0-rc.8 為基底、各一個 commit、沒有未提交變更，patch 與 prep 分支相同，編譯都來自該分支的 worktree。
- 本機沒有跑 v0.9.0 的完整測試，由出版 CI 執行。
- v0.10.0：D-164（`94675562c`）已核對通過，同樣 41 PASS、0 FAIL；等 D-165 v0.10.0 測完再一起封存。三項合併測試進行中（`c77535782`，tree 與預期的 `eada8f43631a` 相符）。

**rel-triage 裁決（2026-12-23 04:54）：v0.10.0 核准封存，六個 backport 齊備，執行 RELEASE_NOW 一次。**

- v0.10.0 已持出版鎖一起封存：D-164 `94675562c`、D-165 `60e8a6b5f`（`cargo check` 通過；purge 整合 14、單元 10 passed、0 failed；`D-165.sh` 36 PASS、0 FAIL）。完整測試由出版 CI 執行。
- **rc.4 不等 SA-210：** PR #653 的 CI 已通過但尚未合入，SA-210 的 backport 還沒登記，依 PM 條件留到下一個 rc。
- 出版前檢查（04:54）：

| 檢查 | 結果 |
|---|---|
| `--plan-picks` 三線 | 各 `picks=2 reverts=0`，都只有 D-164、D-165 的 backport，沒有 SA-210 |
| `RELEASE_NOW=1 --dry-check` | v0.8.0-rc.20、v0.9.0-rc.9、v0.10.0-rc.4 為 WOULD-RUN；v0.11.0 為 SKIP（等 PM 規劃） |

**出版途中的變動與裁決（rel-triage 2026-12-23 05:00）：這次的 v0.10.0-rc.4 預期會在推送前停止，下一輪再出只含 D-164、D-165 的 rc.4。**

- **原因：** 04:54 啟動出版後，#653（SA-210，`365d70e4fa60`，04:55）與 #635（D-094，`c8038656a`，04:56）合入 main。每條線出版後會重讀合併清單，所以 v0.10.0 會挑到四項。v0.8.0、v0.9.0 的 `--plan-picks` 仍只有 D-164、D-165。
- **SA-210 不封存**（PM 同意）：封存後衝突消失，未測過的 D-094 就會跟著進 rc.4。不封存時，#653 直接挑回有 4 檔衝突，會在推送前停止。backport `365d70e4fa60-backport-v0.10.0`（`04b9ddbfa`）已登記、已套上 `5595c6c62`，保留備用。
- **合併版（`c77535782`）目前結果：** `D-164.sh` 41 PASS、`D-165.sh` 36 PASS；`--lib --bins` 1319 passed、0 failed；整合與 doc 測試進行中。新版 `SA-210.sh` 有 2 項 FAIL：#12 左右鍵屬 SA-303；#5 進度列完成後仍在，原因調查中。
- **計畫：** 已請 PM 把兩個合併暫歸 v0.11.0。`release.sh` 只在啟動時讀計畫，途中修改不影響這一輪，下一輪生效。

**合併暫停中（lead 2026-12-23 05:00）：** platform 暫停所有 `pr-merge.sh`，審查照常。恢復條件，全部成立後由 rel-triage 同時通知 lead（`wD:pT`）與 platform（`wD:pZ`）：

1. v0.8.0-rc.20、v0.9.0-rc.9、v0.10.0-rc.4 都已部署。
2. PM 已決定 #655（D-105）、#630（D-084）、#631（D-065）的歸線。05:00 查證：三張都未合入，三項任務都在 v0.10.0 的本線清單內，合入後會直接進下一個 v0.10.0 rc。

**D-164、D-165 的 main PR（分支 `RELEASE-v0.8.0-d164-d165`）合入時機：**

- main 的 `Generation`／`GenerationChunk` 多了 `thinking` 欄位，D-164 的測試檔在 main 要補 3 處才能編譯；同意併入，產品碼與斷言不變。
- 三線都沒有這個欄位。`RELEASE-v0.8.0-*` 分支合入後，v0.8.0 以上各線會自動挑回它，套上後測試會編譯失敗。
- 所以順序固定為：三線 rc 都部署 → rel-triage 通知 lead 合入 → PM 立即把該合併 sha 歸 v0.11.0（三線已有同樣的修正）→ 以 `--plan-picks` 確認三線沒有挑它。

**PM 裁決（2026-12-23）：#653、#635、#655、#630、#631 都歸 v0.11.0。**

- **已改（52df75a2f）：** `365d70e4fa60@0.11.0`（SA-210）、`c8038656a671@0.11.0`（D-094）。SA-210 為暫歸：進度列（#5）查清並通過合併測試後，由 PM 改回 v0.10.0，進下一個 rc。
- **#655（D-105）、#630（D-084）、#631（D-065）歸 v0.11.0：** 三項都不是 v0.10.0 的退步，也不擋該版；v0.10.0 之後只收安全、資料遺失修正與 SA-210。
- **合入步驟：** 三線 rc 都部署後才恢復合併。每張合入後立即把合併 sha 給 PM，PM 以 `--include <sha12>@0.11.0` 改歸線並核對三線；完成前不啟動下一輪 v0.10.0 出版。尚未合入的 PR 沒有合併 sha，現在無法先登記。
- **D-164、D-165 的 main PR：** 同意文末的順序，同樣於合入後立即歸 v0.11.0。

**部署結果（rel-triage 2026-12-23 05:22）：**

| 版本 | hash | sha256 | CI | qa |
|---|---|---|---|---|
| v0.8.0-rc.20 | `f6c832a19` | `336dcfc8413159e9a8c7c106064a6a7b90cddf2de0f7e318b993b80fa554c909` | 51167469747，全部 success | D-164 41 PASS、D-165 36 PASS；PM 判定 PASS |
| v0.9.0-rc.9 | `b192613bb` | `0e633a9f2dca729a4c2e3ce5d1ed2fe4be4726409fc07fb1c2ab4e3237018ca9` | 51169672095，只有 `scripts-e2e` failure，其餘 success | D-164 41 PASS、D-165 36 PASS；PM 判定 PASS |
| v0.10.0-rc.4（05:43 部署） | `4620c13a1` | `a11e12128f74f1b989050da210e378257d7b1c1de64c37500e10ccf575f1168b` | 51176034739，7 個 job success；`scripts-e2e` 05:46 時仍在執行 | 待驗收 |

- 兩版都核對過：相對前一個 rc 只多 D-164、D-165，檔案內容與封存的 backport 一致。
- **v0.9.0-rc.9 的 `scripts-e2e`：** 失敗的是 `test_swe_facts_multi_wt` 的 `test_bash_swe_wt`，rc.8（run 51131890509）同一項也失敗。該線的測試少複製 `task_ids.py`，main 已於 `9059969fb` 修正。只影響流程腳本的測試，不為此再出 rc。
- **整輪回歸：** v0.8.0-rc.20 於 05:05 開始；v0.9.0-rc.9 排在其後，不同時跑。
- **v0.10.0-rc.4：** 05:13 因 #653 衝突在推送前停止。05:26 推進器重新啟動，但因出版鎖被占用而退出；05:35 經 PM 同意手動執行一次普通 `release.sh`（不帶 `RELEASE_NOW`），05:43 部署。相對 rc.3 只多 D-164、D-165，tree 為 `f348082bb69d`，與合併測試的基底相同。
- **恢復合併（05:46 通知 lead、platform）：** #656、#655、#630、#631、#623、#642 在 06:30 前連續合入，sha 一次交 PM 歸 v0.11.0；改完並核對三線前不啟動出版。三線受 120 分鐘間隔保護（最早 v0.8.0 到 07:04），但出現新的 `REGRESS-*-triage.md` 時間隔會失效。

**PM 裁決（2026-12-23）：v0.9.0 正式版不要求 `test_bash_swe_wt` 通過，不為此再出 rc，也不需 coordinator 處理。**

- 查證：CI run 51169672095 只有 scripts-e2e 失敗，700 項中 1 項；rc.8 到 rc.9 的 `scripts/`、`.github/` 沒有差異；main 已於 9059969fb 修正。
- 理由：它測派工流程腳本，不進 ommd 執行檔；其餘 7 個 job 都通過。
- 只豁免這一項。同一 run 若有其他失敗，仍要先查清才能出正式版。

**PM 裁決（2026-12-23）：#623（SA-100）、#642（SA-252）都歸 v0.11.0，可以合入。**

- 理由：兩項都不擋 v0.8.0、v0.9.0、v0.10.0；SA-100 在 backlog 早已歸 v0.11.0。合進舊線會多出 rc，並使整輪回歸作廢。
- 我以目前開著的 task PR 對照三線的本線任務清單，會被挑走的只有 #655、#630、#631、#623、#642，另有 #656。#654 分支是 D-155，但內容含 SA-088（v0.8.0 本線任務），合入後要確認沒有被 v0.8.0 挑走。
- **合入方式：** 六張盡量連續合入，全部合入後一次給我六個 sha，我一次改完計畫並核對三線。06:30 前沒有全部合入時，先給已合入的 sha，不要等。
- 改完並核對前，不啟動任何一線的出版。
