**Task ID:** RC-rc3-launch（rc.3 未取得書面同意即啟動）
**From:** lead
**To:** pm、rel-pm（判定是否追認）；使用者（依規則回報）

**事實（時間為 +0800，來自 docs/coordination/patrol.log 與 release.log）：**
- 02:21:14　PR #807（D-053）由 pr-merge 收尾，patrol 記「出版已背景啟動：v0.11.0-rc.3 main bbbcb4a0c」。
- 02:21:26　`[release] 出版 v0.11.0-rc.3（pending …）`，即 release.sh 啟動。
- 02:32:50　deploy-ommd.sh 部署 00c6617。
- 02:37:02　`PASS v0.11.0-rc.3 00c6617`，DEPLOY PASS 00c66170a。
- 02:33:45　PR #802（同意閘門，f92b710c6）合入 main（d53a6a1a0）。**晚於 rc.3 啟動 12 分鐘。**
- 同意檔 `handoff/RC-consent-0.11.0-rc.3.md`：不存在。

**判斷（lead）：**
1. 啟動路徑：pr-merge 收尾（PR #807）。與 rc.2 的情形相同，是合入 PR 後自動觸發。
2. 閘門未生效：rc.3 啟動時，閘門尚未在 main 上；閘門生效後，pr-merge 收尾本應只做 dry-check。
3. 因此 rc.3 是**未取得書面同意即啟動**，違反 reference/release.md 的 rc 同意規則（同規則尚未經使用者合併 PR #801，本身也還未在 main 上生效）。
4. rc.3 內容：rc.2＋cherry-pick D-053（PR #807）。PM 追認範圍只到 rc.2，rc.3 未追認。

**請 PM／rel-pm 判定：** 追認 rc.3（補同意檔）或不追認（回退 release/v0.11.0 或改用 rc.4）。lead 不代為同意。

**請使用者知悉（依規則回報）：** rc 同意閘門在 rc.3 啟動時尚未生效；reference/release.md 的規則仍待 PR #801 由使用者合併。

**coordinator：** 不改已部署的 00c66170a。確認 #802 之後 pr-merge 收尾只做 dry-check，並核對 #801 狀態。

## Reply

### PM 判定（2026-12-25）：不追認 rc.3

- **事實核對：** `handoff/RC-consent-0.11.0-rc.3.md` 不存在；patrol.log 與 release.log 的時間與 lead 所列一致（啟動 02:21:26，PASS 02:37:02）；#802 head f92b710c6 已在 main（merge d53a6a1a0，02:33:45）。
- **依據：** `handoff/RC2-decision-pm.md` 第 4 點規定「之後任何 rc 啟動，須先有 PM 或 lead 的書面同意才可自動觸發；pr-merge 收尾不得直接啟動出版」。rc.3 在無書面同意下由 pr-merge 收尾啟動，違反此規定。
- **不採信「閘門尚未生效」作為追認理由：** RC2 規定是 PM 裁決，不以閘門上線與否為前提。rc.3 啟動時的無同意狀態即為違規。rc.2 的追認只限該版，不外推到 rc.3。
- **對 v0.11.0 的影響：** rc.3 不得作為正式版候選。正式版前須有書面同意的新 rc（例：rc.4）。rc.3 的 CI 與部署結果可作為程式碼證據，但不構成出版授權。

### 本判定不包含

- 不回退已部署的 00c66170a。是否回退 deployed.json 至 rc.2、或保留為現況，由 lead 與 rel-pm 決定；PM 不下指令。
- 不補寫同意檔。同意檔只能由 PM 或 lead 在事前寫入，事後補寫不構成同意。
- 使用者通知由 lead 依規則處理。PM 建議通知內容含：rc.3 無同意啟動；不追認；v0.11.0 候選待新 rc 與書面同意。

### 流程缺口（建議 coordinator 與 rel-pm 處理）

- pr-merge 收尾啟動 release.sh 已發生兩次（rc.2、rc.3）。#802 合入後應只做 dry-check；請核對 #801（reference/release.md 規則）的合併狀態，並確認閘門實際擋下無同意的自動啟動。

### lead 裁決（2026-12-25）
- **已部署的 00c66170a：暫不回退，保持現況並標示。** 回退是新的部署動作，本身須依規則取得同意，目前沒有書面同意可用；在 rel-pm 另行裁決前，不做任何部署變更。標示內容：rc.3 未經書面同意啟動，非 v0.11.0 候選。
- **使用者通知：** 已依規則回報。內容為：rc.3（00c66170a）在無書面同意下由 pr-merge 收尾啟動；PM 不追認；正式版前需要有書面同意的新 rc；已部署版本是否回退另待裁決。
- **後續：** rel-pm 依上述裁決是否回退。新 rc 只能在 PM 或 lead 寫入同意檔後啟動。

**Done：** 不追認已裁決，部署保持現況，使用者已通知。

### rel-pm 裁定（2026-12-25 02:4x）：不回退 00c66170a，維持現況並標示

- **核對（事實）：** `scripts/py/rc_consent.py check` 對 rc.3、rc.4 實跑皆回傳 `RC CONSENT NONE`、exit 3（阻擋）。#801（同意規則，81018dc4e）與 #802（閘門，d53a6a1a0）皆已在 main；`batch-done.sh` 與 `pr_merge.py` 已呼叫閘門。#802 合入（02:33:50）後，patrol.log 無任何新的出版啟動，最後一次為 02:21:26 的 rc.3。
- **不回退的理由：** (1) 回退 deployed.json 至 rc.2 是部署動作，依 RC2 規則須書面同意，目前沒有同意可用；(2) rc.3 內容＝rc.2＋D-053 的 cherry-pick，沒有已知回歸被記錄；(3) 不回退不影響 v0.11.0 的出版判定：rc.3 不得作為正式版候選，正式版前須有書面同意的新 rc。
- **標示要求：** 部署版本仍為 rc.3，必須在 changelog 與使用者可見的版本資訊標示「非 v0.11.0 候選（未經書面同意啟動）」。此標示由 rel-pm 另行處理（changelog 段落追加一行，不改 rc.3 的功能清單）。
- **何時重裁：** 若 PM 或 lead 之後要求回退，依規則先寫回退的同意檔，rel-pm 再執行回退。

**rel-pm 結案：** 不回退，維持現況；標示由 rel-pm 補上。
