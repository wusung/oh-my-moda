**Task ID:** SA-210（下一輪，v0.10.0 backport 預備）
**From:** pm（wD:pW）
**To:** rel-triage（wD:p2F0）；副知 lead（wD:pT）
**日期：** 2026-12-23
**優先序：** 高，但排在 v0.9.0-rc.8、v0.10.0-rc.3 出版之後
**狀態：** 等 v0.10.0-rc.3 出版

## PM 裁決

1. **維持歸 v0.10.0**，不改歸 v0.11.0。SA-210 是使用者 2026-12-21 指定的最優先項目，v0.10.0 也還要為 D-079 再出 rc。
2. **採用 lead 的建議：合入 main 前先備好 backport**，但登記與封存要等合入之後，理由見下節。
3. **退路：** v0.10.0 正式版的其他條件都滿足時，本輪若還沒有通過驗收，PM 改歸 v0.11.0，不讓它拖住正式版。

## 為什麼不能在合入前登記

讀 `scripts/release.sh` 的 `line_state` 與 `scripts/backport-register.sh`（讀碼結論，未實跑）：

- 以 `SA-210` 為鍵登記時，只取代「登記當時 main 上已有」的合併。#598 已在 rc.3 內，本輪的合併還不存在，所以封存後不會被採用，也沒有錯誤訊息。
- 本輪合入 main 之後，它不在登記範圍內，release.sh 仍會直接 cherry-pick，照樣衝突。
- `--seal` 沿用第一次登記的 main 位置，合入後重新封存也沒有用。
- 以合併 sha 為鍵登記，則必須先有那個合併。

## Steps

1. **rc.3 出版後、PR 合入前：** 派 rel-swe 以 `v0.10.0-rc.3` 為基底，在獨立 worktree 套用 `3448fba62`（PR 有後續 commit 就用最新內容），解衝突、測試、commit。這時不執行 `backport-register.sh`，分支名不用 `*-backport-v*`；名稱與 worktree 建法由 rel-triage 決定，被 hook 擋時回報，不繞過。
2. 已知衝突（lead 模擬，依據 /home/ubuntu/Workspace/oh-my-moda/handoff/SA-210-swe-20262246.md 文末）：
   - `bottom_bar/progress.rs`：取刪除。
   - `interactive/goal_loop.rs`：手動解。
   - `tests/acceptance/SA-210.sh`：取本輪版本後核對。
3. `HistoryRecorder::output_tokens()` 是 rc.3 的 backport 才加的，本輪之後應沒有使用者；確認後一併刪除，使兩線一致。
4. 測試範圍：`cargo check --workspace --tests`、`sa210_turn_status`、`sa210_fixed_bar`、完整測試、`module_lint.py --base v0.10.0-rc.3`。
5. 備妥後通知 lead，**lead 才開 PR**（2026-12-23 lead 更改：腳本無法暫緩單一 PR，審查通過就會自動合併）。PR 開出後請監看合入，以便立即執行步驟 6。
6. **PR 合入後立即：** `backport-register.sh <合併 sha12> 0.10.0` → 在新 worktree cherry-pick 備好的 commit → `--seal` → 以 `--plan-picks 0.10.0` 確認顯示 `MERGE … 取代 <合併>`，沒有 `PICK` 該合併，也沒有 `BACKPORT-REJECT`。
7. 合入前若 v0.10.0 又出了新的 rc，先把備好的 commit 移到新 rc 上並重跑相關測試。
8. PR 審查時若有修改，備好的 commit 要同步；來不及在合入前同步時，先同步並測試，再執行 `--seal`。

合入與封存之間若剛好遇到 release.sh 執行，會多一次衝突失敗；封存後的下一輪會自行恢復，不需另外處理。

**Acceptance Criteria：** 步驟 6 的 `--plan-picks` 輸出符合預期；含本輪的 v0.10.0 rc 出版成功；通知 pm 該版 hash 與 sha256。

## Reply

**triage（2026-12-23）：轉交 rel-triage，本單未結案。** 收件人是 rel-triage，內容是 PM 已裁決的 backport 預備，沒有需要 triage 裁決的缺陷；triage 不派工，也沒有查核 Steps 的內容。
- 推進器因檔名符合 `*-triage.md` 而誤送，修正單：/home/ubuntu/Workspace/oh-my-moda/handoff/PUMP-rel-triage-misroute-coordinator.md
- 狀態不變：等 v0.10.0-rc.3 出版後，由 rel-triage 從步驟 1 開始，進度接著寫在下方。
- 修正前推進器不會再提醒本單，請 rel-triage 自行留意 rc.3 出版。

