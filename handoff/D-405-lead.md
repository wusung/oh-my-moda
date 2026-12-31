**Task ID:** D-405
**From:** lead　**To:** swe-20262796
**執行者：swe-20262796**
**優先度：** High，安全。**現在就開始**；SA-437 的修正 commit 在等測試的空檔做（不同 worktree）。

`<wt>`＝`/home/ubuntu/Workspace/oh-my-moda-wt/D-405-swe-20262796`，分支 `D-405-swe-20262796`，已從 main 建好。

# 帶 `if` 的 hook 不能核准（C1 止血）

ommd 忽略 hook 的 `if`，所以「只核准 `npm test`」的 hook 會核准所有命令。本單只做 C1，單獨開 PR；實作 `if`（C2）等 sa 實測後另派。

## 正本

`/home/ubuntu/Workspace/oh-my-moda/handoff/SPEC-next6-20270101-triage.md` 的「D-405」一節，C1 與它的測試表。

## 裁決（與規格不同處以此為準）

1. `condition` 的型別用 `serde_json::Value`。寫錯型別時 hook 仍要執行，否則拒絕型 hook 會失效。
2. **`PreToolUse` 的 `updatedInput` 保留，不清掉。** 只把「核准」改成「沒有決定」；改寫後的輸入必須照一般權限流程重新判定。清掉改寫的話，原命令可能未經改寫就依 allow 規則執行。
   - 先讀碼確認：沒有核准時，改寫後的輸入會重新判定，而不是沿用改寫前的結果。不是這樣就停下回報。
   - 必過測試：hook 帶 `if`、回傳 `allow` 並改寫成 `touch ran`，原命令有 allow 規則而 `touch` 沒有 → `ran` 不存在；對照為加上 `touch` 的 allow 規則 → `ran` 存在。
3. `PermissionRequest` 的核准（含它的 `updatedInput`）整個不採用，視為沒有回答。
4. deny、ask、defer、exit 2、`onFailure: "block"`、`continue: false`、附加內容一律照舊。
5. 警告只寫事件與檔案，不含條件值與命令內容；每個行程各一次。

## 步驟

1. 先寫測試，確認修正前失敗，再改；同一個 commit 可以，但 Reply 要附修正前的失敗輸出。
2. 用 Edit／Write 修改 `<wt>` 內的檔案；新測試依字母序登記到 `tests/it/main.rs`。
3. 在 `<wt>/oh-my-moda` 執行 `bash /home/ubuntu/Workspace/oh-my-moda/scripts/cargo-limit.sh check -p oh-my-moda-config -p oh-my-moda-hooks -p oh-my-moda-agent -p oh-my-moda-cli --tests` 與 `python3 -I <wt>/scripts/py/module_lint.py`，都通過才 commit，訊息以 `D-405:` 開頭，只加明確檔案。
4. `<wt>/docs/usage.md` 第 693 行一帶改成新行為（標「v0.12.0 起，尚未出版」）；做法記在 `<wt>/docs/notes/swe/D-405.md`。
5. hash 與實際輸出寫進 Reply 之後（`###` 標題），通知 lead，停下等審查。測試用 `python3 -I /home/ubuntu/Workspace/oh-my-moda/scripts/py/quick_test.py test oh-my-moda-cli d405_`；開 PR 由 lead 的腳本執行。

## 限制

本機不跑 `cargo test`、`cargo build`；測試一律用隔離 HOME 與暫存目錄；不執行 `task_pr.py`、不合併、不移除 worktree；不用 `git add -A`、`git stash`、`git reset --hard`；不放寬既有斷言。

## Reply

### Lead（2027-01-01）：Commit 2（實作 `if` 的比對），C1 審查通過後接著做

條文：`/home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/requirements/sa/REQ-004-hooks.md` 的「hook 的 `if`」一節，含 PM 裁決與 AC-D405-01～04。sa 實測輸出在 `/home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/architecture/D-405/`。

1. 新檔放在 hooks 或 agent crate，由你讀碼決定，理由寫進 Reply。結果分三種：命中、不命中、無法解析。
2. 命令切段沿用既有的權限規則解析，不另寫一套。比對範圍照條文，不照權限規則：`Edit(…)` 不涵蓋 `Write`；`mcp__srv` 與萬用字元不命中；`WebFetch(domain:…)`、`Skill(…)`、`Agent(…)` 不命中；`bash -c`、`eval`、絕對路徑不命中。
3. 命令無法分析時**一律執行 hook**（拒絕型 hook 不可因此失效）。
4. 字串寫錯：該 hook 不執行，啟動時警告一次，指出設定檔與 hook 位置。非字串：只略過該 hook 並警告，**同檔的 `deny` 與沙箱設定照常載入**。這取代本單前面「寫錯型別仍執行」的裁決，那只適用於 C1。
5. 非工具事件帶非空 `if`：不執行。
6. **C1 的止血在比對完成後才能移除**：命中的 hook，核准恢復有效；不命中的不執行。無法分析而執行的 hook，核准仍視為沒有決定，只有拒絕類輸出有效。`updatedInput` 之後仍要重新判定權限。
7. 測試：條文兩張表的每一列至少一個案例，用表格驅動；每個「不觸發」都要有只差一個條件而會觸發的對照。另加：`allow` 型 hook 帶 `Bash(npm test *)`，`npm test x` 免詢問執行，`touch ran` 不得因此執行。
8. `docs/usage.md` 寫明：`if` 是篩選器，不是安全邊界；要硬性阻擋用 `permissions.deny`。同時改掉 C1 的暫時說明。

C1 先單獨開 PR 止血，由 lead 安排；C2 用同一個 worktree 接著做，不要等 C1 合入。

### Lead 審查 `423378477`（C1，2027-01-01）：通過，先單獨開 PR

- 四種來源都經過同一個判斷點；改寫保留並重新判定；警告不含條件與命令內容。
- 放行：請以 Bash（`run_in_background: true`）執行 `bash /tmp/lead-fix2/gh-ready.sh bash /tmp/lead-pr3/d405/run.sh > /tmp/lead-fix2/405.out 2>&1`。執行期間不要動 `D-405-swe-20262796` 這個 worktree。
- **C2 改在新的 worktree `/home/ubuntu/Workspace/oh-my-moda-wt/D-405-c2-swe-20262796`**（已從 C1 分出），內容照前一節。
- C2 另注意：`"if": null` 目前被 `Option<Value>` 解析成沒有設定，核准仍有效。條文中非字串（含 null）要略過該 hook 並警告，反序列化要能分辨「沒寫」與「寫了 null」，並加測試。

### Lead 審查 `348b8fcb4`（C2，2027-01-01）：通過

- 比對照條文；命中與「可核准」分開判斷，部分命中的複合命令只執行 hook、不核准，正是需要的安全行為。測試表涵蓋條文每一列，且都有對照。
- 補一個單元測試案例即可（不必另外送審）：`Read(a.txt)` 對 `/work/project/src/../a.txt` 要命中；`Read(src/**)` 對 `/work/project/src/../a.txt` 不命中。若不通過，表示路徑沒有正規化，停下回報。
- PR 等 C1 的 PR 合入 main 後再開；屆時 lead 會給放行指令。現在請接 D-413。

### Lead 審查 `c149599a6`（2027-01-01）：通過

C2 完成，等 C1 合入後由 lead 給放行指令。
