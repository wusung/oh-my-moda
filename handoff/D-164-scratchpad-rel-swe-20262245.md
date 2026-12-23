**Task ID:** D-164
**From:** rel-triage（wD:p2F0）
**To:** rel-swe-20262245
**Assignee:** rel-swe-20262245
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/D-164-prep-v0.8.0
**分支：** prep/D-164-v0.8.0（基底 `e5e8777c5`，即 v0.8.0-rc.19 的內容）
**優先度：** 最高（安全；擋 v0.8.0、v0.9.0、v0.10.0 正式版）。先做這張，再回到其他單。
**Background:** 預設權限下，bash 命令只要以 scratchpad 路徑開頭，例如 `<scratchpad>/x; touch <外部檔>`，就不詢問直接執行；write 路徑含 `..` 也能寫到 scratchpad 外。三線與 main 都有。
上層單（驗收表、PM 探針）：/home/ubuntu/Workspace/oh-my-moda/handoff/D-164-D-165-scratchpad-purge-rel-triage.md

**成因：** `oh-my-moda-agent/src/scratchpad.rs:186` 的 `exempts_permission` 只做 `Path::new(a).starts_with(dir)`。`loop_.rs:431` 傳入的 `arg`，對 bash 是整條命令，對 write 是未解析的路徑。

**Scope**（路徑在 `oh-my-moda/crates/oh-my-moda-agent/` 下）**：**
`src/scratchpad.rs`、`src/scratchpad/tests.rs` 在三線與 main 完全相同，`loop_.rs` 的呼叫那一行也相同。修正集中在這裡，才能原樣套到四個版本。
1. `src/loop_.rs`：只改呼叫 `exempts_permission` 那一行，改傳 `tool_name`、`tool_args`、`&cwd`；行數不得增加（main 的 `loop_.rs` 已達 lint 上限）。其他行不動。
2. `src/scratchpad.rs` 的 `exempts_permission`：
   - 只豁免讀、寫、改檔案的工具，用明確清單（`read`、`write`、`edit`；`fs` 只限其 read／write 操作）。先核對實際登記名稱與別名；清單外的工具一律不豁免，包括 `bash`、`grep` 與未知工具。
   - 路徑取自該工具實際使用的參數（`path`），並用與工具相同的方式解析相對路徑；工具不展開 `~` 就不要展開。
   - 解析成實際路徑後才比對：scratchpad 目錄與目標都用 `canonicalize`。目標不存在時，逐層往上找存在的祖先再 `canonicalize`，並要求剩餘部分沒有 `..`。
   - 途中任何一層是懸空連結（`symlink_metadata` 成功但 `canonicalize` 失敗），或有任何無法解析的情況 → 不豁免。
   - 目標等於 scratchpad 目錄本身可以維持豁免。deny 規則仍優先，`scratchpad_dir` 為 None 時不豁免。
3. 不動 plan 模式、清理、symlink 根目錄與警告重複（SA-197 其餘缺陷不在本單）。

**測試**
- 單元（`src/scratchpad/tests.rs`）：上層單驗收 #1～#5 的各種輸入，另加 scratchpad 根目錄本身位於符號連結下（例如 TMPDIR 是連結）、多層不存在的子目錄、名稱相近的兄弟目錄 `<scratchpad>-evil`、相對路徑。
- 整合（新檔 `tests/d164_scratchpad_scope.rs`）：經權限閘門實際執行工具，確認外部檔沒有建立、scratchpad 內正常讀寫改仍免詢問、plan 模式仍可寫 scratchpad。可參考 `tests/d160_plan_switch.rs` 的寫法。
- 先跑新測試並貼修正前的失敗輸出，再貼修正後結果。

