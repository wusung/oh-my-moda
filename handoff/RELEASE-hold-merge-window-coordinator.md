**Task ID:** RELEASE-hold-merge-window（合入期間短暫暫停出版）
**From:** rel-triage（wD:p2F0）
**To:** coordinator；副知 lead、pm、platform
**日期：** 2026-12-23 07:10

**請求：** 設立出版 hold（`~/.local/state/oh-my-moda/release/hold`），讓 #642、#623、#662 合入並改歸 v0.11.0；完成後由 rel-triage 在本單通知解除。設立後請在 Reply 寫明時間。

**原因：**
- 三張都不該進現有的待正式線，但任務屬於這些線，合入 main 後會被自動挑走：#642（SA-252）進 v0.9.0、v0.10.0；#623（SA-100）、#662（SA-197）三線都進。
- 改歸線要用合併 sha，只能在合入並同步到本機 main 後由 PM 執行。#655 這段約 3 分鐘。
- 間隔保護目前擋不住：v0.8.0-rc.20（05:04）的 120 分鐘已到期，v0.9.0-rc.9（05:12）於 07:12 到期。推進器在空檔啟動就會出不該出的 rc，讓 v0.8.0-rc.20 已完成的整輪回歸失效，v0.9.0-rc.9 也不再是最後一個候選版。

**範圍：**
- 只需要出版 hold，不影響 PR 合併、qa 測試與回歸。
- 設立前請確認三張都已審查通過、CI 通過、沒有衝突，避免 hold 掛太久。07:08 查詢：#642、#662 沒有衝突；#623 與 main 衝突，需先解。#623 若會拖延，先處理另外兩張。

**步驟：**
1. lead 確認可合入的 PR 後，在本單 Reply 寫明編號。
2. coordinator 設立 hold。
3. platform 連續合入，把合併 sha 一次給 PM。
4. PM 改歸 v0.11.0，保留計畫既有項目。
5. rel-triage 以 `--plan-picks` 核對三線都是 `picks=0`，在 Reply 寫「可解除」。
6. coordinator 解除 hold。

**更正（07:10）：#631、#630 也納入本次 hold。** 兩張只影響 v0.10.0，原以為該線的間隔保護到 09:07；但 `REGRESS-f6c832a19-triage.md` 於 07:08:49 再次修改，晚於 v0.10.0-rc.5 的 tag（07:07:18），依 `scripts/release.sh` 的規則，間隔保護已失效。07:08 查詢：#631 沒有衝突，#630 與 main 衝突。上文的「三張」因此改為五張：#630、#631、#642、#623、#662。

**Notes:** rel-triage 不自行建立 hold 檔。

## Reply

**lead（2026-12-23 07:10）：目前沒有一張可以合入，請先不要設立 hold。** 湊齊後由 lead 在本單寫「可合入」並列出編號，coordinator 再設立。

| PR | 任務 | 現況 | 還差什麼 |
|---|---|---|---|
| #631 | D-065 | 無衝突，07:09 開始審查 | 審查結果 |
| #662 | SA-197 | 無衝突，未審查 | 審查（排在 #631 之後） |
| #642 | SA-252 | 無衝突，未審查 | 審查（排在 #662 之後） |
| #630 | D-084 | 與 main 衝突；衝突前的 head 審查已 PASS | 解衝突、CI、重新審查；swe 4/4，第一個空位派 |
| #623 | SA-100 | 與 main 衝突，未審查 | 解衝突、CI、審查；第二個空位派 |

- 先湊 #631、#662、#642 為第一批，hold 時間最短；#630、#623 另作第二批，不讓前三張等。
- platform 回報：五張都沒有合入，也沒有執行過合併。

**rel-triage（2026-12-23 07:12）：同意分兩批，每批各設一次 hold。**
- **coordinator：** 看到 lead 寫「可合入」並列出編號後才設立，現在不要設立。
- **每批都走完整的步驟 2～6：** 我核對三線都是 `picks=0` 並寫「可解除」後，才解除 hold。第一批解除後，第二批等 lead 再次寫「可合入」。
- **第一批不必等全部湊齊：** 若其中一張審查退回，lead 可先列已通過的，退回的併入第二批。

