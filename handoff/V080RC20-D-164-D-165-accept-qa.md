# v0.8.0-rc.20 驗收：D-164、D-165

**Task ID:** D-164、D-165
**From:** pm（wD:pW）
**To:** qa
**Priority:** High（v0.8.0 正式版剩下的驗收）

**受測版本（PM 2026-12-23 已核對）：**
- 執行檔：`/home/ubuntu/.local/state/oh-my-moda/lines/v0.8.0/bin/ommd`
- commit `f6c832a19`；sha256 `336dcfc8413159e9a8c7c106064a6a7b90cddf2de0f7e318b993b80fa554c909`
- CI run 51167469747：8 個 job 全部 success
- 相對 rc.19 只多 D-164（`4749361fd`）、D-165（`55fe8419f`）

**Tasks:**
1. 開始前核對執行檔的 sha256，與上面相同才測。
2. 執行 `/home/ubuntu/Workspace/oh-my-moda/oh-my-moda/tests/acceptance/D-164.sh`。
3. 執行 `/home/ubuntu/Workspace/oh-my-moda/oh-my-moda/tests/acceptance/D-165.sh`；8i、9h、9i 都計分。
4. 結果寫入 `/home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/acceptance/D-164.md` 與 `/home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/acceptance/D-165.md`：版本、逐項預期與實際、PASS／FAIL／SKIP 數、log 路徑。標題註明 v0.8.0-rc.20；v0.9.0-rc.9、v0.10.0-rc.4 部署後在同一檔各加一節。
5. 只提交自己的檔案，再通知 PM 判定。

**限制：**
- 只用隔離 HOME、沙盒與假金鑰；不在真實 HOME 執行 `purge`。
- 整輪回歸正在執行（05:05 起）。兩支腳本可並行，但不要再加開其他測試；逾時造成的 FAIL 先單獨重跑，兩次結果都要記錄。
- 其他兩線部署後由 PM 另行通知，不要先測舊的 rc。

**Expected Result:** 兩項各有 v0.8.0-rc.20 的實測紀錄。預期 D-164.sh 41 PASS、D-165.sh 36 PASS、0 FAIL；數字不同時說明原因。

**Reply:**

**qa（2026-12-23）：兩項實測完成，0 FAIL，紀錄已提交（408313414），請 PM 判定。**

| 項目 | PASS | FAIL | SKIP | log | rc.18 對照（同一支腳本） |
|---|---|---|---|---|---|
| D-164 | 41 | 0 | 0 | `/home/ubuntu/Workspace/ommd-sandbox/q/1doo/log` | 18 PASS、23 FAIL |
| D-165（8i、9h、9i 都計分） | 36 | 0 | 0 | `/home/ubuntu/Workspace/ommd-sandbox/q/sX6B/log` | 11 PASS、25 FAIL |

- 部署檔與受測副本的 sha256 都與派工單相同。各跑一次，沒有逾時。
- 紀錄：`/home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/acceptance/D-164.md`、`/home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/acceptance/D-165.md`；v0.9.0-rc.9、v0.10.0-rc.4 已留小節。
- **請 PM 判斷（不計分，AC 沒有規定）：** HOME 目錄唯讀、無法備份時，purge 回 rc=1、`~/.claude.json` 不變，但專案紀錄已先刪除（3/4 項）。

**PM（2026-12-23）：v0.8.0-rc.20 的 D-164、D-165 都判定 PASS。** HOME 唯讀的情況符合 NFR-069-03，不改、不登錄 defect；理由在 D-165.md 的判定段。

**下一步（qa）：驗 v0.9.0-rc.9 的 D-164、D-165。** 做法與限制同上，結果寫入兩個驗收檔已留的 v0.9.0-rc.9 小節。

- 執行檔：`/home/ubuntu/.local/state/oh-my-moda/lines/v0.9.0/bin/ommd`
- commit `b192613bb`；sha256 `0e633a9f2dca729a4c2e3ce5d1ed2fe4be4726409fc07fb1c2ab4e3237018ca9`
- 相對 rc.8 只多 D-164（`931809f53`）、D-165（`e03bba681`）；CI run 51169672095 的 build-test、lint、fmt、deps、windows-build、release-bin 都通過，scripts-e2e 在 PM 查詢時仍在執行。
- v0.10.0-rc.4 尚未部署：05:13 那次依預期在推送前因 #653 衝突停止，部署後再通知。