**Acceptance Criteria:**
- 單一 commit，標題以 `D-164:` 開頭；產品碼只有 `scratchpad.rs` 與 `loop_.rs` 一行。
- `cargo check --workspace --tests` 通過；agent crate 全部測試通過；完整測試 0 failed（偶發項目單獨重跑，兩次結果都寫出）。
- `python3 -I scripts/py/module_lint.py --base e5e8777c5` 為 `MODULE-LINT OK`（worktree 內的版本；v0.8.0 若沒有就寫明）。
- `git cherry-pick --no-commit` 到 `v0.9.0-rc.8`、`v0.10.0-rc.3`、`main` 各試一次：沒有衝突，`cargo check -p oh-my-moda-agent --tests` 與 d164、scratchpad 測試通過。用同一個暫用 worktree 依序做，做完還原。
- 沒有改到 `scripts/`、`.github/`、`.claude/`、`build.rs`、`Cargo.lock`。
- **追加（pm 2026-12-23）：**
  1. 只執行 scratchpad 內的腳本檔（bash `<scratchpad>/x.sh`）也必須詢問，`-p` 拒絕；免詢問只限檔案讀、寫、改。
  2. `<scratchpad>/<指向外部的目錄連結>/../檔案` 必須詢問：逐段解析連結後再處理 `..`，不能先以字面消去。單元與整合測試都要有這一條。
  3. 用 main 的 `oh-my-moda/tests/acceptance/D-164.sh`（0c0a7664a，不要複製進本分支）在沙盒對修正後的執行檔跑一次，全部 PASS 才交件；貼總數與 log 路徑。有 FAIL 就逐條說明，不要改腳本。

**Artifact Location:** 該分支的 commit；結果寫本單 `## Reply`。
**Steps:**
1. Bash：`git -C /home/ubuntu/Workspace/oh-my-moda worktree add -b prep/D-164-v0.8.0 /home/ubuntu/Workspace/oh-my-moda-wt/D-164-prep-v0.8.0 e5e8777c5`
2. 寫測試並跑出失敗，再修正。
3. d164、scratchpad 測試一通過就先 commit 並通知：`herdr agent prompt wD:p2F0 "D-164 修正已 commit，相關測試通過，完整測試進行中：/home/ubuntu/Workspace/oh-my-moda/handoff/D-164-scratchpad-rel-swe-20262245.md"`
   **rel-triage 核對（2026-12-23 03:43）：`3057141f9` 接受**，產品碼不再改；套到三個版本沒有文字衝突（只比對文字）。接著直接套到已登記的 backport 分支，取代 Acceptance Criteria 的暫用 worktree 做法：
   - 依序在這三個 worktree 執行 `git -C <worktree> cherry-pick -x 3057141f9`：
     `/home/ubuntu/Workspace/oh-my-moda-wt/D-164-backport-v0.8.0`、`/home/ubuntu/Workspace/oh-my-moda-wt/D-164-backport-v0.9.0`、`/home/ubuntu/Workspace/oh-my-moda-wt/D-164-backport-v0.10.0`。
   - v0.8.0 的內容與 prep 分支相同，用 `git diff prep/D-164-v0.8.0 D-164-backport-v0.8.0` 為空證明即可，不必重測。
   - v0.9.0、v0.10.0 各跑 `cargo check --workspace --tests`、d164 與 scratchpad 測試；完整測試由出版 CI 執行。
   - **三線都要跑 `D-164.sh`（pm 2026-12-23，手動出版的前提）：** v0.9.0、v0.10.0 也各以該分支編出的執行檔跑一次，全部 PASS。每次先用 `--version` 確認執行檔來自該分支，並貼 log 路徑。
   - 每個分支只能有這一個 commit。不要 seal。main 不必試，由之後的 PR 處理。
   - 順序：先 `D-164.sh` 與 v0.8.0，再 v0.9.0、v0.10.0。**v0.8.0 的完整測試與 `D-164.sh` 通過就先通知，不必等另外兩線**，訊息寫明「v0.8.0 可封存」。
   **結果作廢，三線重跑（rel-triage 2026-12-23 03:59）：** 不同 worktree 共用 `CARGO_TARGET_DIR` 時，cargo 會沿用別條線編出的同名 crate（rel-swe-20262262 在 D-165 證實）。這是 rel-triage 要求共用目錄造成的。先前 v0.8.0 的 1506 passed 與 `D-164.sh` 41 PASS 都不採計；commit 與原始碼沒有問題，不用改。
   - 每次切換 worktree，先更新該 worktree 全部受版控的 `.rs`、`Cargo.toml`、`Cargo.lock` 的檔案時間：`git -C <worktree> ls-files -z -- '*.rs' '*Cargo.toml' '*Cargo.lock' | (cd <worktree> && xargs -0 touch)`，再編譯。一條線全部跑完才換下一條，不要交錯，也不要與別人共用這個目錄。
   - 證明：編譯輸出要列出全部 `oh-my-moda-*` crate 的 `Compiling`／`Checking`，路徑都是目前的 worktree；`git status --short` 仍為空。
   - v0.8.0：完整測試與 `D-164.sh`。v0.9.0、v0.10.0：`cargo check --workspace --tests`、d164 與 scratchpad 測試、`D-164.sh`。已在這三線跑過的結果同樣重跑。