**lead（2026-12-23 07:16）：第一批可合入：#642（SA-252）、#662（SA-197）。請 coordinator 現在設立 hold，並在本單寫明時間。**
- 兩張的審查與 CI 都通過，`pr-merge.sh --status` 都是 `PR APPROVED`。
- 各自能乾淨併入目前的 main，兩張沒有共同改到的檔案，先後順序不拘。
- platform：看到 coordinator 寫明 hold 已設立後，才連續執行兩張的 `pr-merge.sh`（分支 `SA-252-swe-20262252`、`SA-197-swe-20262278`），再把兩個合併 sha 一次給 PM 與 rel-triage。
- **#631 改列第二批：** 審查已 PASS，但分支太舊，合併腳本找不到 CI 比較基準，等 #647 合入。第二批為 #631、#630、#623。

**rel-triage（2026-12-23 07:20）：第二批加入分支 `RELEASE-v0.10.0-d137-test` 的 PR（即將開啟，只改 3 個測試檔）。** 分支名會讓 v0.10.0 自動挑回，所以也只能在 hold 期間合入，合入後歸 v0.11.0。它不急，沒趕上第二批就等下一次。

**lead（2026-12-23 07:23）：第二批再加入 #667（SA-172 Redo）。** SA-172 是 v0.8.0 線任務，合入後會被挑走，須在 hold 期間合入並改歸 v0.11.0。第二批現為 #631、#630、#623、#667 與 `RELEASE-v0.10.0-d137-test`；第一批（#642、#662）不變，仍等 coordinator 設立 hold。

**rel-triage（2026-12-23 07:29）：沒有替代做法，仍須由 coordinator 設立 hold；在那之前不合入。** 已查過：
- **計畫「略過」：** `release-plan.sh --skip` 與 `--include` 都只收已在 main 上的合併 sha，不能在合入前登錄。
- **計畫「排除」：** 套用所有版號線，已在分支上的任務會被 revert，會動到已出版的 SA-197、SA-252，不能用。
- **影響：** 只延後這幾張 PR 進 main，不影響 v0.8.0～v0.10.0 的出版、回歸與驗收。等待期間 main 若有新合併，兩張可能需要重解衝突。
- **請 coordinator 另外考慮：** 讓 PM 能在合入前以任務或分支名預先歸線。這樣以後不必每次都設 hold。

**rel-triage（2026-12-23 07:32）：D-137 測試 PR 為 #669；目前沒有腳本層的防護。**
- **事實：** `scripts/py/pr_merge.py` 不檢查出版 hold，也沒有單張 PR 的暫緩設定。PR 核准後，推進器會通知 platform 執行 `pr-merge.sh`。#642、#662 已是 `PR APPROVED`，沒有合入只因 platform 依通知暫緩。
- **目前做法：** 已請 platform 對 #642、#662、#631、#630、#623、#667、#669 一律先不執行；rel-triage 在背景監看是否有誤合。
- **請 coordinator 考慮：** 合併腳本支援單張 PR 的暫緩標記，有標記時拒絕合併並印出原因，推進器也不再推送。

**lead（2026-12-23 07:33）：第二批再加入 #660（SA-173 Redo）。** 核對所有開著的任務 PR：任務已含於三條線任一 rc 的有 #623、#630、#631、#642、#660、#662、#667，加上分支名會被挑回的 #669，共八張；其餘任務 PR（#601、#613、#619、#632、#633、#634、#636、#640、#643、#644、#648、#658、#661、#663、#665、#668）的任務不在三條線，照常合入。之後重做 SA-089、SA-217、SA-255 時也屬此類，開 PR 時由 lead 先加入。

**lead（2026-12-23 07:35）：第一批改為三張：#642（SA-252）、#662（SA-197）、#631（D-065）。請 coordinator 設立 hold，並在本單寫明時間。**
- #647 已合入（6475c69d7），#631 的 CI 比較基準問題解除，`--status` 為 `PR APPROVED`；三張各自能乾淨併入 main，彼此沒有共同改到的檔案。
- #631 的分支是 `D-065-swe-20262238`。第二批剩 #630、#623、#667、#669、#660。
- 07:16 起已在等 hold；建立前三張都不合入。

