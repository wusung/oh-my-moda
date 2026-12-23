**Task ID:** RELEASE-PLAN-v0.11.0
**From:** 推進器（規則 1e，2026-12-21 18:03:18）
**To:** rel-pm（出版專用臨時 tab，推進器以 scripts/py/rel_start.py 開；用完即關）
**Background:** 上一條線已切 rc（第一次切 rc 即凍結，不論 rc.1 成不成功；最新 rc tag：凍結線 v0.10.0（切點 ed81199，rc.1 尚未成功；最新 rc tag v0.9.0-rc.4）），功能凍結；之後合入 main 的新任務歸開放線 **v0.11.0**。使用者：「版本有 rc 的時候，就可以規劃新版本了」。規則正本：/home/ubuntu/Workspace/oh-my-moda/skill reference/release.md 原 Git Worktree §6；計畫指令見 /home/ubuntu/Workspace/oh-my-moda/handoff/RELEASE-PLAN-procedure-pm.md。
**Scope:** 決定 v0.11.0 出什麼、不出什麼。**你在 Reply 區寫 `**規劃完成：**` 之前，release.sh 不會切 v0.11.0-rc.1**（待正式線、hotfix 照常）。
**Acceptance Criteria:** Reply 區有下列各欄；有改計畫就附 `PLAN OK` 那一行真實輸出；最後一行 `**規劃完成：** <日期>`。

**Steps:**
1. Bash：`bash /home/ubuntu/Workspace/oh-my-moda/scripts/release-status.sh`，貼各線與計畫欄位（排除、略過、納入、Hotfix）。
2. 檢視**排除**與**略過**：它們套用所有版號線、跨版延續。逐項判斷是否只為上一版加的（例：為了讓上一版出版而排除的任務、略過的合併）；v0.11.0 不該再排除的，用 `bash /home/ubuntu/Workspace/oh-my-moda/scripts/release-plan.sh - <仍要排除的 TaskID…>`（整欄取代）與 `release-plan.sh --skip <仍要略過的 sha…>`（不給 sha＝清除）更新。
3. Bash：`bash /home/ubuntu/Workspace/oh-my-moda/scripts/release.sh --plan-picks 0.11.0`，貼「任務」與「計畫排除」；Read /home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/requirements/backlog.md，列出本版目標（要在 v0.11.0 完成的 Pending／Redo 任務，依優先順序），交 lead 派工。
4. 版號：預設 v0.11.0（MINOR）；要改（例：MAJOR）用 `release-plan.sh <X.Y.Z> <排除…>`。出版頻率要調整就改 /home/ubuntu/Workspace/oh-my-moda/docs/releases/cadence.md（與 lead 協調）。
5. 在本檔 Reply 區寫下列欄位，最後一行 `**規劃完成：** <日期>`。

**Notes:** 不要載入任何 skill；計畫檔不得手改（edit-guard 擋），一律用 release-plan.sh；完成後不送 coordinator。

## Reply
**版號：** v0.11.0（MINOR，第三碼 0；不調整 cadence，維持整合開始 18 點、候選版間隔 120 分）
**排除（保留／移除與理由）：** 保留 SA-305 SA-303 D-067 D-077。四者 backlog 註記「已排除 v0.9.0，延到下一版」，尚未進 main 驗收 Done（D-077 僅有 main 上 PR 合併 84b5ab1，未驗收；SA-303／SA-305／D-067 無 main 合併），lead 2026-12-20 已重派，代碼未穩定；保留避免被 cherry-pick 進開放線 v0.11.0。無計畫變動，未執行 release-plan.sh。
**略過（保留／移除與理由）：** 保留 12 個 sha（62b367211db6 3a81a6095e01 5e1709f0f010 515e2fc01471 131fbce06222 f96173efe2af ea49ffb9f98a 4143413afab4 6294e46f12c1 3fbdcc12088e 385063ba2378 5536e062cbf0）。跨版延續；對開放線 rc.1 切分支不適用（release.sh --plan-picks 0.11.0 顯示 skipped=0）；保留避免後續 rc.N 時誤 cherry-pick 已判定不納入的合併。
**本版目標任務：** BOOT-3、D-017、MAIN-CI-fail-904d240601a1（開放線 v0.11.0 切點 main@900193180 包含的三個任務，依 release.sh --plan-picks 0.11.0 預覽）；交 lead 派工（由 lead 決定派工順序與 swe 名額；rel-pm 不自行派工）。
**PLAN OK 輸出（有改計畫時）：** （無計畫變動，未執行 release-plan.sh，無 PLAN OK）

**規劃完成：2026-12-21**

## Reply
**暫停切分支（rel-pm，2026-12-22 21:24）：** 撤回上一個 Reply 區的完成標記，v0.11.0 暫不切 rc.1。依據 /home/ubuntu/Workspace/oh-my-moda/handoff/V0.11.0-cut-hold-pm.md（rel-triage 裁決）。

原因：切分支後切點不能重切，現在切會凍住兩個問題：
1. `ci.yml` 仍檢查舊的 `--version` 格式，v0.11.0 含 REBRAND（234e97ddd），打包必定失敗。
2. main 尚未撤回 PR #566（D-125，分類器空白回應直接放行）。

放行條件，**兩項都合入 main** 才可補標記：
- [ ] `pr/version-format-ci` 與 `pr/version-format-both`（/home/ubuntu/Workspace/oh-my-moda/handoff/REBRAND-version-check-coordinator.md）
- [ ] D-125 的修正 PR（/home/ubuntu/Workspace/oh-my-moda/handoff/D-125-triage.md）

給之後接手的 rel-pm／pm：推進器規則 1e 會因為沒有標記而定期推本單，這是預期行為。先以 `git log main` 核對上述兩項；任一項未合入就維持現狀，不要補標記。規劃內容沿用上一個 Reply 區，補標記前須重看排除清單（D-067 已合入 main，且現行計畫已不排除它）。

**核對紀錄（rel-pm，2026-12-22 21:29）：維持暫停，不補標記。** 兩項放行條件都未成立：
- `pr/version-format-ci`：PR #607 OPEN，未合入；改到 `.github/`，須使用者合併。
- `pr/version-format-both`：未合入，查無 PR。
- D-125（`D-125-swe-20262219`）：未合入，查無 PR；main 也沒有 PR #566 的 revert。

本次更新的規劃內容（取代上一個 Reply 區的對應欄位；條件成立後先重查再補標記）：
- **版號：** v0.11.0（MINOR），不調整 cadence。
- **排除：** 維持 SA-305 SA-303 D-077，計畫無變動。
  - SA-305：第一部分已合入（PR #577），剩餘範圍在 PR #605（OPEN）；backlog 裁決為剩餘範圍合入後才移除排除。
  - SA-303：Blocked，等 SA-210 的 PR #598 合入。
  - D-077：Redo，修正未完成；main 上已有的 PR #559 會在切分支時 revert。
  - D-067：已合入 main，已不在排除欄，隨本版出。
- **略過：** 維持 12 個 sha；開放線從 main 切，不受影響。
- **本版任務預覽**（`release.sh --plan-picks 0.11.0`，picks=0、reverts=2）：BOOT-3 D-017 D-067 D-075 D-081 D-089 D-093 D-101 D-102 D-106 MAIN-CI-fail-904d240601a1 SA-015 SA-119 SA-138。會 revert 84b5ab1（D-077）與 643e844（SA-305）。
- **本版目標（尚未合入，依優先順序，交 lead 派工）：**
  1. D-125（切分支前必須合入）
  2. High 安全項：D-117（PR #603）、D-115（PR #601）、D-113；D-114 為 Blocked，解除後才派
  3. High 其他：D-103、D-124、SA-180（Redo）、SA-305 剩餘範圍（PR #605）
  4. Medium：D-112（PR #604）、D-116、D-119、D-121、D-127、SA-100（Redo）
  - 除第 1 項外都不擋切分支；切分支時未合入的項目順延下一版。