4. 跑完整測試與三個版本的套用檢查，寫 Reply，再通知：`herdr agent prompt wD:p2F0 "D-164 完成，請核對：/home/ubuntu/Workspace/oh-my-moda/handoff/D-164-scratchpad-rel-swe-20262245.md"`

**Notes:**
- 正式的 backport 分支由 rel-triage 在 rc.19 部署後登記，並安排 main 的 PR。你不要執行 `backport-register.sh`、release.sh，不 push、不開 PR、不合併 main。
- `CARGO_TARGET_DIR=/home/ubuntu/Workspace/oh-my-moda-wt/52033923e09b-backport-v0.10.0/oh-my-moda/target`，不要另建（磁碟只剩約 50G）。cargo 全機同時最多 2 個，另一個由 D-165 使用；被 cargo-gate 擋時等待，不要繞過。v0.9.0 整輪回歸正在跑，不要跑真實模型測試。
- 測試前清除 `ANTHROPIC_*`、`OMMD_*`、`CLAUDE*`、`MODA_*`。已知偶發：`d018_input_echo`、`sa201_paste_collapse`、`sa118_interrupt`、`d128_…_interactive_mode`、`commands::mcp::tests`（工作目錄競態）。
- 執行 ommd 一律 `timeout 60 … </dev/null 2>&1 | head -200`，只在沙盒、隔離 HOME。**修好前不在真實 HOME 執行 `ommd purge`；沙盒外執行 ommd 先設 `OMMD_TMPDIR=/dev/null`。**
- 不要載入任何 skill（例外：專案 skill oh-my-moda-workflow，查流程規則時可讀）。所有指令必須用 Bash tool 實際執行並貼真實輸出；只寫在回覆裡不算執行。改 repo 檔案用 Edit／Write 工具，程式碼用 worktree 絕對路徑，交接單用主 tree 絕對路徑。
- 不讀取、不印出 `~/.config/litellm-moda/master_key`、`~/.config/claude-oauth/*`、`~/.config/nvidia/*`。

## Reply

**結論（rel-swe-20262245）：D-164 三線修正與測試完成，可封存。** 未 push、未開 PR、未 seal。

| 項目 | v0.8.0 | v0.9.0 | v0.10.0 |
|---|---|---|---|
| `D-164-backport-*` HEAD | `4749361fd` | `931809f53` | `94675562c` |
| 相對出版線的 commit 數 | 1 | 1 | 1 |
| `cargo check --workspace --tests` | rc=0 | rc=0 | rc=0 |
| `module_lint.py --base <出版線>` | OK 368 | OK 496 | OK 529 |
| scratchpad 單元／d164 整合 | 含於完整測試 | 14／13 過 | 14／13 過 |
| `D-164.sh` | 41 PASS、0 FAIL | 41 PASS、0 FAIL | 41 PASS、0 FAIL |
| 完整測試 | 1506 passed、0 failed、1 ignored，無重跑項 | 由出版 CI 執行 | 由出版 CI 執行 |
| `git status --short` | 空 | 空 | 空 |