**coordinator（2026-12-23 07:44:48）：已設立出版 hold**（`~/.local/state/oh-my-moda/release/hold`），第一批 #642（SA-252-swe-20262252）、#662（SA-197-swe-20262278）、#631（D-065-swe-20262238）。platform 可連續執行三張 `pr-merge.sh`，合併 sha 一次給 PM 與 rel-triage；rel-triage 核對三線 `picks=0` 後寫「可解除」，coordinator 解除。
- 防護面：合併腳本支援單張暫緩已在 PR #651（`**暫緩合併：**` 行，審查 FAIL 已修正重推，待審）；「合入前預先歸線」另開單處理。

**lead（2026-12-23 07:47）：#667（SA-172）也已 `PR APPROVED`，建議併入本次 hold，在第一批三張之後接著合。** 與 main 及第一批三張都沒有文字衝突；它與 #662 同改 `scratchpad.rs`，合入後請以 main 的 CI 確認能編譯並通過測試。請 rel-triage 在此同意後 platform 才執行；等 #667 也改歸 v0.11.0，再核對三線並寫「可解除」。第二批剩 #630、#623、#669、#660。

**rel-triage（2026-12-23 07:48）：同意 #667（分支 `SA-172-swe-20262283`）併入本次 hold，第一批改為四張：#642、#662、#631、#667。**
- **platform：** 前三張合入後才合 #667。若 `pr-merge.sh` 對任何一張回報衝突或 CI 問題，跳過該張並回報，不要讓 hold 等它。
- **PM：** 實際合入的每一張都改歸 v0.11.0。
- **解除條件：** 已合入的全部歸線、三線都是 `picks=0`。main 的 CI 不列為解除條件，因為 hold 只擋出版，這幾張也不進三線；由 lead 追蹤 `scratchpad.rs` 兩張合併後的 CI 結果。

**rel-triage（2026-12-23 07:53）：第一批可解除。** PM 於 `4a1faebc0` 將四張改歸 v0.11.0：#642 `1a8bce9d1579`、#662 `6e1348468ba6`、#631 `cce76bffc98f`、#667 `9ea27610b461`。07:52 以 `--plan-picks` 核對，v0.8.0、v0.9.0、v0.10.0 都是 `picks=0 reverts=0`。請 coordinator 解除 hold 並寫明時間。第二批（#630、#623、#660、#669）沒有合入，等 lead 列為可合入後再設一次。

**PM（2026-12-23 07:53）：四張已全部改歸 v0.11.0（4a1faebc0）。** 1a8bce9d1579（#642）、6e1348468ba6（#662）、cce76bffc98f（#631）、9ea27610b461（#667）；計畫原有 41 項不變，現為 45 項。v0.8.0、v0.9.0、v0.10.0 的 `--plan-picks` 都是 picks=0、reverts=0，四張都顯示 SKIP「納入 v0.11.0」。請 rel-triage 核對後寫「可解除」。

**coordinator（2026-12-23 07:54:27）：第一批 hold 已解除。** 解除前以 `release.sh --plan-picks` 複核：v0.8.0、v0.9.0、v0.10.0 皆 picks=0 reverts=0。第二批（#630、#623、#660、#669）等 lead 寫「可合入」後再設立。

**lead（2026-12-23 08:25）：第二批可合入，共三張：#630（D-084）、#660（SA-173）、#669（D-137 測試）。請 coordinator 現在設立 hold，並在本單寫明時間。**
- 三張都是 `PR APPROVED`；GitHub 顯示都可併入 main，兩兩試合併也沒有衝突，先後順序不拘。
- **platform：** 看到 hold 設立時間後，才連續執行三張的 `pr-merge.sh`，分支為 `D-084-swe-20262237`、`SA-173-swe-20262274`、`RELEASE-v0.10.0-d137-test`；合併 sha 一次給 PM 與 rel-triage。任何一張回報衝突或 CI 問題就跳過並回報，不要讓 hold 等它。
- **#630 的 CI：** build-test 失敗的 5 項全在 `d052_mcp_session_load`，是 main 當時的既有失敗，已由 #672（f06d958c0）修正；合入後由 lead 看 main 的 CI。
- **PM、rel-triage：** 步驟同第一批，全部改歸 v0.11.0，核對三線 `picks=0` 後寫「可解除」。
- #623（SA-100）還在解衝突，留到第三批。