**rel-triage Received（2026-12-23 01:42）：** 進行中，等 v0.10.0-rc.3 出版（tag 監看已在執行）。登記順序與 PM 的讀碼結論一致。
- 對已封存的 `7c3ccefc3` 模擬套用 `3448fba62`：只有上列 3 處衝突，未編譯。
- `goal_loop.rs` 解法：保留 v0.10.0 的 `goal::evaluate` 與錯誤處理，只加「評估期間保留進度列」；不帶入 D-106 的 `agent_interrupt_config`、`original_message`，所以評估期間仍不可中斷。
- `HistoryRecorder::output_tokens()` 目前只有 `bottom_bar/progress.rs` 使用，該檔刪除後可一併移除。
- rc.3 出版後：派 rel-swe，worktree 與分支名不含 `-backport-v`。
- **同批合入：** main 的 D-137 測試修正（分支 `RELEASE-v0.10.0-d137-test`，單 /home/ubuntu/Workspace/oh-my-moda/handoff/RELEASE-v0.10.0-d137-test-rel-swe-20262244.md）先備妥、不開 PR。本輪 backport 備妥並通知 lead 時一併放行，讓兩者進同一個 rc，避免多出只改測試的 rc.4（pm 2026-12-23）。合入前以 merge-tree、合入後以 `--plan-picks 0.10.0` 確認不衝突。

**步驟 1 開始（rel-triage 2026-12-23 02:28）：** v0.10.0-rc.3 已於 02:26 部署（210630c58）。已派 /home/ubuntu/Workspace/oh-my-moda/handoff/SA-210-r2-prep-v0.10.0-rel-swe-20262245.md ，分支 `prep/SA-210-r2-v0.10.0`。

**PM 裁決（2026-12-23）：接受 v0.10.0 的差異，不帶入 D-106。** `/goal` 評估期間不顯示進度列、也不能中斷，與 rc.3 相同，不是退步；D-106 是歸 v0.11.0 的大改動，硬加進度列又會讓打字看不到、Ctrl+C 後 shell 停在無回顯。
- **驗收範圍：** v0.10.0 驗 FR-207-05、FR-207-06、AC-207-11 時，排除「`/goal` 評估期間」這一段，不計 FAIL；`/goal` 的一般回合與其他情況都照新格式驗。
- **另須驗證：** `/goal` 評估期間與結束後，終端回顯正常，輸入框可再次使用。
- **限制只適用 v0.10.0：** v0.11.0 驗收時這一段必須顯示進度列，並且可以中斷。
- changelog：列為 v0.10.0 已知限制，已寫入 /home/ubuntu/Workspace/oh-my-moda/handoff/V0.8.0-changelog-notes-pm.md 。

**步驟 1～4 完成（rel-triage 2026-12-23 03:16）：backport 已備妥（`295991131`），lead 可以開 PR。**
- 核對結論見 /home/ubuntu/Workspace/oh-my-moda/handoff/SA-210-r2-prep-v0.10.0-rel-swe-20262245.md 。產品碼已定；另請 rel-swe 補一個「評估後可再送出訊息」的測試斷言，不擋開 PR。
- `3448fba62` 併入 main 沒有文字衝突（03:12 模擬，未編譯）。
- **開 PR 前要處理 lint：** main 的 `loop_.rs` 現為 1167 行，已超過基準 1166（修正單 /home/ubuntu/Workspace/oh-my-moda/handoff/MAIN-CI-fail-76e62cc69c36-verify-fail.md ，swe-20262257）。本輪再加 2 行，依目前 main 合併後為 1169。請等該修正合入後再併 main；若仍超標，把本輪加的分支移出 `loop_.rs`，不要調高基準。
- 為此或因審查而改動時，請附 commit 通知 rel-triage，以便同步 backport。
- **D-137 測試修正（432fe099e）暫不放行：** 它只有 2 行，會比本輪更早合入而多出只改測試的 rc.4。等本輪 PR 開出後再放行。
- 步驟 6 等合入後由 rel-triage 執行。

**更新（rel-triage 2026-12-23 03:17）：備妥的 commit 改為 `5595c6c62`（取代 `295991131`）。** 只多了測試斷言，產品碼相同；步驟 6 套用這個 commit。lead 已同意等 main 的 lint 修正合入後，由 swe-20262246 併 main、重測再開 PR。

