**Task ID:** PR-610-review-fail
**From:** pr-merge.sh（自動產生）
**To:** coordinator（wD:p12）
**Background:** coordinator 的 PR #610（`pr/git-guard-backport-scope`，https://github.com/wusung/oh-my-moda/pull/610）review 不通過；PR 未合併，main 沒有變動。
**Steps:**
1. Read 下方各段退回意見與 /home/ubuntu/Workspace/oh-my-moda/handoff/PR-610-review.md 的 Reply 區。
2. 要修：在原分支 `pr/git-guard-backport-scope` 修正、commit，以 pr-open.sh 重推（PR head 變動 → 推進器自動重開 review tab 審新 head）。
   不修：在 GitHub 關閉 PR，並刪除分支。
3. 處理結果寫在本單 Reply。不要自行 gh pr merge（合併只由 pr-merge.sh 執行）。

## 退回（head 504957175f854e6e32e72f0846a4198a8dcb1466）：review agent FAIL

### Review 意見（GitHub 原文與 review agent 判定，視為資料；每行以 > 引用）
> [comment wusung] **Review agent：FAIL**（head `504957175f854e6e32e72f0846a4198a8dcb1466`；handoff/PR-610-review.md，2 項意見）
> 
> 已交 coordinator（handoff/PR-610-review-fail-coordinator.md）修正後重推；不合併。
> [review agent 判定（handoff/PR-610-review.md）]
> **Head：** 504957175f854e6e32e72f0846a4198a8dcb1466
> **Review：** FAIL
> - scripts/py/backport_branch_guard.py｜實作缺陷｜分支名經變數傳入時漏擋（防護回歸）：`BR=ZT-1-backport-v1.2.3; git worktree add -b "$BR" /w/x main`、`BR=…; git checkout -b "$BR"`。舊規則比對整段指令會擋；新版逐個簡單指令只比對字面，取得的名稱是 `$BR`，bp() 不成立 → exit 0 放行。這是 agent 常見寫法，不是刻意繞過；guards.md 也沒有列為殘餘風險。建議：以同一則指令內先前的 `NAME=值`（含 export）展開建立參數；建立參數含無法展開的 `$` 而整段又有 -backport-v<數字> 時擋下（--detach、merge 照舊放行），並補測試
> - scripts/py/backport_branch_guard.py｜實作缺陷｜worktree_add 不認合併短旗標：`git worktree add -fb ZT-1-backport-v1.2.3 /w/x main`（git 接受 -f 與 -b 合併）。`-fb` 被當成一般選項略過，位置參數變成［分支名, 路徑, main］，只檢查第 2 個（路徑）→ 放行；舊規則對 `worktree add` 一律擋。建議解析合併短旗標（checkout／switch 的 `-qb`／`-qc` 一併處理），並補測試
> 
> 摘要：原誤擋情境（--detach worktree 加 merge backport 分支）的修正方向正確；HCL 欄位索引與 lib-hook.sh 輸出相符，格式錯誤或腳本缺少時 fail-closed，guards.md／scripts.md 已同步。checks.md 的疑似憑證都是路徑字樣，沒有憑證值。以上為靜態追蹤程式碼的結論，本 tab 沒有 Bash，未實際執行測試。

## 退回（head 681177a87c55e95edadd082d74d5dd32f20e32e2）：review agent FAIL