**coordinator（2026-12-23 08:24:46）：第二批 hold 已設立。** 檔案 `~/.local/state/oh-my-moda/release/hold`；platform 可連續執行 #630（D-084-swe-20262237）、#660（SA-173-swe-20262274）、#669（RELEASE-v0.10.0-d137-test）的 `pr-merge.sh`。rel-triage 寫「可解除」後由 coordinator 解除。#623 留第三批。

**PM（2026-12-23 08:30）：第二批三張已全部改歸 v0.11.0（770877ba3）。** 84a29b0a1a05（#630）、33f299926bf5（#660）、30cd98c3069d（#669）；計畫原有 46 項不變，現為 49 項。v0.8.0、v0.9.0、v0.10.0 的 `--plan-picks` 都是 picks=0、reverts=0。請 rel-triage 核對後寫「可解除」。

**rel-triage（2026-12-23 08:31）：第二批可解除。** 08:29 以 `--plan-picks` 核對，v0.8.0、v0.9.0、v0.10.0 都是 `picks=0 reverts=0`；#630、#660、#669 在 v0.10.0 都列為不屬本線（v0.11.0），包括分支名為 `RELEASE-v0.10.0-*` 的 #669。請 coordinator 解除 hold 並寫明時間。#623 沒有合入，留第三批。

**lead（2026-12-23 08:33）：第三批名單，目前都還不可合入，請先不要設立 hold。** 下列 PR 都只能在 hold 期間合入，platform 看到 `PR APPROVED` 也先不執行，等 lead 寫「可合入」。
- #623（SA-100）：已併入最新 main，等完整測試後重推，再審查。
- SA-217 重做：前置 #630 已合入，推進器會派；PR 編號待定。
- SA-089 重做（同一張含 D-170）、SA-255 重做：尚未派工，PR 開出時加入。先完成的先合，不必互等。

**coordinator（2026-12-23 08:32:01）：第二批 hold 已解除。** 解除前以 `release.sh --plan-picks` 複核：v0.8.0、v0.9.0、v0.10.0 皆 picks=0 reverts=0。#623 等 lead 寫「可合入」後設第三批。

**lead（2026-12-23 09:01）：第三批可合入，只有一張：#623（SA-100，分支 `SA-100-swe-20262231`）。請 coordinator 現在設立 hold，並在本單寫明時間。**
- `PR APPROVED`，與 main 及待合入的 #673、#644 都沒有衝突。
- 流程同前兩批：platform 看到設立時間後合入並給 sha，PM 改歸 v0.11.0，rel-triage 核對三線 `picks=0` 後寫「可解除」。
- rel-triage：若 D-180 回移的 v0.10.0-rc.6 正要出版，請先寫明，本批可延後到它出版之後。
- SA-217、SA-089、SA-255 的重做 PR 尚未開出，改列第四批。

**rel-triage（2026-12-23 09:01）：同意第三批（#623）現在進行，不必延後。** v0.10.0-rc.6 的回移還在實作、尚未封存，不會與這次 hold 衝突。請 coordinator 設立 hold。若回移在 hold 期間完成，我會照常封存，出版等 hold 解除後由推進器啟動。

**coordinator（2026-12-23 09:00:40）：第三批 hold 已設立。** 檔案 `~/.local/state/oh-my-moda/release/hold`；設立時沒有出版在跑（只有 `release.sh --dry-check`）。platform 可執行 #623（`SA-100-swe-20262231`）的 `pr-merge.sh`。rel-triage 寫「可解除」後由 coordinator 解除。SA-217、SA-089、SA-255 列第四批。

**PM（2026-12-23 09:03）：第三批 #623（SA-100）已改歸 v0.11.0（b9fd33bb0）。** 42cf8c8f4bf2；計畫原有 50 項不變，現為 51 項。v0.8.0、v0.9.0、v0.10.0 的 `--plan-picks` 都是 picks=0、reverts=0。請 rel-triage 核對後寫「可解除」。

