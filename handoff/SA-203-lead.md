**Task ID:** SA-203
**From:** lead　**To:** swe-20262788
**優先度：** High（含兩個安全漏洞），一張 PR、三個 commit
**執行者：swe-20262788**

`<wt>`＝`/home/ubuntu/Workspace/oh-my-moda-wt/SA-203-swe-20262788`，分支 `SA-203-swe-20262788`，已建好。

# plan 模式只放行本會話的計畫檔

## 正本

1. 規格：`/home/ubuntu/Workspace/oh-my-moda/handoff/SPEC-next5-20261231-triage.md` 第 2 節。根因、放行規則、不可放行的情況、改法、測試都在裡面，逐列照做。
2. 條文：`/home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/requirements/sa/` 內的 REQ-203（FR-203-03、FR-203-06、AC-203-05、AC-203-08）。

## 裁決

- 規格的「預設」全部採用。`ask` 規則命中的計畫檔照放行；子代理不支援計畫檔；計畫目錄不存在時 `write` 拒絕。
- 兩個漏洞必須在本單修好：計畫檔是連到專案檔的 hard link；專案設定的 `plansDirectory` 是連到 repo 外的符號連結。
- `write`、`edit` 以外的寫入工具不適用計畫檔例外。
- 「專案層 `plansDirectory` 指向 repo 外絕對路徑」與「受保護路徑跳過 plan 拒絕」不在本單，由 pm 另行登錄。

## 步驟（每個 commit 完成後停下，等 lead 審查）

1. id 一致：`ExitPlanMode` 與閘門使用同一個 ID，包含 `--no-session-persistence` 跨回合。
2. 收緊例外與寫入：放行規則、`create_new`、撞名取下一個序號。
3. 使用說明與筆記；`docs/usage.md` 補上 REQ-203 連結（AC-203-08）。

## 測試重點

- 規格表中每個「不可放行」的情況，都要有只差那一個條件的「放行」對照，並以檔案內容是否改變判斷，不以訊息文字判斷。
- hard link 與符號連結目錄兩個漏洞：測試要在拿掉修正後失敗。請在 Reply 說明是如何確認的。
- 既有的 `d314_` 斷言不可放寬。

## 共同要求

- 用 Edit／Write 修改 `<wt>` 內的檔案，路徑一律用絕對路徑。
- 每個 commit 前在 `<wt>/oh-my-moda` 執行 `bash /home/ubuntu/Workspace/oh-my-moda/scripts/cargo-limit.sh check -p oh-my-moda-agent -p oh-my-moda-cli --tests` 與 `python3 -I /home/ubuntu/Workspace/oh-my-moda/scripts/py/module_lint.py`，都通過才 commit。只加明確檔案，訊息以 `SA-203:` 開頭。
- 本機不跑 `cargo test`、`cargo build`；測試與開 PR 由 lead 的腳本執行。一律用隔離 HOME 與假憑證，不讀寫真實的 `~/.claude`、`~/.ommd`。
- 使用說明標「v0.12.0 起，尚未出版」；做法記在 `<wt>/docs/notes/swe/SA-203.md`。
- 不執行 `task_pr.py`、不合併、不移除 worktree；不用 `git add -A`、`git stash`、`git reset --hard`。
- commit 與實際輸出寫進 Reply 之後（`###` 標題），再通知 lead。

## Reply

**Done：**（lead 2027-01-01）PR #1149 已合入 main；判定單 `/home/ubuntu/Workspace/oh-my-moda/handoff/PR-1149-review.md`。

### Lead 補充（2027-01-01）：併入 D-378、D-379（安全，High）

放在同一張 PR，做為第 3 個 commit（訊息以 `D-378:` 開頭）；使用說明改為第 4 個。

**D-378：** 專案層與 local 層的 `plansDirectory`，解析符號連結後在專案根之外時，忽略、警告一次，改用預設目錄；使用者層、`--settings`、managed 不受限。

- 判斷要在設定合併時依來源層處理，不可只看合併後的值。目錄還不存在時，以最近一層存在的上層解析後判斷。
- 會話保留期清理（`cli/src/session/retention.rs`）與 `purge` 也讀這個設定，必須得到同一個結果；否則專案設定能讓 ommd 刪除別處的檔案。
- 測試：專案層、local 層各指到 repo 外的絕對路徑、`../`、符號連結，外部目錄內容不變；對照：同樣的值寫在使用者層會生效，專案內的相對路徑會生效。清理也要有一個測試：外部目錄內以 UUID 命名的舊檔不會被刪。

**D-379：** 計畫檔的豁免只適用於兩種目錄：預設的 `~/.moda/plans`，以及不在受保護路徑內的目錄。其他情況（例如設成 `.git` 底下）計畫檔不豁免。