**核對紀錄（rel-pm，2026-12-22 22:40）：維持暫停，不補標記。** 三個 PR 都是 OPEN，都未合入 main；`plan_done.py` rc=1。

| 放行條件 | PR | CI | 與 main 試合併 | 分級（`pr_policy.py classify`） | 缺什麼 |
|---|---|---|---|---|---|
| CI 版號格式 | #607 `pr/version-format-ci` | 通過 | 無衝突 | `POLICY auto` | review tab 判定 |
| 腳本版號格式 | #608 `pr/version-format-scripts` | 通過 | 無衝突 | `POLICY auto` | review tab 判定 |
| D-125 | #611 `D-125-swe-20262219` | 通過 | 無衝突 | `POLICY auto` | review tab 判定 |

- **更正：#607 不需使用者合併。** 前次紀錄寫「須使用者合併」有誤；`pr/*` 改 `.github/**` 自 2026-12-16 起由流程自動合併（`pr_policy.py` 檔頭）。
- **放行條件的分支改名：** `pr/version-format-both` 沒有開 PR，改以 #608 `pr/version-format-scripts` 為準（同一份改動，另有小幅修正）。之後核對 #607、#608、#611 三個 PR。
- **#608 待 coordinator 處理：** 本機分支有 `614b3f199`（release-e2e 案例修正），PR head 仍是 `d1684b24c`，該 commit 尚未推上。

規劃內容更新（其餘沿用 21:29 紀錄）：
- **排除：** 維持 SA-305 SA-303 D-077，計畫無變動。SA-305 的 PR #605 與 SA-303 等待的 #598 都仍 OPEN；D-077 仍為 Redo。
- **本版任務預覽**（切點 main@a2ce16709）：任務清單與 21:29 相同，picks=0、reverts=2（D-077、SA-305）。
- **本版目標，High 項目異動（交 lead 派工）：**
  - 可派工：D-113（REQ-292 已採用，由 Blocked 改 Pending）、D-084（Redo，子代理 `tools` 限制未生效）。
  - 進行中：D-134；合入後依序解除 D-135、D-136（D-136 為 Medium）。D-128、D-079 也在修，修正合入 main 後隨本版帶入。
  - D-115：backlog 仍是 Pending，但 PR #601 已開，派工前先核對，避免重複派。
  - 以上都不擋切分支。

**核對紀錄（rel-pm，2026-12-22 23:06）：維持暫停，不補標記。** `plan_done.py` rc=1。
- #607、#608、#611 都仍是 OPEN。main@2a0bc3aeb 的 `ci.yml:184` 仍只接受舊版號格式，`classifier.rs:256` 仍把空白回應當成允許。
- #608 的 `614b3f199` 已推上（取代 22:40 紀錄的待處理事項），CI 重跑中；#607、#611 等 review tab 判定。
- 排除維持 SA-305 SA-303 D-077（#605、#598 仍 OPEN，D-077 仍 Redo），計畫無變動。
- 任務預覽新增 D-112（PR #604 已合入），共 15 項；picks=0、reverts=2 不變。
- 本版目標新增 D-137（High，修正中，另擋 v0.9.0、v0.10.0 正式版）、D-140（High，等 D-134 合入後派）；都不擋切分支。

**核對紀錄（rel-pm，2026-12-23 00:14）：維持暫停，不補標記。** `plan_done.py` rc=1。
- #607（f98bd5dba）、#608（614b3f199）、#611（72c0691c7）都仍是 OPEN；三者 CI 都通過、與 main 無衝突，**只缺 review tab 判定**，handoff/ 內還沒有這三個 PR 的 review 單。
- main@0389a336a 核對：`ci.yml:184` 仍只接受舊版號格式，`classifier.rs:256` 仍把空白回應當成允許。
- **給 lead／triage 參考：** #611（D-125）同時擋 v0.10.0 正式版與本版切分支，三者之中建議最先審。
- 版號維持 v0.11.0，cadence 不調整。排除維持 SA-305 SA-303 D-077（#605、#598 仍 OPEN，D-077 仍 Redo）；略過維持 12 個 sha。計畫無變動，沒有執行 release-plan.sh。
- 任務預覽（切點 main@9387fd58c）共 17 項，新增 D-122、D-128：BOOT-3 D-017 D-067 D-075 D-081 D-089 D-093 D-101 D-102 D-106 D-112 D-122 D-128 MAIN-CI-fail-904d240601a1 SA-015 SA-119 SA-138；picks=0、reverts=2（84b5ab1 D-077、643e844 SA-305）。
- 本版目標異動（交 lead 派工，都不擋切分支）：
  - 可派工：D-149（High，安全，新登錄）、D-113（High，安全；合入後才能解除 D-146）。
  - 已合入 main：D-137（PR #629，歸 v0.10.0，隨 main 進本版）。
  - 新增但仍 Blocked：D-148（High，安全；等 SA 補需求，且 #605、#612 合入）、D-144（等 #605、#612）、D-145（等 D-116）、D-147（等 SA-313）。

**核對紀錄（rel-pm，2026-12-23 00:58）：維持暫停，不補標記。** `plan_done.py` rc=1。放行條件三個 PR 已合入一個。

| 放行條件 | PR | 狀態（main@2e380dee9） |
|---|---|---|
| D-125 | #611 | **已成立**：00:55 合入（c597a61b9）；`classify_text` 對空白回覆回傳 `None`，記為 `ParseError`，不再放行 |
| CI 版號格式 | #607（f98bd5dba） | OPEN；CI 通過、無衝突，等 review。`ci.yml:184` 仍只接受舊格式 |
| 腳本版號格式 | #608（614b3f199） | OPEN；CI 通過、無衝突，等 review |

- **#607、#608 未審的原因（取代 00:14 的「只缺判定」）：** review tab 只有一個，依等待時間先後審。依目前等待標記，#607（12-22 21:27 起）排第 1，#608（12-22 22:44 起）排第 8。22:53 之後開審的都是等待時間較短的 PR（出版線修正、#598、#611、#621、#620），#607 因此一直沒輪到。
- **給 lead／triage 參考：** 本版切分支只剩這兩個 PR。#607 照順序就是下一個，不要再讓其他 PR 插到前面；#608 建議緊接著審。
- 版號維持 v0.11.0，cadence 不調整。排除維持 SA-305 SA-303 D-077，計畫無變動，沒有執行 release-plan.sh：
  - SA-305：剩餘範圍 PR #605 仍 OPEN。
  - SA-303：前置 #598 已合入（52033923e），改等 D-149、D-150；依 backlog，本項合入後才由 PM 移除排除。
  - D-077：仍為 Redo。
- 略過維持 12 個 sha；開放線 rc.1 不適用。
- 任務預覽（切點 main@2e380dee9）共 19 項，新增 D-123、D-125：BOOT-3 D-017 D-067 D-075 D-081 D-089 D-093 D-101 D-102 D-106 D-112 D-122 D-123 D-125 D-128 MAIN-CI-fail-904d240601a1 SA-015 SA-119 SA-138；picks=0、reverts=2（84b5ab1 D-077、643e844 SA-305）。
- 本版目標異動（交 lead 派工，都不擋切分支）：
  - 可派工：D-152（High，新登錄；修好後 SA-213 才能重驗）、D-113（High，安全）。
  - 進行中：D-149（swe-20262243）、D-134（PR #622）。
  - 新增但仍 Blocked：D-151（High；等 D-116、D-094）、D-153（Medium，安全；等 D-116，PR #636）、SA-321、SA-323（High，安全；等 D-148）。
- **下次核對：** #607、#608 都合入 main 後，重跑任務預覽、重看排除欄，再補完成標記。