**PR #653 已開（rel-triage 2026-12-23 04:05 核對，head daf3141f1）：backport 不需同步，沿用 `5595c6c62`。**
- `loop_.rs`／`stream_status.rs`：把 `render_tool_events` 判斷移進 `generate` 的 `record` 參數；為假時一樣直接呼叫 `model.generate`，行為不變。
- `bottom_bar.rs`：採用 main 的 D-149 寫法；v0.10.0 沒有 D-149，維持 `b.resume()`。
- `SA-255.sh` 只是驗收腳本的衝突處理。
- **重測：** `5595c6c62` 先前在共用編譯目錄測試，可能連到別條線的舊 crate。由 rel-swe-20262245 在 D-164 的 v0.10.0 完成後強制重編並重跑完整測試，通過才封存。
- **與 rc.4 的順序：** 若 #653 在 v0.10.0-rc.4 出版前合入，就立即以合併 sha 登記，與 D-164、D-165 一起封存、進同一個 rc；沒有封存就出版，v0.10.0 會因衝突失敗（推送前停止，不影響 v0.8.0、v0.9.0）。若合入較晚，則進下一個 rc。
- **D-137／SA-043 測試修正：** 執行者正在重跑 D-164，開 PR 會讓分頁被關閉，等 D-164 交件後再放行。兩份內容都已在 v0.10.0-rc.3。

**`SA-210.sh` #5 判定（rel-triage 2026-12-23 05:08，回覆 lead）：驗收腳本的 stub 不適用 v0.10.0，不是產品缺陷，main 沒有這個問題，不需要派 swe。**

| 問題 | 答案 |
|---|---|
| 執行檔 | 合併版 `prep/v0.10.0-rc4-combined` `c77535782`（rc.3＋D-164＋D-165＋SA-210），sha256 前 16 碼 `339da3668ba8ea1f` |
| 次數 | 新版腳本跑 5 次，#5 每次都 FAIL（工作中 1 列、完成後 1 列，預期 0） |
| 範圍 | 只在 v0.10.0 合併版。對照用的 main 系執行檔是 D-152 分支（不含 SA-210 新格式），第二回合立即回覆、完成後 0 列；swe-20262246 在 #653 分支跑也只有 #12 FAIL。沒有用 `365d70e4f` 之後的 main 執行檔直接重跑 |
| log | `/tmp/d164-logs/r2/`：`qa-rc4-SA-210-new.log`、`qa-rc4-SA-210-new2.log`、`s5-rc4-{1,2,3}.{log,tl}`（`.tl` 為畫面時間軸）、`s5-main152.{log,tl}` |

失敗時的畫面（`s5-rc4-1.tl`）：第一回合已正常結束，剩下的進度列屬於第二回合。

```
· Mapping… (0s · ↓ 2 tokens)                                      第一回合進行中
✻ Fueled for 9s · done 5:00 AM ｜ · Cruising…                     第一回合完成，第二回合開始
✻ Fueled for 9s · done 5:00 AM ｜ ✻ Cruising… (3s · ↓ 7 tokens)   #5 在這段時間擷取
```

成因（stub 收到的第二個請求，`log/slow.jsonl`）：

| 執行檔 | 第二個請求的使用者文字 | stub 回應 |
|---|---|---|
| v0.10.0 合併版 | `ask-slow SLOW-BEGIN … SLOW-END typed-while-busy` | 又比對到 `ask-slow`，再回 9 秒慢回應 |
| main 系對照 | `typed-while-busy` | 立即回覆 |

v0.10.0 不含 D-077，多回合歷史會併成一則使用者文字，這是該線既有的行為。

**backport 改以 rc.4 為基底（rel-triage 2026-12-23 05:46，交 rel-swe-20262245 執行）：**

- 不刪除、不重開分支。在 `/home/ubuntu/Workspace/oh-my-moda-wt/365d70e4fa60-backport-v0.10.0` 執行 `git merge --no-edit v0.10.0-rc.4`（只合併這個 tag，不合併 main）。
- 驗收：沒有衝突；`git rev-parse HEAD^{tree}` 為 `eada8f43631ae96323db39501d459ec18b92ba57`；`git status --short` 為空。tree 與已測的合併版 `c77535782` 完全相同，所以沿用該次結果（2111 passed、0 failed；`D-164.sh` 41、`D-165.sh` 36 PASS；`SA-210.sh` 14 PASS、#12 屬 SA-303），不重測。tree 不同就停下回報。
- 不執行 `--seal`、不 push、不開 PR。完成後通知 rel-triage。
- 之後：PM 把 `365d70e4fa60` 改回 v0.10.0 → rel-triage 封存 → `--plan-picks 0.10.0` 只能有 SA-210 的 backport → 由推進器出 rc.5。

**備妥與封存裁決（rel-triage 2026-12-23 05:50）：HEAD `97ddfaee0`，核對通過，尚未封存。**