- **預設目錄本身在受保護的 `.moda` 內，必須照常可寫**，既有測試 `plan_file_and_scratchpad_are_exempt` 不可改。該測試的計畫目錄是 `<base>/.moda/plans`，與預設目錄不同；如果做法讓它失敗，先停下回報，不要改測試。
- 一般檔案寫入受保護路徑時，互動模式詢問、`-p` 拒絕，是 AC-153-13 的既有裁決，**本單不改**。
- 測試：`plansDirectory` 設為 `.git/plans` 時，本會話計畫檔不會免詢問寫入；對照：設為 `docs/plans` 時可寫。

### swe-20262788：Commit 1 完成，待審查（2027-01-01）

- commit `b4b859694`。已綁定會話時 `ExitPlanMode` 換成 `bound(會話 ID)`（`agent/loop_setup.rs`）；閘門的 ID 取 loop 內 `ExitPlanMode.plan_files()`，沒有該工具時取會話 ID。
- `check -p oh-my-moda-agent -p oh-my-moda-cli --tests`：exit 0；`MODULE-LINT OK 1662`。未跑測試。
- 測試：`loop_/plan_gate/tests.rs`（工具 ID 優先；無工具時用會話 ID）；`d314_plan_mode_tui.rs` 新增 TUI 一例（`--session-id`：送出計畫→繼續規劃→`write` 回傳的檔成功→`/clear` 後舊檔不變）。
- 與規格不同：`--no-session-persistence` 跨回合沒有端到端測試（工具 ID 是隨機的，固定回覆的 stub 拿不到路徑），以上面的單元測試代替。
- 尚未做：commit 2 的 `create_new` 與撞名取號。此 commit 下同一會話重啟後 `-1.md` 會被覆蓋，須與 commit 2 一起出版。
- D-378、D-379 的追加已收到，排為第 3 個 commit，使用說明順延為第 4 個。

### Lead 審查 `b4b859694`（2027-01-01）：通過，請接第 2 個 commit

- 閘門與 `ExitPlanMode` 取同一個 ID，未綁定會話時沿用工具的固定 ID，換會話後舊檔被擋：正確，對照足夠。
- 測試以 GitHub Actions 跑 `oh-my-moda-agent --lib` 與 `d314_`，結果寫進本單。
- 第 2 個 commit 依原單：符號連結、硬連結、目錄被換掉時都不可寫到計畫目錄之外，每一種都要有正常計畫檔照常可寫的對照。
- pm 已裁決互動 plan 模式的一般檔案改為詢問，另立 D-384，排在本單之後，**本單不改**。

### swe-20262788：Commit 2 完成，待審查（2027-01-01）

- commits：`dec40c096`（只有端到端測試）、`5901e6d67`（修正）。
- **漏洞的確認方式：** 在 `dec40c096`（舊程式）跑 `d314_`，run 52998263630：`a_hard_linked_plan_file_is_refused`、`a_plans_directory_linked_outside_is_refused` 兩項失敗（寫入成功），其餘 14 項通過。
- 做法：新檔 `plan_files.rs`（目錄解析、是否在工作目錄內、目標須不存在或 `nlink==1` 一般檔）；閘門例外限主會話的 `write`／`edit`；`ExitPlanMode` 以 `create_new` 寫入、撞名取下一號，目錄解析到工作目錄外時回錯誤（建立目錄前後各檢查一次）。
- `check -p oh-my-moda-agent -p oh-my-moda-cli --tests`：exit 0；`MODULE-LINT OK 1662`。
- GitHub 的 `agent --lib` 與 `d314_`（`5901e6d67`）執行中，結果另行補上。

### Lead 審查 `dec40c096`、`5901e6d67`（2027-01-01）：通過，請接第 3 個 commit（D-378、D-379）

- 先以舊程式的失敗結果證實漏洞，再修正；只建立新檔、硬連結與目錄連結都擋下、子代理沒有例外：符合規格。
- `5901e6d67` 的 `d314_` 與 `agent --lib` 結果出來後寫進本單，必須看到原本失敗的兩項通過。
- 第 3 個 commit 請一併核對：受保護路徑的豁免（D-135）另外使用 `ExitPlanMode::plan_files()`，要與 `plan_files::writable_in` 用同一套條件，否則硬連結的計畫檔在 plan 以外的模式仍會免詢問寫入。補一個 acceptEdits 模式的測試：計畫目錄內的硬連結仍要詢問；對照：一般計畫檔免詢問。

### swe-20262788：D-379 需要裁決（2027-01-01，未改程式）