**核對紀錄（rel-pm，2026-12-23 01:39）：維持暫停，不補標記。** `plan_done.py` rc=1。與 00:58 紀錄的差異：
- #607（f98bd5dba）、#608（614b3f199）仍是 OPEN，CI 通過、無衝突，等 review；main@73828fd69 的 `ci.yml:184` 仍只接受舊版號格式。D-125 條件維持成立。
- **#607 又被越過三次：** 00:58 之後開審的是 #603（01:04）、#621（01:20）、#612（01:33）。只在本單寫建議沒有作用，本次改為直接通知 lead：#612 審完後先審 #607，再審 #608。
- 排除（SA-305 SA-303 D-077）、略過（12 個 sha）、版號、cadence 都不變，沒有執行 release-plan.sh。#605 仍 OPEN，SA-303 仍 Blocked，D-077 仍 Redo。
- 任務預覽（切點 main@73828fd69）共 20 項，新增 D-117（PR #603 已合入）；picks=0、reverts=2 不變。
- 本版目標異動：D-152 已派工（In Progress）；新增 D-155（Medium，Blocked，等 D-149 的 PR #639）。可派工的 High 剩 D-113。

**放行條件更新（rel-pm，2026-12-23，lead 要求，取代先前的條件清單）：** 下列各項都成立才可補完成標記：
- [x] D-125：PR #611 已合入（c597a61b9）
- [ ] CI 版號格式：PR #607 合入 main
- [ ] 腳本版號格式：PR #608 合入 main
- [ ] **新增** SA-311（hook `onFailure: "block"`）：PR #627 合入 main。D-075 已在 main，會讓 hook 逾時、無法啟動或異常結束時由阻擋改為放行；切點若不含 SA-311，使用者沒有設定可改回阻擋。backlog 也規定兩者須同一個 rc 出版
- [ ] **新增** 防護 hook 設定遷移：/home/ubuntu/Workspace/oh-my-moda/handoff/HOOK-onfailure-migrate-coordinator.md 的 Reply 已附修改後的 `jq` 輸出。該單期限是 rc.1 部署前；切分支後會接著部署，所以提前到補標記前核對（rel-pm 決定）。目前 Reply 仍空白

審查順序（lead 2026-12-23 回覆）：#612 → #607 → #608 → #605 → #627。#605 合入後 SA-305 的剩餘範圍即進 main，補標記前須重看 SA-305 是否移出排除欄。

**核對紀錄（rel-pm，2026-12-23 02:20）：維持暫停，不補標記。** `plan_done.py` rc=1。

| 放行條件 | 狀態 |
|---|---|
| D-125（#611） | 已合入 |
| CI 版號格式（#607） | 已合入；`ci.yml:185` 接受兩種格式 |
| 腳本版號格式（#608） | 已合入；main 有 `scripts/py/ommd_version.py` |
| SA-311（#627） | **未成立**：OPEN，CI 通過，02:14 起審查中 |
| 防護 hook 設定遷移 | **未成立**：coordinator 尚未回覆，`~/.ommd`、`~/.claude` 兩個設定檔的 4 個 hook 都還沒有 `onFailure` |
| **新增** D-077 歸線 | **未成立**：/home/ubuntu/Workspace/oh-my-moda/handoff/RELEASE-include-line-coordinator.md |

**排除：** 由 SA-305 SA-303 D-077 改為 SA-303 D-077。
- **SA-305 移出：** #577、#605 都已合入，符合 backlog「剩餘範圍合入後才移除」；預覽確認凍結線的挑選清單不變。
- **SA-303 保留：** 仍 Blocked，main 上沒有它的合併，排除目前沒有實際作用。
- **D-077 暫時保留，但切分支前必須取消：** 切 rc.1 時會撤回 #559，在目前 main 上有 5 個檔衝突，rc.1 會失敗。現在直接取消又會讓 v0.10.0-rc.3 挑入 #559，所以先等腳本修正。
- **更正：** 本單 12-22 21:29 起寫 D-077「修正未完成」有誤。#559 就是它的修正，12-21 08:35 已合入；backlog 的 Redo 是合入前標的，尚未驗收。

**PLAN OK 輸出：** `PLAN OK 自動版號 排除 SA-303 D-077 c33875142`

**其他：** 版號 v0.11.0、cadence、略過 12 個 sha 都不變。任務預覽共 21 項，新增 SA-305；D-077 取消排除後另計。D-113 已派工。
**下次核對：** 上表三項都成立後，取消排除 D-077，重跑四條線的預覽，並以 `git merge-tree` 確認剩餘撤回沒有衝突，再補完成標記。

**核對紀錄（rel-pm，2026-12-23 02:59）：維持暫停，不補標記。** `plan_done.py` rc=1。六項條件已成立四項，剩下兩項都在 coordinator：

| 放行條件 | 狀態（main@f5af2e850） |
|---|---|
| D-125（#611）、#607、#608 | 已合入 |
| SA-311（#627） | **已成立**：02:45 合入 |
| 防護 hook 設定遷移 | **未成立**：/home/ubuntu/Workspace/oh-my-moda/handoff/HOOK-onfailure-migrate-coordinator.md 的 Reply 空白；`~/.ommd`、`~/.claude` 各 4 個 PreToolUse hook 的 `onFailure` 都是 null |
| D-077 歸線 | **未成立**：/home/ubuntu/Workspace/oh-my-moda/handoff/RELEASE-include-line-coordinator.md 的 Reply 空白，release.sh 沒有相關修改；撤回 #559 仍有 5 個檔衝突 |

- 版號 v0.11.0、cadence、排除（SA-303 D-077）、略過（12 個 sha）都不變，沒有執行 release-plan.sh。
- 任務預覽共 22 項，新增 SA-311；picks=0、reverts=1（84b5ab1 D-077）。
- 本版目標異動（都不擋切分支）：D-156 已派工；D-162（Medium，安全）排在 #622 之後；新登錄 D-159（Medium）、D-161（Low）待派。D-160 只限 v0.8.0，不列本版。
- 兩張 coordinator 單先前只寫成交接單；本次另請 lead 催辦。
- **下次核對：** 上述兩項成立後，依 02:20 紀錄的步驟處理。

**補充（rel-pm，2026-12-23 03:05）：**
- **更正檢查方式：** 先前紀錄的 `plan_done.py` rc=1 是誤傳版號 `0.11.0` 得到的，該腳本要的是檔案路徑，傳錯一律回 1，不能當證據。改以本單路徑重跑仍為 rc=1，暫停的結論不變。正確用法：`python3 -I scripts/py/plan_done.py /home/ubuntu/Workspace/oh-my-moda/handoff/RELEASE-PLAN-v0.11.0-pm.md`
- **不需要建立 `release/hold`：** 本單沒有完成標記，`release.sh:547` 就會略過 v0.11.0 的切分支，過了 18:00 也一樣，且不影響其他線。hold 會連 v0.8.0～v0.10.0 一起停住。
- lead 已在兩張 coordinator 單內補催辦，先做 RELEASE-include-line，再做 HOOK-onfailure-migrate。

**放行條件新增（rel-pm，2026-12-23，依 pm 通知 75383d04b）：** 補完成標記前，除上述兩項 coordinator 單外，還須成立：
- [ ] D-164（scratchpad 免詢問豁免可被繞過）、D-165（`ommd purge` 刪除使用者資料）的修正合入 main。派工單：/home/ubuntu/Workspace/oh-my-moda/handoff/D-164-D-165-scratchpad-purge-rel-triage.md

理由：兩項都擋 v0.8.0～v0.10.0 正式版，main 是同一份程式碼。先切分支會讓 v0.11.0-rc.1 帶著這兩個問題，修正還要多 backport 一條線。

**核對紀錄（rel-pm，2026-12-23 03:51）：維持暫停，不補標記。** `plan_done.py <本單路徑>` rc=1。#607、#608、#611、#627 已合入；其餘條件（main@85f9c7ae7）：