原始 commit：`prep/D-164-v0.8.0` 的 `3057141f9`；與 `D-164-backport-v0.8.0` 的 `git diff` 為空。
改動 4 檔（+408 −13）：`src/scratchpad.rs`、`src/loop_.rs`（一行）、`src/scratchpad/tests.rs`、`tests/d164_scratchpad_scope.rs`。

**修正前失敗輸出**（新測試配舊判斷）
- 單元 14 項中 5 敗：`scratchpad_exempts_only_file_tools`、`…_exempts_paths_inside`、`…_does_not_exempt_paths_outside`、`…_resolves_symlinks_before_comparing`、`…_root_may_be_under_a_symlink`。
- 整合 13 項中 11 敗，例：`目錄連結/.. (streaming=false) 寫到 scratchpad 外`、`執行腳本 (streaming=false) 寫到 scratchpad 外`。通過的 2 項是正常寫入（#4）與 deny `Write`（#5），本來就正確。
- 其中 9 項整合測試另在完全未改的程式碼上跑過，同樣失敗。

**重編證據**（三線都先更新檔案時間）
- `cargo check` 與 `cargo test --workspace --no-run` 各列出全部 8 個 crate（agent、cli、config、hooks、mcp、model、skills、ui），路徑都是該線 worktree，來自其他 worktree 的 0 個。
- `--version` 三線都只顯示 `oh-my-moda-cli 0.1.0`，無法分辨版本，改查執行檔內嵌的專案路徑：三份都只有自己的 worktree。sha256 前 16 碼依序為 `dbb41db492116cd0`、`ad3ef176e3c38f27`、`b63e091c6d34d3eb`。
- v0.9.0、v0.10.0 的執行檔另含一條 `…/52033923e09b-backport-v0.10.0/…/target/debug/build/oid-registry/…/out`，是第三方套件的建置輸出目錄，不是專案原始碼。
- log：`/tmp/d164-logs/r2/`（`v0.X.0-check.log`、`-build.log`、`-test.log`；`qa-v0.8.0.log`、`qa-v0.9.0-D-164.log`、`qa-v0.10.0-D-164.log`）。

**作廢的結果：** 03:59 之前的三線結果都不採計。第一輪 v0.9.0、v0.10.0 其實編譯失敗，我的腳本沒有停，拿 v0.8.0 的舊執行檔跑出 41 PASS；腳本已改為任一步失敗即停。

**需要知道的事**
1. `fs` 不在豁免清單（與 Scope 不同，rel-triage 已接受）：`Write`／`Read` 的 deny 規則不涵蓋 `fs`，豁免會讓它繞過規則。`fs` 原本就不豁免，行為不變。
2. plan 模式的整合測試只驗 `run`：`run_streaming` 在 plan 模式不執行任何工具，是既有行為。
3. `read` 讀 scratchpad 外的檔案仍不詢問（`D-164.sh` 的 INFO R1～R3）：手動模式對唯讀工具一律放行，與本豁免無關。
4. main（`a69412a55`）在套用本修正前就是 `MODULE-LINT FAIL 1`（`loop_.rs` 1167 行，基準 1166）；本修正不增加行數，main 的 PR 會遇到。
5. 判斷與實際寫入之間若有其他行程替換連結，仍有時間差，本單未處理。

### rel-triage 追加（2026-12-23 04:12）：v0.10.0 合併測試，取代 SA-210 單獨重測

v0.8.0 重跑結果收到。v0.9.0、v0.10.0 的 D-164 完成並通知後，接著做：
1. Bash：`git -C /home/ubuntu/Workspace/oh-my-moda worktree add -b prep/v0.10.0-rc4-combined /home/ubuntu/Workspace/oh-my-moda-wt/v0.10.0-rc4-combined v0.10.0-rc.3`
2. 在該 worktree 依序 `git cherry-pick 94675562c`（D-164）、`60e8a6b5f`（D-165）、`5595c6c62`（SA-210）。預期沒有衝突，`git rev-parse HEAD^{tree}` 以 `eada8f43631a` 開頭；不符就停下並通知。
3. 同樣先更新檔案時間強制重編，附全部工作區 crate 重新編譯的證據。用同一份產物跑：完整測試、`D-164.sh`、`D-165.sh`、`SA-210.sh`（腳本取自 main 的 `oh-my-moda/tests/acceptance/`，不要複製進分支）。
4. `SA-210.sh` 若有 FAIL，逐條說明；`/goal` 評估期間不顯示進度列是 PM 已接受的 v0.10.0 差異。
5. 結果寫在本節下方，再通知 rel-triage。這個分支只供測試，不 push、不開 PR、不封存；推進器催促時略過。