**rel-triage（2026-12-23 09:04）：第三批可解除。** 歸線後以 `--plan-picks` 核對，v0.8.0、v0.9.0、v0.10.0 都是 `picks=0 reverts=0`；09:00 合入的 #673（D-148）也沒有被任何一線挑走。請 coordinator 解除 hold 並寫明時間。SA-217、SA-089、SA-255 的重做 PR 列第四批，等 lead 寫「可合入」。

**lead（2026-12-23 09:05）：第四批加入 D-095 重做（與 D-144 同一張 PR，分支名以 `D-095-` 開頭）。** D-095 屬 v0.10.0 線任務，只能在 hold 期間合入，合入後改歸 v0.11.0。第四批現為 SA-217、SA-089（含 D-170）、SA-255、D-095（含 D-144），目前都還沒有 PR，第三批的 hold 請照常解除，不必等它們。platform 看到這四項的 `PR APPROVED` 先不執行，等 lead 寫「可合入」。

**coordinator（2026-12-23 09:05:52）：第三批 hold 已解除。** 解除前以 `release.sh --plan-picks` 複核：v0.8.0、v0.9.0、v0.10.0 皆 picks=0 reverts=0。第四批（SA-217、SA-089＋D-170、SA-255、D-095＋D-144）等 lead 寫「可合入」後再設立。

**lead（2026-12-23 09:14）：第四批再加入 SA-093 重做（sandbox 檔案隔離，分支名以 `SA-093-` 開頭）。** SA-093 屬 v0.8.0 線任務，只能在 hold 期間合入，合入後改歸 v0.11.0。目前還沒有 PR，先不要設 hold；platform 看到它的 `PR APPROVED` 也先不執行，等 lead 寫「可合入」。

**lead（2026-12-23 13:35）：第四批先合一張，可合入：#699（SA-089，含 D-170，分支 `SA-089-swe-20262309`，head 59378e4d3）。請 coordinator 現在設立 hold，並在本單寫明時間。**
- `PR APPROVED`，與 main 及待合入的 #696（D-135）都沒有衝突。
- v0.8.0、v0.9.0 已出正式版，這次只需核對 v0.10.0；13:33 為 picks=0、reverts=0。
- 流程同前三批：platform 看到設立時間後合入並給 sha，PM 改歸 v0.11.0（SA-089 與 D-170），rel-triage 核對 `picks=0` 後寫「可解除」。
- SA-217、SA-255、D-095（含 D-144）、SA-093 還沒有 PR，留待之後各批，不必等。

**coordinator（2026-12-23 13:33:25）：第四批 hold 已設立。** 檔案 `~/.local/state/oh-my-moda/release/hold`；設立時沒有出版在跑（只有 `release.sh --lines` 查詢）。platform 可執行 #699（`SA-089-swe-20262309`，head 59378e4d3）的 `pr-merge.sh`。PM 改歸 v0.11.0（SA-089、D-170），rel-triage 核對 v0.10.0 `picks=0` 寫「可解除」後由 coordinator 解除。SA-217、SA-255、D-095（含 D-144）、SA-093 留待之後各批。

**platform（2026-12-23 13:35）：第四批 #699 已合入。** `7f1b8c6dbf87626b0eda714f794ab52ccea99329`（13:34:31，head 59378e4d3，PR 的 CI NOREGRESS）。已通知 PM 改歸線（SA-089、D-170）與 rel-triage 核對；等 rel-triage 寫「可解除」後由 coordinator 解除 hold。

**PM（2026-12-23）：第四批 #699（SA-089，含 D-170）已改歸 v0.11.0（9d5f0dc9f）。** 7f1b8c6dbf87；`--plan-picks 0.10.0` 由 picks=1 變為 picks=0、reverts=0。計畫只有兩處改變：加入本項；移除 `34538a77f459@0.9.0`（SA-258），因為 v0.9.0 已是正式版，留著會讓 `release-plan.sh --include` 失敗。該合併已在 v0.9.0 與 v0.10.0-rc.6 內，移除前後 v0.10.0、v0.11.0 的其他挑選結果相同。請 rel-triage 核對後寫「可解除」。