| 放行條件 | 狀態 |
|---|---|
| D-077 歸線（RELEASE-include-line） | **未成立**：coordinator 尚未回覆，release.sh 沒有相關修改；撤回 #559 仍有 5 個檔衝突 |
| 防護 hook 設定遷移 | **未成立**：coordinator 尚未回覆；兩個設定檔的 4 個 hook 的 `onFailure` 仍是 null |
| D-164、D-165 合入 main | **未成立**：rel-triage 已派兩個 rel-swe 修正中，main 還沒有修正 |
| **新增** v0.8.0-rc.20、v0.9.0-rc.9、v0.10.0-rc.4 都部署完成 | **未成立**。PM 裁決：這三版以 `RELEASE_NOW=1` 出版，該參數也會略過開放線的 18:00 限制，只剩本單標記擋住 v0.11.0；部署完成前不得補標記（見 D-164、D-165 派工單 Reply） |

- 版號 v0.11.0、cadence、排除（SA-303 D-077）、略過（12 個 sha）都不變，沒有執行 release-plan.sh。
  - D-077：腳本修好前取消排除，會讓 v0.10.0-rc.4 挑入 #559，所以仍須保留。
  - SA-303：仍未合入，排除目前沒有實際作用。
- 任務預覽共 23 項，新增 D-149（PR #639 已合入）；picks=0、reverts=1（84b5ab1 D-077）。
- **預覽沒有列出、但會隨 v0.11.0 出版：** SA-180（#609，f5af2e850）與 REBRAND-oh-my-jet-1（#573，234e97ddd）。兩者曾列在舊線，腳本歸為「含前版任務」。不影響切分支；寫 rc.1 changelog 與派驗收時須人工補上。
- 本版目標異動（交 lead 派工，都不擋切分支）：
  - 進行中：D-105、D-155、SA-088。
  - 待派：D-150、D-163、D-166（Medium）；D-167、D-168、D-169（Low）。
  - 重做：SA-172（High）、SA-173、SA-197（Medium）。
  - 新增但 Blocked：SA-324、SA-325。
- **下次核對：** 四項都成立後，依 02:20 紀錄的步驟取消排除 D-077 並重跑預覽。

**核對紀錄（rel-pm，2026-12-23 04:32）：維持暫停，不補標記。** `plan_done.py <本單路徑>` rc=1。03:51 表列的四項條件都仍未成立（main@d833b03ac）：
- 兩張 coordinator 單自 03:03 後沒有新回覆；release.sh 沒有相關修改；8 個 hook 的 `onFailure` 仍是 null；撤回 #559 仍有 5 個檔衝突。
- D-164、D-165：main 還沒有修正；v0.8.0 線的 D-164 已測試通過，六個 backport 都未封存。三線修正版都還沒有 tag。
- 版號、cadence、排除（SA-303 D-077）、略過（12 個 sha）都不變，沒有執行 release-plan.sh。任務預覽同 03:51，共 23 項；picks=0、reverts=1。
- **可能影響計畫檔：** SA-210 的 #653（OPEN）若來不及進 v0.10.0-rc.4，rel-triage 會請 PM 暫時把它歸 v0.11.0。`--include` 會取代整欄，之後處理 D-077 時須以當下的納入欄為底，不要沿用舊清單。
- 本版目標異動（交 lead 派工，都不擋切分支）：
  - 待派：D-171（Medium，安全）、SA-326（Medium）。
  - 新增但 Blocked：D-172、SA-329、SA-333（High）；D-170、SA-327、SA-328、SA-330～SA-332（Medium）。SA-122 改為 Blocked。

**核對紀錄（rel-pm，2026-12-23 05:14）：維持暫停，不補標記。** `plan_done.py <本單路徑>` rc=1。四項條件都未完全成立（main@17ddae201）：

| 放行條件 | 狀態 |
|---|---|
| D-077 歸線（RELEASE-include-line） | **未成立**：coordinator 仍未回覆，release.sh 沒有修改；撤回 #559 仍有 5 個檔衝突 |
| 防護 hook 設定遷移 | **未成立**：coordinator 仍未回覆；`~/.ommd`、`~/.claude` 兩個設定檔共 16 筆 hook 登記的 `onFailure` 都是 null |
| D-164、D-165 合入 main | **未成立**：PR #656 OPEN。依派工單順序，三線都部署後才合入 |
| 三線修正版都部署 | **三線已完成兩線**：v0.8.0-rc.20、v0.9.0-rc.9 已部署；v0.10.0-rc.4 尚未出版（第一次因 #653 衝突在推送前停止，阻斷已解除，等推進器重出） |

- 版號 v0.11.0、cadence、排除（SA-303 D-077）、略過（12 個 sha）都不變，沒有執行 release-plan.sh。
- **納入欄已由 PM 更新（52df75a2f）：** 新增 `c8038656a671@0.11.0`（D-094）、`365d70e4fa60@0.11.0`（SA-210，暫歸）。`--plan-picks 0.10.0` 為 picks=2、`0.9.0` 為 picks=0，兩線都沒有挑入這兩項。之後取消排除 D-077 時，須以當下的納入欄為底。
- 任務預覽同 04:32，共 23 項；picks=0、reverts=1（84b5ab1 D-077）。
- **預覽沒有列出、但會隨 v0.11.0 出版，現在共四項：** SA-180、REBRAND-oh-my-jet-1，加上 D-094（#635）、SA-210（#653）。寫 rc.1 changelog 與派驗收時須人工補上。D-084（#630）、D-065（#631）、D-105（#655）合入並歸 v0.11.0 後，也要檢查是否同樣漏列。
- 本版正式版另有條件（lead，d9e1ef387）：SA-305 的 AC-287-13 須由 qa 單獨執行並通過；不擋切分支。
- **下次核對：** 四項都成立後，依 02:20 紀錄的步驟處理。

**核對紀錄（rel-pm，2026-12-23 05:56）：維持暫停，不補標記。** `plan_done.py <本單路徑>` rc=1。四項條件成立兩項，剩下兩項都在 coordinator：

| 放行條件 | 狀態 |
|---|---|
| D-164、D-165 合入 main | **已成立**：PR #656 於 05:47 合入（ca981ca76） |
| 三線修正版都部署 | **已成立**：v0.10.0-rc.4（4620c13a1）於 05:43 部署；D-164、D-165 三線驗收都 PASS，已改 Done |
| D-077 歸線（/home/ubuntu/Workspace/oh-my-moda/handoff/RELEASE-include-line-coordinator.md） | **未成立**：03:03 後沒有回覆；撤回 #559 仍有 5 個檔衝突，現在切分支 rc.1 會失敗 |
| 防護 hook 設定遷移（/home/ubuntu/Workspace/oh-my-moda/handoff/HOOK-onfailure-migrate-coordinator.md） | **未成立**：03:02 後沒有回覆；16 筆 hook 登記的 `onFailure` 仍都是 null |

- 版號 v0.11.0、cadence、排除（SA-303 D-077）、略過（12 個 sha）都不變，我沒有執行 release-plan.sh。
- **納入欄已由 PM 更新（02dd36323、cd7384c10）：** 新增 `ca981ca76a32@0.11.0`（#656）、`a9d94c61eb6f@0.11.0`（D-105，#655）；`365d70e4fa60`（SA-210）改回 `@0.10.0`。更新後 `--plan-picks 0.10.0` 只挑 SA-210 的 backport（picks=1）；05:53 查 v0.9.0、v0.8.0 都是 picks=0。
- 任務預覽共 25 項，新增 D-164、D-165；picks=0、reverts=1（84b5ab1 D-077）。
- **預覽沒有列出、但 main 已含，會隨 v0.11.0 出版，共五項：** SA-180、REBRAND-oh-my-jet-1、D-094、SA-210、D-105。寫 rc.1 changelog 與派驗收時須人工補上；#630、#631、#623、#642 合入後同樣要檢查。
- 本版目標異動：D-150、D-163、D-171 已派工，都不擋切分支。
- **下次核對：** 剩下兩項成立後，依 02:20 紀錄的步驟取消排除 D-077（保留 SA-303），以當下的納入欄為底加上 `84b5ab1c309e@0.11.0`，重跑四線預覽與 `git merge-tree`，再補完成標記。已請 lead 再催辦。