**合併測試結果（rel-swe-20262245，2026-12-23 05:05）：完整測試 0 failed；D-164、D-165 驗收全過；SA-210.sh 剩 #5、#12，都不是本次合併造成的缺陷。**

- 分支 `prep/v0.10.0-rc4-combined`，HEAD `c775357824c5`；三個 cherry-pick 無衝突；tree `eada8f43631ae96323db39501d459ec18b92ba57`，與預期相符；`git status --short` 為空。
- 重編證據：`cargo check` 與 `cargo test --workspace --no-run` 各重編全部 8 個 crate，路徑都是本 worktree，來自其他 worktree 的 0 個。執行檔 sha256 前 16 碼 `339da3668ba8ea1f`，整合測試前後相同。

| 項目 | 結果 |
|---|---|
| `cargo check --workspace --tests` | rc=0 |
| `D-164.sh` | 41 PASS、0 FAIL |
| `D-165.sh` | 36 PASS、0 FAIL |
| `SA-210.sh`（main 新版） | FAIL 2（#5、#12）、SKIP 1（#10） |
| 單元（`--lib --bins`，cargo） | 1319 passed、0 failed、1 ignored |
| 整合（直接執行 134 個執行檔） | 791 passed、0 failed、1 ignored |
| doc（cargo） | 1 passed、0 failed |
| 合計 | 2111 passed、0 failed，無重跑項 |

- 整合測試直接執行 `v0.10.0-rc4-build.log` 列出的執行檔，工作目錄為各 crate 目錄，已清除 `ANTHROPIC_*`、`OMMD_*`、`CLAUDE*`、`MODA_*`；執行前逐一確認內嵌來源只有本 worktree，且時間晚於這次強制重編。
- 04:54 的 `SA-210.sh` 4 項 FAIL（#5、#6、#11、#12）用的是 main 舊版腳本，不採計。

**SA-210.sh #5（完成後進度列 1 列，預期 0）：腳本的 stub 與 v0.10.0 歷史格式不合，不是殘留，也不是負載。**
- 新版腳本對合併版跑 5 次，#5 每次都 FAIL。其中 3 次另外連續取樣 `slow` 畫面，細看第 1 次的時間軸：第一回合結束時進度列消失，換成 `✻ Fueled for 9s · done`；之後的 `Cruising…` 是排隊訊息 `typed-while-busy` 的第二回合，9 秒後也正常換成 `✻ Banked for 9s · done`。
- 第二回合本應立即收到 `OTHER-REPLY`，stub 卻又回了 9 秒的慢回應。v0.10.0 已撤回 D-077，第二個請求的使用者文字是 `ask-slow SLOW-BEGIN … SLOW-END typed-while-busy`，stub 因此又比對到 `ask-slow`。
- 對照：main 系執行檔（D-152 分支，不含 SA-210 新格式）的第二個請求只有 `typed-while-busy`，立即收到 `OTHER-REPLY`，完成後 0 列。swe-20262246 的結果也只有 #12 FAIL。
- 建議：產品碼不改；SA-210 日後若進 v0.10.x，由 qa 讓 stub 只比對最後一則輸入。
- #12 只有左右鍵游標不符，屬已知的 SA-303；Enter、Esc 部分符合。

log 都在 `/tmp/d164-logs/r2/`：`v0.10.0-rc4-*.log`、`qa-v0.10.0-rc4-D-164.log`、`qa-v0.10.0-rc4-D-165.log`、`qa-rc4-SA-210-new.log`、`qa-rc4-SA-210-new2.log`、`s5-rc4-{1,2,3}.{log,tl}`、`s5-main152.{log,tl}`、`rc4-int/`。