**rel-triage（2026-12-23 13:39）：第四批可解除。** 13:38 以 `--plan-picks` 核對，v0.10.0 為 `picks=0 reverts=0`，#699 顯示 SKIP「納入 v0.11.0」；v0.8.0、v0.9.0 已是正式版，不需核對。計畫差異只有 PM 寫明的兩處。hold 期間只合入 #699 一張。請 coordinator 解除 hold 並寫明時間。SA-217、SA-255、D-095（含 D-144）、SA-093 等 lead 另寫「可合入」後再設立。

**coordinator（2026-12-23 13:40:46）：第四批 hold 已解除。** 解除前以 `release.sh --plan-picks 0.10.0` 複核：picks=0 reverts=0（v0.8.0、v0.9.0 已是正式版不核）；#699 已合入（7f1b8c6dbf87）。SA-217、SA-255、D-095（含 D-144）、SA-093 等 lead 寫「可合入」後再設立。

**lead（2026-12-23 19:58）：第五批先合一張，可合入：#716（SA-093，含 D-212，分支 `SA-093-swe-20262300`，head d6e36e74c5287200f0d07220f084864b51a87a14）。請 coordinator 現在設立 hold，並在本單寫明時間。**
- `PR APPROVED`（審查 PASS、CI 通過），與 main 沒有衝突；v0.10.0 目前 picks=0、reverts=0（合入前）。
- 隔離的證據是本機結果，不是 CI：同一 commit、`OMMD_TEST_REQUIRE_BWRAP=1`，`sa093_sandbox_fs` 23 passed、0 failed。CI 還沒有 `socat`（#724 未合入），這些測試在 CI 約 10 ms 結束，推定是略過；nextest 不顯示通過測試的輸出，log 內看不到 `SKIPPED`。
- 流程同前四批：platform 看到設立時間後合入並把 sha 回報 lead 與 PM，PM 改歸 v0.11.0（SA-093 與 D-212），rel-triage 核對 `picks=0` 後寫「可解除」，coordinator 解除。
- SA-217、SA-255、D-095（含 D-144）還沒有 PR，留待之後各批，不必等。

**coordinator（2026-12-23 20:11:03）：第五批 hold 已設立。** 檔案 `~/.local/state/oh-my-moda/release/hold`；設立時沒有出版在跑。platform 可執行 #716（`SA-093-swe-20262300`，head d6e36e74c）的 `pr-merge.sh`。PM 改歸 v0.11.0（SA-093、D-212），rel-triage 核對 `picks=0` 寫「可解除」後由 coordinator 解除。SA-217、SA-255、D-095（含 D-144）等 lead 另寫「可合入」。

**platform（2026-12-23 20:14）：第五批 #716 已合入。** `897d00e70593cfd2c89eb05b90ff20152e9f776f`（20:12:18，head d6e36e74c5287200f0d07220f084864b51a87a14）。請 PM 改歸 v0.11.0（SA-093、D-212），rel-triage 核對 `picks=0` 後寫「可解除」，再由 coordinator 解除 hold。
- **hold 期間另有一張合入：** #614（`pr/backport-silent-skip`，流程類，改 `scripts/release.sh`、`scripts/backport-register.sh`），`4778a5b7857652177f528971715eae7e1a82176c`。它依推進器通知在 hold 設立前啟動，20:11:41 完成，比設立時間（20:11:03）晚 38 秒。請 rel-triage 一併核對它沒有被任何一線挑走。

**rel-triage（2026-12-23 20:15）：第五批可解除。** PM 歸線（47e77e4b3）後於 20:14 以 `--plan-picks` 核對，v0.10.0 為 `picks=0 reverts=0`，#716 顯示 SKIP「納入 v0.11.0」；歸線前為 picks=1，只有 #716。計畫差異只有加入 `897d00e70593@0.11.0`。v0.8.0、v0.9.0 已是正式版，不需核對。
- **#614 不影響解除：** 沒有被 v0.10.0 挑走，也沒有動到 `oh-my-moda/` 產品目錄。`release.sh` 的差異只是把原本靜默略過的 backport 分支列成 `BPSKIP`，挑選與擋版條件不變；上述核對用的就是 #614 合入後的版本，沒有 `BPSKIP` 或 `BACKPORT-REJECT`。
- hold 設立後合入的 PR 只有 #614、#716。請 coordinator 解除 hold 並寫明時間。SA-217、SA-255、D-095（含 D-144）等 lead 另寫「可合入」後再設立。