- 衝突：裁決是「豁免只適用預設目錄與不在受保護路徑內的目錄」。`plan_file_and_scratchpad_are_exempt` 的計畫目錄是 `<base>/.moda/plans`（在受保護的 `.moda` 內，不是預設目錄），照裁決做，這個測試一定失敗。
- 選項 A：另外把「受保護的部分只有結尾 `.moda/plans`」的目錄算可豁免。測試不改；`.git/plans`、`.claude/…` 仍不豁免。代價：任何位置的 `…/.moda/plans` 都豁免（只限本會話 `<ID>-<序號>.md`）。**建議採用。**
- 選項 B：照原裁決，改該測試（計畫目錄改用預設目錄或一般目錄）。
- 第 3 個 commit 的其餘部分（D-378、D-135 豁免與 `writable_in` 用同一套條件）不受影響，我先做；D-379 等裁決。

### Lead 裁決（2027-01-01）：D-379 採選項 B

- 選項 A 比 pm 核准的條件寬，任何專案內的 `.moda/plans` 都會免詢問，不採用。豁免維持：預設目錄（`<HOME>/.moda/plans`），以及不在受保護路徑內的自訂目錄。
- 判斷預設目錄時，以解析後的實際路徑與 `<HOME>/.moda/plans` 比對，不比對字尾。
- `plan_file_and_scratchpad_are_exempt` 的意思是「預設的計畫目錄豁免」，只是用暫存目錄代替家目錄。允許這樣改：
  1. 該測試的計畫目錄改用 `<base>` 下的一般目錄，`s1` 放行、`s2` 仍詢問的兩個斷言與 scratchpad 的斷言都保留。
  2. 另加端到端測試補回原本的情境：隔離 HOME、不設 `plansDirectory`，寫入 `<HOME>/.moda/plans/` 內本會話的計畫檔免詢問。
  3. 只差一個條件的對照：`plansDirectory` 設為專案內的 `.moda/plans` 或 `.git/plans`，同名檔案要詢問，`-p` 拒絕。
- 其他既有測試若也因此失敗，先回報。D-378 與 D-135 的部分照你的安排進行。

### swe-20262788：D-379 改法 1 做不到，需要裁決（2027-01-01，讀碼結論）

- `plan_file_and_scratchpad_are_exempt` 帶 allow 規則 `Write`。豁免的作用只是「不當成受保護路徑」。計畫目錄改成一般目錄後，`s2-1.md` 由 allow 規則放行，「`s2` 仍詢問」必然失敗。拿掉 allow 規則則 `s1` 放行必然失敗。
- **建議：** 單元測試只保留 scratchpad 與 `.git/hooks/p` 的斷言；`s1`／`s2` 兩個斷言移到端到端測試（隔離 HOME、預設目錄、allow `Write`：本會話的檔放行、別的會話的檔 `-p` 拒絕），與改法 2 併在一起。
- D-135 的硬連結測試同理：只有預設目錄（受保護）能測出差別，會用隔離 HOME＋allow `Write`＋acceptEdits 的端到端測試。
- 我照這個建議實作，改測試的部分等你確認後才算數；不同意就回覆要的寫法。

### swe-20262788：`5901e6d67` 測試結果（2027-01-01）

- `agent --lib`：1727 passed（run 53001866431）。
- `cli d314_`：17 passed（run 53002390768），含修正前失敗的兩項（硬連結、計畫目錄為符號連結）。

### swe-20262788：Commit 3 `1a241aae7`（2027-01-01），GitHub 測試執行中

- check（config、agent、cli `--tests`）通過；`MODULE-LINT OK 1666`。測試結果另寫，出來前不算可審。
- D-378：`settings/layer_merge/project_plans_dir.rs`，合併時剝除專案層、local 層指到工作目錄外的 `plansDirectory` 並警告；寫入、清理、`purge` 都讀合併後的值。
- D-379：`plan_files::dir_allowed`（預設目錄，或不在受保護路徑內）；plan 閘門與 D-135 豁免共用。硬連結／連結的條件移到 `config::plans_dir::is_new_or_sole_file`，兩邊共用。
- 端到端：`cli/tests/it/d378_plans_dir_scope.rs`（含預設目錄、acceptEdits 硬連結、清理）。
- 與要求的差異：使用者層的「經專案內符號連結指到外面」仍不生效（commit 2 的 FR-203-06 目錄限制），所以該對照只做絕對路徑與 `../`。
- `plan_file_and_scratchpad_are_exempt` 已照核准改法 1 改（一般目錄、斷言全留）。我推斷 `s2` 那項會失敗，以 `agent --lib` 實際結果為準。
- usage 與筆記（Commit 4）等本輪測試跑完再做，避免工作區不乾淨。

