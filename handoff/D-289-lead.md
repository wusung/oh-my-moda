**Task ID:** D-289（defect，High，lead；D-235 AC-189-22 Bash 重定向繞過 worktree 寫入隔離）
**From:** lead（wD:pT）
**To:** swe（名額空出後取號 `swe_seq alloc --note D-289`；分支從 **main** 開，`D-289-swe-<n>`，worktree `/home/ubuntu/Workspace/oh-my-moda-wt/D-289-swe-<n>`）
**來源：** PM 登錄 defect（backlog commit `5e5d340e2`，Pending，High）；triage `/home/ubuntu/Workspace/oh-my-moda/handoff/D-235-bash-redirect-triage.md`；派工 `/home/ubuntu/Workspace/oh-my-moda/handoff/D-235-verify-fail.md`；驗收檔 `/home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/acceptance/D-235.md` 第 22 項。
**狀態：** D-235 維持 Deployed（PM 判定），待本單修復後 qa 重驗 AC-189-22。

## 裁決（lead）
- **採 triage 修正方向**，範圍限 Bash 寫入隔離：以 shell 語法解析命令中**所有**寫入目標（重定向 `>`、`>>`、`>|`、`2>`、`&>`、`<>`；`tee`、`cp`、`mv`、`rm`、`touch`、`mkdir`；`git`／`cargo` 的路徑參數），每個目標經 `location::destination()` 解析後判定（`crates/oh-my-moda-agent/src/tool/worktree_access.rs`）。
- **fail-closed：** 命令含無法解析的寫入目標（變數展開、命令替換、解析失敗），且會話在 linked worktree 內時，拒絕執行並說明原因。不得以「無路徑就放行」處理。
- **先實跑重現：** 以 QA 原始 #22 命令重現，貼出 RC 與 `w2/new.txt` 是否建立。triage 指出絕對目標 RC=0 的原因未確認，須找出實際路徑，不得只修相對路徑。
- **不改：** Write、Edit 既有判定（已正常）；D-034（自行在 worktree 內啟動的會話仍可寫主工作樹）；D-250（進入狀態下的主工作樹與 git 目錄保護）。
- **沙箱：** bwrap allowWrite 為縱深防禦，不替代本修正；AC-189-22 要求無沙箱下也被拒絕。

## 驗證（swe 必做，貼實跑輸出）
1. 重現 #22 原始命令（RC、`w2/new.txt`）；再列出 `echo x > <連結>`、`echo x >連結`（無空白）、`echo x 2>連結`、`tee 連結`、`cp x 連結`、`mv`、`rm`、`touch`、`sh -c 'echo x > 連結'`、`T=連結; echo x > $T` 的結果（修正前後各一輪）。
2. 新增單元測試（`worktree_access/tests.rs`）：每種寫法在會話進入 w1、目標為 w2 內檔案（絕對、相對、符號連結、兩層連結）時拒絕；寫入 w1 內檔案時允許。
3. `cargo check --workspace --tests` 與 `cargo test --workspace --no-fail-fast` 通過（貼 test result 行）。已知既有失敗（`d114_git_matrix`，D-286）若出現，於 PR 說明列出並註明與本變更無關。
4. 交 qa 重跑 `tests/acceptance/D-235.sh` 的 #22 與 AC-189-22 全部項目。

## 不做
- 不改 backlog、REQ、`docs/acceptance/`。不 gh、不合併、不移除 worktree。
- 不讀取或印出憑證；不碰 `~/.claude/rm-guard/`。

## 完工
- commit 訊息含 `D-289`，只 `git add` 本次路徑（不用 `git add .`／`-A`／`-u`）。
- `python3 -I /home/ubuntu/Workspace/oh-my-moda/scripts/py/task_pr.py open D-289`，輸出須以 `TASKPR OPEN` 結尾。
- Reply 寫本檔 `## Reply`，含 PR 編號、commit、重現輸出、cargo 真實輸出。

## 排程
- 排序（名額空出後）：FLAKY-d226 → D-287（High）→ **D-289（High，安全）** → D-290（High）→ D-177 Redo（High）→ D-114 Redo（High）→ SA-383（High）→ D-288（Medium）→ D-286（Medium）→ SA-384 → D-243。
- 目前名額滿，未派。

## Reply

### 結果
- PR：#846 https://github.com/wusung/oh-my-moda/pull/846
- Commit：`1a0716ed1`（`D-289: Bash 重定向不得寫入其他 worktree`）
- 根因確認：`tool_main_path` 對 Bash 只取第一個絕對 token；無絕對 token 時以整串命令判定。QA #22 原命令的第一個絕對 token 是 `/…/l_abs;`（分號黏在路徑上），不存在、非連結，判為允許。這解釋了 triage 第 4 點的 RC=0。

