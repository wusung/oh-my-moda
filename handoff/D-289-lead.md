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
（待派出。）