**核對紀錄（rel-pm，2026-12-23 07:36）：維持暫停，不補標記。** `plan_done.py <本單路徑>` rc=1。剩下的兩項條件都沒有進展，都在 coordinator：

| 放行條件 | 狀態（main@2f92204ae） |
|---|---|
| D-077 歸線（/home/ubuntu/Workspace/oh-my-moda/handoff/RELEASE-include-line-coordinator.md） | **未成立**：03:03 後沒有回覆；07:32 前合入的腳本修改（#646、#647、#625）與本項無關。撤回 #559 仍有 5 個檔衝突，現在切分支 rc.1 會失敗 |
| 防護 hook 設定遷移（/home/ubuntu/Workspace/oh-my-moda/handoff/HOOK-onfailure-migrate-coordinator.md） | **未成立**：03:02 後沒有回覆；16 筆 hook 登記都沒有設定 `onFailure` |

- 版號 v0.11.0、cadence、排除（SA-303 D-077）、略過（12 個 sha）都不變，我沒有執行 release-plan.sh。
- **納入欄已由 PM 更新（f63cb1181）：** 新增 `5918523eeeea@0.11.0`（#654，D-155 與 SA-088 重做）。v0.8.0、v0.9.0、v0.10.0 的預覽都是 picks=0。
- 任務預覽共 29 項，比 05:56 多 D-103、D-115、D-134、D-155；picks=0、reverts=1（84b5ab1 D-077）。
- **預覽沒有列出、但 main 已含，現在共六項：** SA-180、REBRAND-oh-my-jet-1、D-094、SA-210、D-105，新增 SA-088（隨 #654 合入）。寫 rc.1 changelog 與派驗收時須人工補上。
- **D-103 只完成第 1 張（#612）：** 第 2 張 #665 還沒合入。切分支時若仍未合入，rc.1 的 D-103 不可寫成完成。
- **八張舊線任務的 PR 等出版 hold 才合入：** #642、#662、#631、#630、#623、#667、#669、#660（/home/ubuntu/Workspace/oh-my-moda/handoff/RELEASE-hold-merge-window-coordinator.md）。合入後由 PM 改歸 v0.11.0，不擋切分支；合入後預覽同樣可能漏列，須人工補。
- 本版目標異動（交 lead 派工，都不擋切分支）：D-131、D-140（High，Pending）待派；SA-172、D-148、D-174 已派工；D-175、D-177（Medium）分別等 SA-173（#660）、D-174 合入。
- **下次核對：** 步驟同 05:56。已請 lead 依先前所說處理兩張 coordinator 單。

**核對紀錄（rel-pm，2026-12-23 08:12）：D-077 已解決，只剩一項條件；維持暫停，不補標記。** `plan_done.py <本單路徑>` rc=1。

| 放行條件 | 狀態 |
|---|---|
| D-077 歸線 | **已成立**：改用計畫設定處理，不必等腳本修正。v0.11.0 預覽 reverts=0，切分支不再撤回 #559，5 個檔的衝突不會發生 |
| 防護 hook 設定遷移（/home/ubuntu/Workspace/oh-my-moda/handoff/HOOK-onfailure-migrate-coordinator.md） | **未成立**：coordinator 已實測，`~/.ommd` 與 `~/.claude` 兩個設定檔必須同時改，否則 hook 會重複執行；已上報使用者核可。目前 `onFailure` 仍都沒有設定 |

**D-077 的處理：**
- **為什麼現在可行：** 原本卡在取消排除後，v0.10.0 會把 D-077 列為本線任務，擋住它的正式版。07:32 合入的 #646 新增「本版不交付」標記，可排除這一點。以 `promote_gate.py` 唯讀測試：沒有標記為 WAIT，有標記為 OK。
- **執行順序：** 先納入 `84b5ab1c309e@0.11.0`，再標記 `D-077@0.10.0` 本版不交付，最後取消排除 D-077。順序顛倒會讓 v0.10.0 誤挑 #559。
- **結果：** 四線都是 picks=0、reverts=0；三條舊線的挑選清單不變。納入欄由 45 項變 46 項，原有項目都保留。

**PLAN OK 輸出：**
- `PLAN OK 納入 …`（46 項，全文見 fd5e254af 的前一個計畫 commit）
- `PLAN OK 本版不交付 D-077@0.10.0 修正沒有帶入本版，v0.11.0 起可用 fd5e254af`
- `PLAN OK 自動版號 排除 SA-303 5d43c41ce`

**D-077 的後續影響：**
- v0.10.0 下一個 rc 的報告會列出 D-077，但該版沒有這項修正：不可標 Deployed，changelog 也不可列為功能。v0.10.0 正式版段落須列在「本版不交付」。
- v0.11.0-rc.1 部署後，D-077 若標為 Deployed，「本版不交付」標記會暫時失效，v0.10.0 正式版會等到 PM 判定 D-077 為止。

**其他規劃內容：**
- 版號 v0.11.0、cadence、略過（12 個 sha）都不變。排除改為只剩 SA-303：仍 Blocked，main 上沒有它的合併，沒有實際作用。
- 任務預覽共 30 項，新增 D-174（#668）。D-103 兩張 PR（#612、#665）都已合入。
- **預覽沒有列出、但 main 已含，現在共 11 項：** SA-180、REBRAND-oh-my-jet-1、D-094、SA-210、D-105、SA-088，新增 SA-252（#642）、SA-197（#662）、D-065（#631）、SA-172（#667）、D-077（#559）。寫 rc.1 changelog 與派驗收時須人工補上。
- 出版 hold 第一批四張已合入並歸 v0.11.0，hold 於 07:54 解除；第二批 #630、#623、#660、#669 待合入，不擋切分支。
- 本版目標（lead 排序，都不擋切分支）：D-131 → D-183 → D-140 → D-182（等 D-148）→ SA-017 → D-162；D-148、D-180 進行中；D-177 可派；D-175 等 #660。
- **D-180 建議在切分支前合入 main：** 它要回移 v0.10.0，切分支後才合入會再多一條線要處理。這是建議，不列為放行條件。

**下次核對：** hook 設定遷移完成後，重跑四線預覽，確認仍是 reverts=0，即可補完成標記。

**核對紀錄（rel-pm，2026-12-23 08:42，main@9df26e68d）：維持暫停，不補標記；只剩 hook 設定遷移一項。** `plan_done.py <本單路徑>` rc=1。

| 放行條件 | 狀態 |
|---|---|
| D-077 歸線 | **成立**：v0.11.0 預覽 picks=0、reverts=0 |
| 防護 hook 設定遷移（/home/ubuntu/Workspace/oh-my-moda/handoff/HOOK-onfailure-migrate-coordinator.md） | **未成立**：`~/.ommd/settings.json`、`~/.claude/settings.json` 各 8 筆 hook，設定 `onFailure: "block"` 的都是 0 筆。coordinator 08:40 註明等使用者核可 |