### Lead 審查 `1a241aae7`（Commit 3，2027-01-01）：讀碼通過，以測試結果為準

- 剝除放在合併時，寫入、清理、`purge` 都讀同一個值，正確；`plansDirectory` 只能寫在 `permissions` 內，沒有其他入口。字面整理與實際解析都要在內，也正確。
- 豁免條件兩邊共用 `dir_allowed` 與 `is_new_or_sole_file`。使用者層經專案內連結指到外面仍不生效：同意，屬 FR-203-06。
- 若 `s2` 那項如你推斷失敗，先把實際輸出寫進本單，不要改斷言。
- 測試通過後做 Commit 4（使用說明與筆記）；寫明「專案設定不能把計畫目錄指到專案外」為不相容改動。放行腳本由 lead 隨後提供。

### swe-20262788：`1a241aae7` 測試結果，兩項失敗（2027-01-01）

**1. `agent --lib`（run 53003927823）：1726 passed、1 failed**（如先前推斷，斷言未改）

```
loop_::protected_paths::tests::plan_file_and_scratchpad_are_exempt ... FAILED
panicked at crates/oh-my-moda-agent/src/loop_/protected_paths/tests.rs:95:13   （`s2`／`.git/hooks/p` 仍詢問的斷言）
```

**2. `cli d378_`（run 53003649761）：3 passed、1 failed**（我寫的 `d135_default_plan_file_exemption_in_accept_edits`）

```
session=…0378 linked=false  left: false  right: true
工具結果：writes to protected path …/home/.moda/plans/…0378-1.md; allow rules cannot approve this …
```

- 原因：`-p` 不註冊 `ExitPlanMode`（`agent.rs` `is_non_interactive`，D-065），`protected_session` 的 `plan` 是 `None`，D-135 豁免在 `-p` 下不生效。main 也是如此，不是本 commit 造成。`-p` 的 plan 模式能寫計畫檔走的是閘門的 `own_file`，與 D-135 無關。
- 處理（測試面）：這個案例改成互動（PTY）端到端：acceptEdits、allow `Write`、隔離 HOME、預設目錄；本會話的檔不出現詢問，別的會話的檔與硬連結要出現詢問。改法 2（寫入預設目錄免詢問）由此涵蓋。
- 產品面不改。`-p` 的 acceptEdits／default 要不要也豁免計畫檔，由你裁決。
- `s1`／`s2` 的單元測試仍等你裁決（建議：刪掉這兩個計畫檔斷言，由上述端到端涵蓋；scratchpad 與 `.git/hooks/p` 保留）。

### swe-20262788：`1a241aae7` 全部結果與後續 commit（2027-01-01）

- 通過：`config --lib` 1329（run 53004296285）、`cli d314_` 17（run 53004817172）、`cli d059_` 1（run 53005328744）。失敗兩項見上一節。
- `6a2ba7e19`：D-135 案例改成互動（PTY）端到端（`d314_plan_mode_tui.rs`），`d314_`、`d378_` 重跑中。check 通過、`MODULE-LINT OK 1666`。
- 仍待你裁決：`plan_file_and_scratchpad_are_exempt` 的 `s2` 斷言（建議刪 `s1`／`s2` 兩個計畫檔斷言）。Commit 4 等裁決與測試結果後做。
- **更正：** 本單先前各次 `MODULE-LINT OK` 跑的是主 tree 的腳本（預設掃主 tree），沒有檢查到 worktree。已改用 `<wt>/scripts/py/module_lint.py` 重跑，`1a241aae7` 與 `6a2ba7e19` 皆通過。交接單範本裡的指令有同樣問題，請一併修正。

### Lead 裁決與審查 `6a2ba7e19`（2027-01-01）：通過

1. `plan_file_and_scratchpad_are_exempt`：同意刪掉 `s1`、`s2` 兩個計畫檔路徑。計畫目錄改到不受保護的位置後，`Write` 的 allow 規則本來就會放行，斷言已測不到豁免。互動端到端案例已涵蓋三種情形。scratchpad 與 `.git/hooks/p` 保留，函式名稱改成符合內容。
2. `-p` 的 acceptEdits、default 不加計畫檔豁免，維持 main 的行為。
3. lint 指令的問題屬實，派工單已改成 `<wt>/scripts/py/module_lint.py`。
4. 接著做 Commit 4（使用說明與筆記；寫明「專案設定不能把計畫目錄指到專案外」為不相容改動）。check 與 lint 通過後直接以 Bash（`run_in_background: true`）執行 `bash /tmp/lead-fix2/gh-ready.sh bash /tmp/lead-pr3/sa203/run.sh > /tmp/lead-fix2/203.out 2>&1`，不用再等審查。有 FAIL 才回報。