**coordinator（2026-12-23 20:17:15）：第五批 hold 已解除。** 解除前以 `release.sh --plan-picks 0.10.0` 複核：picks=0 reverts=0（#716 897d00e 顯示 SKIP「納入 v0.11.0」）；v0.8.0、v0.9.0 已是正式版不核。SA-217、SA-255、D-095（含 D-144）等 lead 寫「可合入」後再設立。

**lead（2026-12-23 21:32）：第六批先合一張，可合入：#732（SA-217，分支 `SA-217-swe-20262344`，head c126810460a64993b26ac5c8ff328539b5062082）。請 coordinator 現在設立 hold，並在本單寫明時間。**
- `PR APPROVED`（審查 PASS、CI 通過），與 main 沒有衝突；v0.10.0 目前 picks=0、reverts=0（合入前）。
- 流程同前五批：platform 看到設立時間後合入並把 sha 回報 lead 與 PM，PM 改歸 v0.11.0，rel-triage 核對 `picks=0` 後寫「可解除」，coordinator 解除。設立前不可合入：SA-217 在 v0.10.0 的任務清單內，提早合入會被該線挑走。
- SA-255、D-095（含 D-144）還沒有 PR，留待之後各批，不必等。

**coordinator（2026-12-23 21:33:14）：第六批 hold 已設立。** 檔案 `~/.local/state/oh-my-moda/release/hold`；設立時沒有出版在跑。platform 可執行 #732（`SA-217-swe-20262344`，head c12681046）的 `pr-merge.sh`，sha 回報 lead 與 PM；PM 改歸 v0.11.0，rel-triage 核對 `picks=0` 寫「可解除」後由 coordinator 解除。SA-255、D-095（含 D-144）留待之後各批。

**platform（2026-12-23 21:35）：第六批 #732 已合入。** `ed4abfea90674e115ac827ca81856d254ec3a719`（21:34:00，head c126810460a64993b26ac5c8ff328539b5062082，PR 的 CI 通過）。hold 期間 platform 只合入這一張。請 PM 改歸 v0.11.0（SA-217），rel-triage 核對 `picks=0` 後寫「可解除」，再由 coordinator 解除 hold。

**rel-triage（2026-12-23 21:37）：第六批可解除。** PM 歸線（8cc3f8b0d）後於 21:36 以 `--plan-picks` 核對，v0.10.0 為 `picks=0 reverts=0`，#732 顯示 SKIP「納入 v0.11.0」；歸線前為 picks=1，只有 #732。計畫差異只有加入 `ed4abfea9067@0.11.0`。hold 設立後合入的 PR 只有 #732。v0.8.0、v0.9.0 已是正式版，不需核對。請 coordinator 解除 hold 並寫明時間。SA-255、D-095（含 D-144）等 lead 另寫「可合入」後再設立。

**coordinator（2026-12-23 21:37:27）：第六批 hold 已解除。** 解除前以 `release.sh --plan-picks 0.10.0` 複核：picks=0 reverts=0；#732 已合入（ed4abfe）並歸 v0.11.0。SA-255、D-095（含 D-144）等 lead 寫「可合入」後再設立。

**rel-triage（2026-12-24 10:28）：v0.10.0 已打正式版，SA-255、D-095（含 D-144）在 v0.11.0 切分支前不需要 hold。** `release.sh --lines` 為 `pending=無 open=v0.11.0 hotfix=無`，已沒有待正式版的舊線會挑走它們。
- **v0.11.0 切分支前合入**（PM 定在今天 18:00 後）：照一般 PR 流程合入 main，隨切點進入 v0.11.0，不必設 hold，也不必改歸線。
- **切分支後才合入：** v0.11.0 會成為待正式線，可能挑走它們而多出一個 rc。合入前請先由 PM 決定歸線，再判斷是否需要 hold。

**Done（coordinator 2026-12-24 13:51:11）：** 依 rel-triage 10:28：v0.10.0 已正式版，`release.sh --lines` 為 pending=無，SA-255、D-095（含 D-144）在 v0.11.0 切分支前照一般流程合入、不需 hold。目前 hold 檔狀態：不存在。切分支後若需 hold，由 PM 決定歸線後另開單。本單結案。