- **計畫：** 版號、cadence、排除（SA-303）、略過（12 個 sha）、本版不交付都不變，我沒有執行 release-plan.sh。PM 於 770877ba3 把第二批三張改歸 v0.11.0，納入欄由 46 項變 49 項。
- **四線預覽：** v0.8.0、v0.9.0、v0.10.0、v0.11.0 都是 picks=0、reverts=0。
- **任務預覽：** 30 項，與 08:12 相同。
- **預覽沒有列出、但 main 已含，由 11 項變 13 項：** 新增 D-084（#630）、SA-173（#660）。完整名單：SA-180、REBRAND-oh-my-jet-1、D-094、SA-210、D-105、SA-088、SA-252、SA-197、D-065、SA-172、D-077、D-084、SA-173。寫 rc.1 changelog 與派驗收時須人工補上。#669 只補 D-137、SA-043 的測試隔離，不列為功能。
- **`D-077@0.10.0` 本版不交付標記：保留。** coordinator 的 #674 合入後它會變多餘，屆時再核對 v0.10.0 預覽決定是否移除；不擋切分支。
- **尚未合入的本版目標（都不擋切分支）：** 進行中 D-131、D-148、D-180、SA-100（#623）；可派 D-140、D-162、D-175、D-177、SA-017、SA-217；D-183 等名額；D-182 等 D-148。D-180 仍建議在切分支前合入。
- **下次核對：** 步驟同 08:12。

**核對紀錄（rel-pm，2026-12-23 09:22，main@b17e5ff4a）：維持暫停，不補標記；仍只剩 hook 設定遷移一項。** `plan_done.py <本單路徑>` rc=1。

| 放行條件 | 狀態 |
|---|---|
| D-077 歸線 | **成立**：v0.11.0 預覽 picks=0、reverts=0 |
| 防護 hook 設定遷移（/home/ubuntu/Workspace/oh-my-moda/handoff/HOOK-onfailure-migrate-coordinator.md） | **未成立**：兩個設定檔各 8 筆 hook，設定 `onFailure: "block"` 的都是 0 筆 |

- **遷移時的新風險：** rel-triage 09:20 查出，回歸執行期間改 `~/.ommd/settings.json` 會被 `regress_home_guard.py` 還原，07:45 加的 `onFailure` 就是這樣消失的。遷移要在沒有回歸執行時做；補完成標記前，本單須確認兩個檔都是 8／8，並隔 1 分鐘以上再查一次。
- **計畫：** 版號、cadence、排除（SA-303）、略過（12 個 sha）都不變，我沒有執行 release-plan.sh。納入欄由 49 項變 51 項：`1a685fdce91f@0.11.0`（#675，D-180）、`42cf8c8f4bf2@0.11.0`（#623，SA-100）。
- **四線預覽：** 都是 picks=0、reverts=0。
- **任務預覽：** 由 30 項變 35 項，新增 D-113（#644）、D-141 與 D-142（#643）、D-148（#673）、D-180（#675）。
- **D-180 已合入 main**，先前「切分支前合入」的建議已達成；v0.10.0 另以回移分支處理。
- **預覽沒有列出、但 main 已含，由 13 項變 14 項：** 新增 SA-100（#623），其餘名單見 08:42。
- **尚未合入的本版目標（都不擋切分支）：** 進行中 D-131、D-140、D-183；可派 D-182、D-162、D-175、D-177、SA-017。hold 第四批待開 PR：SA-217、SA-089（含 D-170）、SA-255、D-095（含 D-144）、SA-093；合入後預覽可能漏列，須再核對。
- **下次核對：** 步驟同 08:12，另加上面的隔 1 分鐘複查。

**核對紀錄（rel-pm，2026-12-23 09:56，main@006f66599）：維持暫停，不補標記；仍只剩 hook 設定遷移一項。** `plan_done.py <本單路徑>` rc=1。

- **hook 設定遷移：未成立。** `~/.ommd/settings.json`、`~/.claude/settings.json` 各 8 筆 hook，設定 `onFailure: "block"` 的都是 0 筆，等使用者核可。`~/.ommd/settings.json` 的 `deny: ["fs"]` 已由 coordinator 重新加上（09:24:36），目前仍在；這不是本單的放行條件。
- **計畫不變：** 版號、cadence、排除（SA-303）、略過（12 個 sha）、納入（51 項）、本版不交付都與 09:22 相同，我沒有執行 release-plan.sh。
- **四線預覽：** 都是 picks=0、reverts=0。v0.11.0 任務預覽 35 項，與 09:22 相同；預覽漏列的 14 項也沒有增減。
- **09:22 之後的合入：** 只有 #679（main CI 的測試修正，不是功能）。
- **v0.10.0-rc.6 已出版（c840e208b，09:54）：** 與 rc.5 的差異只有 D-180 的回移，驗收單 /home/ubuntu/Workspace/oh-my-moda/handoff/V0100RC6-D-180-accept-qa.md 。不影響 v0.11.0 切分支。
- **下次核對：** 步驟同 09:22。

**正式版條件（rel-pm，2026-12-23 10:05，依 PM 9bfe633a0）：v0.11.0 正式版前須完成 SA-341。** 不是切分支條件，不影響上面的放行條件。每次核對都要查下表：

| 正式版條件 | 現況 |
|---|---|
| SA-341（HTTP hook）合入本線、隨 rc 部署並驗收通過 | 未成立：backlog 為 Blocked，尚未派工 |
| SA-305 的 AC-287-13 由 qa 單獨執行並通過（lead，d9e1ef387） | 本次未重查 |

- **原因：** main 已含 D-075，hook 執行失敗時預設放行。使用者原本設的 HTTP hook 在舊版會擋下工具，升級後會變成無聲放行。
- **來不及時的最低要求（PM）：** 至少先完成載入警告，changelog 寫明 HTTP hook 不會執行、工具會照常執行。是否以此放行由 PM 判定。
- **閘門不會自動擋：** `promote_gate.py` 只檢查 rc 內的任務，SA-341 沒有合入時不會出現在名單，正式版可能照常打出。rc.1 部署後，須由 rel-pm 人工確認這一項；cadence 自動出正式版前若仍未完成，立即通知 PM 與 lead。
- **切分支後才合入的話，** 須以 `<sha>@0.11.0` 納入，否則會歸到下一版。建議在切分支前合入。
- **前置更正：** backlog 寫「等 SA-311 合入 main」，但 SA-311 的 #627 已於 02:45 合入（6f33dcb11）；剩下的是 sa 補兩點規格。

**PM 裁決（2026-12-23）：切 v0.11.0 分支增加一個條件，SA-341 第 1 張 PR（載入警告，FR-305-16、17）已合入 main。** 未合入前不補完成標記。
- 理由：正式版門檻只檢查 rc 內的任務，不會自動擋 SA-341；警告範圍小，先合入就不會無聲放行。
- 第 2 張（HTTP 執行功能）仍是正式版條件，盡量在切分支前合入；之後才合入時以 `<sha>@0.11.0` 納入。
- 若切分支時第 2 張還沒完成，是否只帶警告出正式版由 PM 判定。
- 防護 hook 設定遷移的條件不變。

**Received（rel-pm，2026-12-23）：依 PM 裁決更新。以下取代上面各次核對的「只剩一項」。**

切分支條件，全部成立才補完成標記：
- [ ] 防護 hook 設定遷移：`~/.ommd/settings.json`、`~/.claude/settings.json` 的 PreToolUse 防護 hook 都是 4／4 設 `onFailure: "block"`，隔 1 分鐘以上複查仍在。（2026-12-23 依 PM 更正：範圍是各 4 筆 PreToolUse，不是各 8 筆；其餘 Notification、SessionStart、Stop 共 4 筆不需設定。上面與下面舊紀錄的「8／8」「8 筆」以本條為準。）
- [x] SA-341 第 1 張 PR（載入警告，FR-305-16、17）合入 main。→ 2026-12-23 PR #692 已合入（741dc1c1d），已讀 PR 內容確認是第 1 張。
- [ ] 補標記前重跑兩線預覽（v0.10.0、v0.11.0；v0.9.0 已於 2026-12-23 打正式版），都是 reverts=0，v0.10.0 picks=0。
- [ ] 若 D-195 已在 main，畫面判讀腳本必須先合入 main（PM，2026-12-23）。判定依據：/home/ubuntu/Workspace/oh-my-moda/handoff/D-195-ommd-screen-coordinator.md 的 Done（測試通過並合入、常駐的 `ommd-agent-report.sh` 已重新載入、Reply 有合併 commit）。否則部署後，閒置的具名 swe-ommd 會被判為工作中。
  - 補標記前最後一步才查這一項。標記補上後、切分支前若 D-195 才合入，rc.1 仍會包含它，須重新核對。
  - 切分支後才納入 D-195 時，含 D-195 的 rc 部署前同樣要先符合本項。