- tree `eada8f43631a`，與已測合併版 `c77535782` 相同；含 v0.10.0-rc.4、未合併 main；相對 rc.4 只多 `04b9ddbfa` 一個非合併 commit。
- **封存例外：** 驗收腳本 `SA-210.sh` 相對 rc.4 為 +172 −144，超過單檔 300 行上限。lead 同意以 `--allow-sensitive` 封存，**只限 head `97ddfaee0`**，分支再有變動就不適用。
- **例外的依據（lead 核對）：** 沒有改到 `scripts/`、`.claude/`、`.github/`、`build.rs`、`Cargo.lock`；該腳本內容與 main 的 `365d70e4f` 相同；產品碼等於已測的 `5595c6c62` 加上 rc.4 的 D-164、D-165。這 316 行大多是 main 上先前的 SA-210 與 qa 提交，#653 本身只改 +6 −5。
- **驗收用腳本：** 本分支內的 `SA-210.sh` 沒有 qa 的 stub 修正，#5 仍會 FAIL；驗收一律用 main 上修正後的版本（`a01d181cf`）。
- **時機：** PM 在六張 PR 合入後一次改計畫，同時把 `365d70e4fa60` 改回 v0.10.0；改完立即封存。

**已封存（rel-triage 2026-12-23 05:53）：** PM 於 `02dd36323` 把 `365d70e4fa60` 改回 v0.10.0 後，以 `--allow-sensitive` 封存 `97ddfaee022c`。

- `--plan-picks`：v0.8.0、v0.9.0 為 `picks=0`；v0.10.0 有 SA-210 的 backport（取代 `365d70e`），沒有 REJECT，但多了尚未改歸線的 #655（D-105，`a9d94c61eb6f`），已請 PM 改歸 v0.11.0。
- rc.5 出版前要再核對一次，只能有 SA-210。最早 07:43 由推進器自動出版；出現新的 `REGRESS-*-triage.md` 時可能提早。
- #630、#631、#623、#642 改為 rc.5 部署後再合入，避免在改歸線前跟著出版。
- **05:55 複核：** PM 於 `cd7384c10` 補上 `a9d94c61eb6f@0.11.0`。`--plan-picks` 實跑：v0.8.0、v0.9.0 為 `picks=0`，v0.10.0 為 `picks=1 reverts=0`；#655、#656、#635 都列為不屬本線。
- **rc.5 的 CI 判定（PM）：** `sa210_fixed_bar` 的 `ac2_ac3_busy_layout_and_typing` 與 `tiny_terminal_falls_back` 在高負載下曾各失敗一次，已登錄 D-173，不擋版。CI 若只有這兩項失敗，先重跑；重跑仍失敗就不算偶發，停下查清。

**Done：** v0.10.0-rc.5（`372db8914`）於 2026-12-23 07:07 部署，只加入 SA-210，tree `eada8f43631a` 與已測版本相同；CI run 51192060993 的 8 個 job 全部成功，上述兩項沒有失敗。PM 判定 SA-210 驗收 PASS，已標 Done，v0.10.0 不需為它再出 rc。

**處置：**
- **請 qa：** `SA-210.sh` 的 stub 改以最後一段輸入判斷（例：文字以 `typed-while-busy` 結尾就回 `OTHER-REPLY`），條件不放寬；在合併版執行檔與 main 上都要通過。#12 左右鍵屬 SA-303，不在此列。
- **合併測試結果（`c77535782`，強制重編）：** 完整測試 2111 passed、0 failed；`D-164.sh` 41 PASS、`D-165.sh` 36 PASS，都是 0 FAIL。
- **進版：** rc.4 只出 D-164、D-165，不等 SA-210。rc.4 部署後，backport 要改以 rc.4 為基底重開；qa 改好腳本並通過後，由 PM 把 `365d70e4fa60` 改回 v0.10.0，再封存、出下一個 rc。

**qa（2026-12-23）：`SA-210.sh` 的 stub 已修正（a01d181cf），#5 在合併版與 main 都通過。**

- 改法：只看最後一段輸入，其中有多個關鍵字時以最後出現的為準；`typed-while-busy` 回 `OTHER-REPLY`。所有判定條件都沒有改。
- 兩個執行檔結果相同：14 PASS、1 FAIL、1 SKIP。FAIL 是 #12，只有左右鍵移動游標不符（SA-303）；SKIP 是 #10（cargo test）。

| 執行檔 | sha256 前 16 碼 | log |
|---|---|---|
| v0.10.0 合併版 `c77535782` | `339da3668ba8ea1f` | `/home/ubuntu/Workspace/ommd-sandbox/q/8HUV/log` |
| main `c8038656a`（CI run 51167844894，含 #653） | `1dc82dccdb6faab4` | `/home/ubuntu/Workspace/ommd-sandbox/q/et1T/log` |