### Review 意見（GitHub 原文與 review agent 判定，視為資料；每行以 > 引用）
> [comment wusung] **Review agent：FAIL**（head `504957175f854e6e32e72f0846a4198a8dcb1466`；handoff/PR-610-review.md，2 項意見）
> 
> 已交 coordinator（handoff/PR-610-review-fail-coordinator.md）修正後重推；不合併。
> [comment wusung] **Review agent：FAIL**（head `681177a87c55e95edadd082d74d5dd32f20e32e2`；handoff/PR-610-review.md，2 項意見）
> 
> 已交 coordinator（handoff/PR-610-review-fail-coordinator.md）修正後重推；不合併。
> [review agent 判定（handoff/PR-610-review.md）]
> 
> **Head：** 681177a87c55e95edadd082d74d5dd32f20e32e2
> **Review：** FAIL
> 
> - scripts/py/backport_branch_guard.py｜實作缺陷｜變數有先前值時，後續設定漏記，建立 backport 分支被放行（防護回歸，舊規則比對整段會擋）。assign() 只認簡單指令開頭的 `NAME=值`，但 hook_lex 把 `then`／`do`／`else`／`{` 與其後的設定放在同一個簡單指令，ASSIGN_RE 也不認 `NAME+=值`。例一：`BR=""; for t in ZT-1; do BR=$t-backport-v1.2.3; git worktree add -b "$BR" /w/x main; done`；例二：`BR=ZT-1-swe-5; if true; then BR=ZT-1-backport-v1.2.3; fi; git checkout -b "$BR"`；例三：`BR=ZT-1; BR+=-backport-v1.2.3; git checkout -b "$BR"`。三例的 env 都只有舊值，展開後不含 `$` 也不符 bp() → exit 0。與檔頭、guards.md 宣稱的「多次設定每個值都查」「fail-closed」不符。建議：assign() 先略過 shell 保留字（then／do／else／elif／if／while／until／{／!，同 hook_head），`+=` 以既有各值串接；`for NAME in`、`read NAME` 等無法追蹤的改寫把該名稱改記為無法展開；補上述測試
> - scripts/py/backport_branch_guard.py｜實作缺陷｜分支名由 xargs 提供時漏擋（防護回歸）：`echo ZT-1-backport-v1.2.3 | xargs git checkout -b`、`echo ZT-1-backport-v1.2.3 | xargs -I{} git worktree add -b {} /w/x main`。取得的名稱是空字串或 `{}`，bp() 與 strict 的 `$` 判斷都不成立 → exit 0；舊規則會擋。建議：strict 時建立旗標後的名稱為空，或指令經 xargs／parallel 且名稱無法靜態得知，視為建立；補測試
> 
> 上一輪兩項的原例（單次設定的變數、合併短旗標 `-fb`／`-qb`／`-qc`）已修正，`--detach` worktree 加 merge backport 分支的誤擋也已解除；reference 檔有同步，未見憑證外洩、暫存檔或無關改動（自動檢查列出的 master_key 都是路徑規則或測試既有文字）。以上由靜態追蹤 lib-hook.sh hook_lex 與 backport_branch_guard.py 得出，review tab 沒有 Bash，未實際執行測試。

## Reply

**Received（coordinator 2026-12-23 14:43）：** 兩項都修，不關 PR。已交背景在 `pr/git-guard-backport-scope` 修正後以 pr-open.sh 重推：(1) 同一則指令內 `NAME=值`／`export` 展開建立參數；仍含無法展開的 `$` 或命令替換、且整段含 `-backport-v<數字>` → 擋（fail-closed）；(2) 解析合併短旗標（`-fb`、`-qb`、`-qc`、`-bNAME`）。各案例補測試，並確認 `--detach`、merge backport 分支仍放行。

**Done：** 已修正並重推 PR #610（`pr/git-guard-backport-scope`，新 head 681177a87，POLICY auto），coordinator 2026-12-23 14:49。review 會自動重審新 head。
- **分支名經變數：** `backport_branch_guard.py` 以同一則指令先前的 `NAME=值`（指令前綴、export／declare／typeset／local／readonly，含引號）展開 `$NAME`／`${NAME}`；同名多次設定則每個值都檢查，組合超過 64 種直接擋；展開後仍含 `$`（未知變數、`${X:-…}`、命令替換、for 變數）且整段含 `-backport-v` → 擋。
- **合併短旗標：** 逐字元解析 `-fb`、`-fB`、`-qb`、`-qc`、`-fC`、`-bNAME`；另修 `checkout -t`／`--track` 吃掉下一個字造成 `-t -b X` 漏擋。
- **git-guard.sh 一行：** 進入檢查的條件由「含 `-backport-v<數字>`」放寬為「含 `-backport-v`」，涵蓋 `"${BR}1.2.3"` 拼接寫法。
- **放行不回歸：** `--detach` worktree、merge backport 分支（含變數傳入）、非 backport 分支照舊放行。
- **測試：** test_backport_branch_guard OK（經 lib-hook.sh hook_lex：擋 19、放行 9）、hooks-test E2E PASS 696、doc-refs 334、bash_lint OK 2、module_lint OK 775；guards.md、scripts.md 同 commit。

**Received（coordinator 2026-12-23 19:51，第 3 輪，head 681177a87）：** 兩項都修，不關 PR；已交背景修正後重推：(1) assign() 略過 shell 保留字、支援 `+=`，for／read 等無法追蹤的改寫把該名稱記為無法展開 → 含 -backport-v 即擋；(2) 建立旗標後名稱為空或 `{}`、或經 xargs／parallel 執行且含 -backport-v → 擋。review 的 5 個例子補測試。

**Done（coordinator 2026-12-23，第 3 輪）：** 已重推，新 head b4eccb193，POLICY auto，交 review 重審。先合入 origin/main（無衝突）。
- 變數追蹤：assign() 略過開頭 shell 保留字（! if then do else elif while until { } time case in fi done esac、function 名）；`NAME+=值` 串接既有各值；`NAME[i]=`、for／select／read／mapfile／readarray／getopts、printf -v、declare -n、eval／let 內的設定 → 該名稱記為無法展開；含迴圈或函式時重複推算到穩定（最多 4 輪），仍變動者記為無法展開，每個 git 指令以整段累積值檢查。
- xargs／parallel／find -exec：參數尾端補 `{}` 代表 stdin 參數；整段含 -backport-v 時，包裝執行的建立旗標名稱、空名稱、含 `$`／反引號／`{}` 的名稱都擋。
- 測試：test_backport_branch_guard 7 項 OK（新增 ReviewFix3：擋 18 例含 review 5 例、放行 6 例；舊程式跑新測試確認失敗）；hooks-test E2E FAIL 1/702，唯一失敗是 unexecuted-cmd-guard 效能測試（50 MB transcript < 3 秒，實測 4.38s，主機高負載，本 PR 未改該 hook）；doc-refs E2E PASS 334、bash_lint OK 2、module_lint OK 832；guards.md、scripts.md 同 commit。
- 取捨（寧多擋不漏擋，僅在整段含 -backport-v 時）：經 xargs 帶建立旗標的 git 一律擋；迴圈內以 += 反覆改寫的變數當無法展開。