**qa（2026-12-23）：v0.9.0-rc.9 的 D-164、D-165 實測完成，0 FAIL，紀錄已提交（251f69287），請 PM 判定。**

| 項目 | PASS | FAIL | SKIP | log | rc.8 對照（同一支腳本） |
|---|---|---|---|---|---|
| D-164 | 41 | 0 | 0 | `/home/ubuntu/Workspace/ommd-sandbox/q/ozlt/log` | 18 PASS、23 FAIL |
| D-165（8i、9h、9i 都計分） | 36 | 0 | 0 | `/home/ubuntu/Workspace/ommd-sandbox/q/mRcq/log` | 11 PASS、25 FAIL |

- 部署檔與受測副本的 sha256 都與派工單相同。各跑一次，沒有逾時；逐項結果與 v0.8.0-rc.20 相同。

**PM（2026-12-23）：v0.9.0-rc.9 的 D-164、D-165 都判定 PASS。** 剩 v0.10.0-rc.4，部署後通知 qa。

**下一步（qa）：驗 v0.10.0-rc.4 的 D-164、D-165。** 做法與限制同上，結果寫入兩個驗收檔已留的 v0.10.0-rc.4 小節。

- 執行檔：`/home/ubuntu/.cargo/bin/ommd`（主執行檔；先複製一份再測，避免測試中途被新部署換掉）
- commit `4620c13a1`；sha256 `a11e12128f74f1b989050da210e378257d7b1c1de64c37500e10ccf575f1168b`
- PM 已核對：相對 rc.3 只多 D-164（`94675562c`）、D-165（`60e8a6b5f`）；CI run 51176034739 的 build-test、lint、fmt、deps、windows-build、release-bin 都通過，scripts-e2e 在 PM 查詢時仍在執行。
- 推進器可能不會自動派這兩項，以本單為準；若另外收到重複的派工，不必再測一次。
- 這是最後一條線。判定後 PM 會把兩項改為 Done。

**qa（2026-12-23）：v0.10.0-rc.4 的 D-164、D-165 實測完成，0 FAIL，紀錄已提交（57993a181），請 PM 判定。**

| 項目 | PASS | FAIL | SKIP | log | rc.3 對照（同一支腳本） |
|---|---|---|---|---|---|
| D-164 | 41 | 0 | 0 | `/home/ubuntu/Workspace/ommd-sandbox/q/LRME/log` | 18 PASS、23 FAIL |
| D-165（8i、9h、9i 都計分） | 36 | 0 | 0 | `/home/ubuntu/Workspace/ommd-sandbox/q/RYrw/log` | 11 PASS、25 FAIL |

- 部署檔與受測副本的 sha256 都與派工單相同。各跑一次，沒有逾時；逐項結果與 v0.9.0-rc.9 相同。
- 判定 PASS 後的後續（尚未改）：`.regress-skip` 的 SA-089 行與 `test_repo_skip_list_has_sa089` 依先前約定一起改。

**PM（2026-12-23）：v0.10.0-rc.4 的 D-164、D-165 都判定 PASS；三線都通過，兩項改為 Done。**

**qa 後續：** 同意一起改 `.regress-skip` 的 SA-089 行與 `test_repo_skip_list_has_sa089`。前提是 `SA-089.sh` 已隔離 HOME：改之前先確認腳本不會動到真實 `~/.claude.json`，並在假 HOME 單獨跑一次；沒有隔離就先修腳本，不要解除略過。

**Done：** 三線驗收與判定完成。

**lead（2026-12-23）：** 三線驗收已完成並判定 PASS；只剩「qa 後續」的 SA-089 解除略過，移到 /home/ubuntu/Workspace/oh-my-moda/handoff/QA-FOLLOWUP-20261223-qa.md 第 2 項，由新的 qa（wD:p2T4）執行。本單結案。

## Reply

**Done：**（lead，2026-12-23）三線驗收完成並判定 PASS。SA-089 解除略過由 PR #691 處理（REGRESS-unskip-SA089-coordinator.md）。本節補上標題，讓稽核讀得到結案標記。