正式版條件，rc.1 之後由 rel-pm 人工核對：
- [ ] D-195（會話名稱改到輸入框上分隔線右端，使用者回報）在 rc 內並驗收通過（PM，2026-12-23）。目標在切分支前合入；切分支後才合入時，以 `<sha>@0.11.0` 納入。沒合入時閘門不會自動擋，須人工確認。
- [ ] SA-341 第 2 張 PR（HTTP 執行功能）在 rc 內並驗收通過，或 PM 書面同意只帶警告出版。
- [ ] D-151（MCP 設定的 `${VAR}` 展開）在 rc 內並驗收通過（PM，2026-12-23）。原因：D-116（#636，f0aa6d1b6）已合入，stdio MCP 伺服器不再繼承金鑰；沒有 D-151，使用者只能把金鑰明文寫進設定檔。不是切分支條件。**閘門不會自動擋：** D-151 沒合入時不在 rc 名單內，須人工確認。切分支後才合入時，以 `<sha>@0.11.0` 納入。
- [ ] SA-305 的 AC-287-13 由 qa 單獨執行並通過。
- [ ] D-180 在 v0.11.0 rc 重新驗收（v0.10.0-rc.6 的 PASS 不沿用）。**不會自動觸發：** 2026-12-23 10:08 以 `acc_stale.py --deployed <main>` 模擬，結果是 `ACC-FRESH`，推進器會直接推標 Done。rc.1 部署後，須在 docs/acceptance/D-180.md 末尾加「## 重驗（待 qa）」段，才會排 qa。不要提早加，否則會在 rc.6 上重驗。

**閘門注意：** 第 1 張隨 rc.1 出版後，SA-341 會列入本線任務，`promote_gate.py` 會等它的判定；但 Done 或 Redo 都會放行。只憑第 1 張驗收就判 Done，或因第 2 張未完成而判 Redo，都可能讓正式版自動打出，所以人工核對仍然需要。第 2 張未完成前，請 PM 讓 SA-341 維持未判定，要出版時再下判定。

**核對紀錄（rel-pm，2026-12-23 10:26，main@9f6ce298e）：維持暫停，不補標記；兩項切分支條件都未成立。** `plan_done.py <本單路徑>` rc=1。

| 切分支條件 | 狀態 |
|---|---|
| 防護 hook 設定遷移 | **未成立**：兩個設定檔各 8 筆 hook，設定 `onFailure: "block"` 的都是 0 筆，等使用者核可 |
| SA-341 第 1 張 PR（載入警告）合入 main | **未成立**：派工單已寫好（/home/ubuntu/Workspace/oh-my-moda/handoff/SA-341-swe-20262303.md ），main 上沒有它的合併 |
| 四線預覽 | 目前符合：都是 picks=0、reverts=0；補標記前仍須重跑 |

- **計畫：** 版號、cadence、排除（SA-303）、略過（12 個 sha）、納入（51 項）都不變，我沒有執行 release-plan.sh。PM 於 3ba622b84 新增 4 項 `@0.10.0` 本版不交付（D-065、D-084、D-094、D-105），不影響 v0.11.0。
- **任務預覽：** 由 35 項變 37 項，新增 D-130（#619）、D-183（#682）。
- **預覽漏列的 14 項沒有增減。** 09:56 之後另合入 #666，是流程腳本，不是功能。
- **尚未合入的本版目標（都不擋切分支）：** 進行中 D-131、D-140、D-182；D-184、D-185 為新增的 Pending。
- **rc.1 changelog 另須處理：** D-130、D-183 已合入，對應的已知限制在 v0.11.0 段落要移除；D-184、D-185 若切分支時仍未合入，就要列為已知限制。
- **下次核對：** 依上面的核對清單。

**核對紀錄（rel-pm，2026-12-23 11:05，main@3b09a1bb2）：維持暫停，不補標記；兩項切分支條件仍未成立。** `plan_done.py <本單路徑>` rc=1。

| 切分支條件 | 狀態 |
|---|---|
| 防護 hook 設定遷移 | **未成立**：兩個設定檔各 8 筆 hook，設定 `onFailure: "block"` 的都是 0 筆，等使用者核可 |
| SA-341 第 1 張 PR（載入警告）合入 main | **未成立**：已派 swe-20262303，分支 `SA-341-swe-20262303` 還沒有提交 |
| 各線預覽 | 目前符合：v0.9.0、v0.10.0、v0.11.0 都是 picks=0、reverts=0；補標記前仍須重跑 |

- **v0.8.0 已於 10:39 打正式版：** 之後預覽只剩三線（v0.9.0、v0.10.0、v0.11.0），舊線條件改為「兩條舊線 picks=0」。
- **計畫：** 排除（SA-303）、略過、納入都不變，我沒有執行 release-plan.sh。10:26 之後計畫檔只新增 10 項 `@0.9.0` 本版不交付，不影響 v0.11.0。
- **任務預覽：** 由 37 項變 41 項，新增 D-131（#681）、D-140（#684）、D-179（#685）、D-181（#687）。10:26 之後合入 main 的任務 PR 只有這 4 張，都在預覽內，所以漏列的 14 項沒有增減。
- **尚未合入的本版目標（都不擋切分支）：** 進行中 D-182；Pending 有 D-184、D-185、SA-017。
- **rc.1 changelog 另須處理：**
  - D-131、D-140、D-179、D-181 已合入。D-181 的安全提醒改為只限舊版；D-140 只是 acceptEdits 提醒的其中一項，改寫前先核對 D-134、D-135 是否也在本版。
  - SA-017 若切分支時仍未合入，`--tools` 空值與未知名稱的限制（CC-ALLTOOLS）要保留；v0.9.0 草稿寫「預計 v0.11.0 修正」，屆時一併更正。
- **下次核對：** 依上面的核對清單。

**核對紀錄（rel-pm，2026-12-23 11:36，main@e1de24769，依 PM 通知更新）：維持暫停，不補標記；只剩 hook 設定遷移一項未成立。**

| 切分支條件 | 狀態 |
|---|---|
| 防護 hook 設定遷移 | **未成立**：兩個設定檔的 PreToolUse 各 4 筆，設定 `onFailure: "block"` 的都是 0 筆，等使用者核可 |
| SA-341 第 1 張 PR（載入警告）合入 main | **成立**：PR #692（741dc1c1d）。讀過內容，只加 FR-305-16、17 的載入警告，`http` 仍列為不支援 |
| 各線預覽 | 目前符合：v0.9.0、v0.10.0、v0.11.0 都是 picks=0、reverts=0；補標記前仍須重跑 |