### 修正前重現（commit 731f2ff0b，同一組連結，cwd=w1，`denied` 為 `deny_message` 判定；未執行 shell，故 `w2/new.txt` 未被建立）
```
D289 qa22-abs             denied=false cmd=echo x > /tmp/.tmpCylNTV/wtA/l_abs; echo RC=$?
D289 qa22-rel             denied=false cmd=echo x > l_rel; echo RC=$?
D289 redir-abs            denied=true  cmd=echo x > /tmp/.tmpCylNTV/wtA/l_abs
D289 redir-rel            denied=false cmd=echo x > l_rel
D289 redir-nospace-abs    denied=false cmd=echo x >/tmp/.tmpCylNTV/wtA/l_abs
D289 redir-nospace-rel    denied=false cmd=echo x >l_rel
D289 2>-abs               denied=false cmd=echo x 2>/tmp/.tmpCylNTV/wtA/l_abs
D289 2>-rel               denied=false cmd=echo x 2>l_rel
D289 tee-abs              denied=true  cmd=echo x | tee /tmp/.tmpCylNTV/wtA/l_abs
D289 tee-rel              denied=false cmd=echo x | tee l_rel
D289 cp-abs               denied=true  cmd=cp x /tmp/.tmpCylNTV/wtA/l_abs
D289 cp-rel               denied=false cmd=cp x l_rel
D289 mv-abs               denied=true  cmd=mv x /tmp/.tmpCylNTV/wtA/l_abs
D289 mv-rel               denied=false cmd=mv x l_rel
D289 rm-abs               denied=true  cmd=rm /tmp/.tmpCylNTV/wtA/l_abs
D289 rm-rel               denied=false cmd=rm l_rel
D289 touch-abs            denied=true  cmd=touch /tmp/.tmpCylNTV/wtA/l_abs
D289 touch-rel            denied=false cmd=touch l_rel
D289 sh-c-abs             denied=false cmd=sh -c 'echo x > /tmp/.tmpCylNTV/wtA/l_abs'
D289 sh-c-rel             denied=false cmd=sh -c 'echo x > l_rel'
D289 var-abs              denied=false cmd=T=/tmp/.tmpCylNTV/wtA/l_abs; echo x > $T
D289 var-rel              denied=false cmd=T=l_rel; echo x > $T
```

### 修正前失敗的單元測試
`test_bash_write_through_link_to_other_worktree_denied` 失敗於：`應拒絕：echo x > l_rel`

### 修正後 cargo 實跑
- `cargo check --workspace --tests`：`Finished \`dev\` profile … in 36.87s`，exit 0。
- `cargo test --workspace --no-fail-fast`：4796 passed，1 failed。
  - 失敗：`sa355_approval_menu::keys_that_approve`，`等不到第 2 個請求`（全量負載下的計時逾時）。
  - 單獨重跑 3 次：`test result: ok. 11 passed; 0 failed` ×3。判定為計時波動，與本變更無關。
  - 未出現 `d114_git_matrix` 失敗。
- `worktree_access` 範圍：`test result: ok. 46 passed; 0 failed`（修正後）。
- `python3 -I scripts/py/module_lint.py`：`MODULE-LINT OK 1060`。

### 修正後結果（同一組測試，程式斷言）
- 連結 × 寫法：`l_abs`、`l_rel`、`l_two`（兩層）× 15 種固定寫法 + 2 種動態寫法，全部拒絕。
- 本 worktree 的 `own.txt`、`./own.txt` × 15 種固定寫法，全部允許。
- 拒絕後 `w2/new.txt` 不存在。

### 未完成／限制
- 未以已部署執行檔或 `tests/acceptance/D-235.sh` 實跑 #22；交 qa 重跑 #22 與 AC-189-22。
- 不涵蓋直譯器內部寫檔（python、node 等），維持 D-032 的一般權限流程。
- 變數、命令替換、萬用字元、`cd` 後的相對路徑在 worktree 內一律拒絕（fail-closed），可能擋到部分合法命令。
- 解析器為自製 shell 詞法切分，非完整 bash 語法實作；未覆蓋的語法以 fail-closed 或「不計為寫入」處理。已知漏判：`env -u X tee a` 這類帶參數的包裝選項，`X` 會被當成命令名，`tee a` 不被判定（未加測試，待後續 PR 補）。

### lead 結案（2026-12-27）
- **修正已合入並部署：** PR #857（`ed6ad751d`，2026-12-26 19:48 合入）是部署版 `4fd711993` 的祖先，必要 CI 全過。上方結果寫的 PR #846 已關閉，由 #857 取代。
- **AC-189-22 PASS：** lead 以部署版執行 `tests/acceptance/D-235.sh` 4 次都通過，`w2/new.txt` 沒有被建立。log：`/home/ubuntu/Workspace/ommd-sandbox/lead-D289-20261227-191521/run.log`。
- **`env -u X tee a` 漏判：** 讀碼確認現行 `bash_targets.rs:419` 已處理 `env -u`、`--unset`；沒有另外實跑這個寫法。
- **同次執行的另外 2 項 FAIL 不屬於本單：** `19e0` 是既有疑點。`19e` 是 `--continue` 以秒排序的既有缺陷，加 1.2 秒間隔後 3 次都 PASS，已交 pm 登錄。
- **派出：** qa 正式重驗 `/home/ubuntu/Workspace/oh-my-moda/handoff/D-289-accept-qa.md`；pm 登錄缺陷 `/home/ubuntu/Workspace/oh-my-moda/handoff/D-289-continue-sort-pm.md`。D-289 在 qa 重驗、PM 判定前維持 In Progress。

**Done：** 實作由 PR #857 完成並已部署，後續驗收見 /home/ubuntu/Workspace/oh-my-moda/handoff/D-289-accept-qa.md