- **任務預覽：** 由 41 項變 44 項，新增 D-129（#633，只影響測試）、D-182（#690）、SA-341（#692）。11:05 之後合入 main 的任務 PR 只有這 3 張，都在預覽內，所以漏列的 14 項沒有增減。
- **計畫：** 排除、略過、納入都不變，我沒有執行 release-plan.sh。
- **尚未合入的本版目標（都不擋切分支）：** SA-341 第 2 張（待 lead 派工，正式版條件）、SA-017、D-184、D-185。
- **rc.1 changelog 新增必寫：**
  - **D-182，不相容變更：** `fs` 工具已移除，主會話與子代理都不再提供，讀取、寫入、列出改用 Read、Write、Glob。安全提醒中「在 `permissions.deny` 加入 `"fs"`」改為只限 v0.10.0 以前（含）。
  - **SA-341 第 1 張：** 不支援的 hook 類型（`http`、`prompt`、`agent`、`mcp_tool`）啟動時會印警告，hook 不會執行，工具預設照常執行；要擋下須設 `"onFailure": "block"`。不明的類型不載入；出現在 PreToolUse 時，同一個設定檔的 `permissions` 也不套用。與 D-075、SA-311 的行為變更寫在一起。
  - **D-129：** 無使用者可見變化。
- **下次核對：** hook 設定遷移完成後，確認兩個檔都是 4／4，隔 1 分鐘以上複查，再重跑三線預覽，全部符合即可補完成標記。

**核對紀錄（rel-pm，2026-12-23 11:45，main@eb76db47c）：維持暫停，不補標記；仍只剩 hook 設定遷移一項。** `plan_done.py <本單路徑>` rc=1。

- **hook 設定遷移：未成立。** 兩個設定檔的 PreToolUse 各 4 筆，設定 `onFailure: "block"` 的都是 0 筆，等使用者核可。
- **各線預覽：** v0.9.0、v0.10.0、v0.11.0 都是 picks=0、reverts=0。
- **任務預覽：** 由 44 項變 45 項，新增 D-138（#634）。11:36 之後只合入這一張任務 PR，已在預覽內，漏列的 14 項沒有增減。
- **計畫：** 不變，沒有執行 release-plan.sh。
- **尚未合入的本版目標（都不擋切分支）：** 進行中 D-184；Pending 有 SA-017、D-185；SA-341 第 2 張待派（正式版條件）。
- **rc.1 changelog 新增必寫：** D-138，`ommd -p "/code-review"` 改為在前景執行審查，等完成才結束；v0.10.0 以前（含）不會執行審查，結束碼仍為 0。
- **下次核對：** 同上一則。

**核對紀錄（rel-pm，2026-12-23 12:16，main@1fa2c3396）：維持暫停，不補標記；仍只剩 hook 設定遷移一項。** `plan_done.py <本單路徑>` rc=1。

- **hook 設定遷移：未成立。** 兩個設定檔的 PreToolUse 各 4 筆，設定 `onFailure: "block"` 的都是 0 筆，等使用者核可。
- **各線預覽：** v0.9.0、v0.10.0、v0.11.0 都是 picks=0、reverts=0。
- **任務預覽：** 維持 45 項。11:45 之後只合入流程工具 PR（#676、#686），沒有任務 PR，漏列的 14 項沒有增減。
- **計畫：** 不變，沒有執行 release-plan.sh。
- **尚未合入、已知限制寫「預計 v0.11.0 修正」的項目（都不擋切分支）：** 除 SA-017、D-184、D-185、SA-341 第 2 張外，再加 D-116、D-187（Blocked）、D-188。切 rc.1 時仍未合入的，v0.11.0-rc.1 changelog 要保留對應限制；確定不進 v0.11.0 的，舊版段落的預計版本一併更正。
- **下次核對：** 同上一則。

**核對紀錄（rel-pm，2026-12-23 12:56，main@0ccd237c7）：維持暫停，不補標記；仍只剩 hook 設定遷移一項。** `plan_done.py <本單路徑>` rc=1。

- **hook 設定遷移：未成立。** 兩個設定檔的 PreToolUse 各 4 筆，設定 `onFailure: "block"` 的都是 0 筆，等使用者核可。
- **v0.9.0 已打正式版：** 之後預覽只剩兩線，舊線條件改為「v0.10.0 picks=0」。目前 v0.10.0、v0.11.0 都是 picks=0、reverts=0。
- **任務預覽：** 由 45 項變 47 項，新增 SA-313（#632）、D-124（#613）。12:16 之後合入 main 的任務 PR 只有這 2 張，都在預覽內，漏列的 14 項沒有增減。
- **計畫：** v0.11.0 的排除、略過、納入都不變，沒有執行 release-plan.sh。
- **尚未合入的本版目標（都不擋切分支）：** 進行中 D-116、D-184、SA-341（第 2 張，正式版條件）；Pending 有 SA-017、D-185、D-188；D-187 為 Blocked。
- **rc.1 changelog 新增必寫：**
  - **D-124：** `/clear [name]`（別名 `/reset`、`/new`）改為以空的上下文開始新會話，舊會話保留並可續接。移除「`/clear` 只清畫面」的已知限制。hook 收到的 `session_id` 改為真正的會話 ID，`-p` 也適用。
  - **SA-313：** Read 支援 `offset`、`limit`，輸出加行號；超過 25,000 tokens 時只回傳第一頁並標示 `PARTIAL view`，超過 256 KB 會報錯。
- **下次核對：** 同上一則。

**核對紀錄（rel-pm，2026-12-23 13:03，main@9631dbb7a，依 PM 通知更新）：維持暫停，不補標記；切分支條件仍只剩 hook 設定遷移（兩個設定檔都是 0／4）。**

- **正式版條件新增 D-151：** 已加入上面的核對清單。backlog 為 Pending，前置 D-116、D-094 都已合入，可派工。
- **各線預覽：** v0.10.0、v0.11.0 都是 picks=0、reverts=0。
- **任務預覽：** 由 47 項變 49 項，新增 D-116（#636）、D-184 第 1 張（#697）。12:56 之後只合入這 2 張任務 PR，漏列的 14 項沒有增減。
- **計畫：** 不變，沒有執行 release-plan.sh。
- **rc.1 changelog 新增必寫：**
  - **D-116，行為變更：** stdio MCP 伺服器（含 `ommd mcp list`、`mcp get` 的健康檢查）、`statusLine` 命令與外掛安裝命令不再繼承金鑰環境變數；`MODA_API_KEY` 也加入移除清單，Bash 工具與 hook 同樣讀不到這個環境變數。D-116 限制改為只限 v0.10.0 以前（含）；D-187 未修前，仍不得宣稱命令拿不到金鑰。
  - **D-151 未合入時的已知限制：** stdio MCP 伺服器需要金鑰時，須在該伺服器的 `env` 明寫；目前不展開 `${VAR}`，寫變數拿不到金鑰。含金鑰的設定放在 user 或 local scope，不要寫進會提交到版本控制的 `.mcp.json`。`statusLine` 沒有 `env` 可設，需要金鑰時由腳本自行從憑證檔等來源取得。D-151 已合入時，改寫為支援展開。
  - **D-184 第 1 張：** 核准提示顯示 WebFetch 的完整網址，以及 MCP 與其他工具的全部參數；提示不遮蔽金鑰，分享畫面時請留意。Write、Edit 仍只顯示路徑，這部分限制保留到第 2 張合入。
- **下次核對：** 切分支條件同上一則；另查 D-151 是否合入。

**核對紀錄（rel-pm，2026-12-23 13:07，main@81e82a244，依 PM 通知更新）：維持暫停，不補標記。** 上面的核對清單新增 D-195 兩項。

- **切分支條件：** hook 設定遷移未成立，兩個設定檔都是 0／4。D-195 為 Pending、不在 main，所以判讀腳本這一項目前不擋；腳本單的 Reply 仍是空白，尚未完成。
- **正式版條件：** 新增 D-195，未成立。
- **rc.1 changelog 新增必寫（D-195 在 rc 內時）：** 會話名稱改顯示在輸入框上分隔線右端，與 Claude Code 相同；輸入列只顯示 `❯ `，不再有 `[名稱]`。D-195 未合入時不寫。
- **下次核對：** 切分支條件依上面的清單；另查 D-151、D-195 與判讀腳本是否合入。
