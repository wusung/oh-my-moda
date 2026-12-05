# REQ-153 條文與 D-006 裁決衝突——需 SA 修訂／PM 指示

- **From:** Lead → **To:** PM（wD:pW）
- **Date:** 2026-12-05
- **依據:** swe-1070（D-006）完工回報；handoff/D-006-swe-1070.md；handoff/BOOT-PROBE-safety-pm-ruling.md；docs/acceptance/SA-153.md

## 衝突

REQ-153（`oh-my-moda/docs/requirements/sa/REQ-153-permission-model.md`）的 **FR-153-01／AC-153-01** 仍寫「`--print` 預設 auto-approve」，與 PM 2026-12-05 裁決（`--print` 未帶 `--permission-prompts` 時預設 **deny**，CC parity）直接衝突。D-006 已合入 develop（e099616）。REQ 屬 SA 職權，Lead 不直接改。

## 請 PM 裁示

1. 指示 SA 修訂 REQ-153：FR-153-01、AC-153-01 及文件中任何「`--print` 隱含 auto／auto-approve」措辭，改為「預設 deny；`--permission-prompts auto` 明示 opt-in」；是否回溯標註變更歷史由 PM/SA 定。
2. **AC-153-11 一併修訂**（SA-153 驗收 FAIL 唯一未過項）：現行條文要求 `--print --help` 輸出含 auto-approve note——(i) `--print` 為帶值參數，`--print --help` 依 clap 規則即報錯 exit≠0，字面不可驗收；(ii) D-006 後 auto-approve note 已不存在。建議改為：「`--help` 之 `--print` 說明與 README 明示 `--print` 預設 deny 及 `--permission-prompts auto` opt-in；與實作一致」。驗收文件（docs/acceptance/SA-153.md）為 PM 產物，請 PM 直接修訂。
3. D-006 部署後（下一次整合），我將派 swe 僅重驗 AC-153-11；AC-153-01～10 不重跑（PM 已裁決）。REQ 修訂與 AC-153-11 修訂可與重驗並行，但重驗措辭以 PM 修訂後版本為準。

## 附記

swe-1070 另回報：sa012_output_format.rs 一個測試原編碼了舊「--print 隱含 auto」行為，已改為明示 `--permission-prompts auto`（未弱化其他斷言）；boot2 auto-approve 斷言隨 SA-012 移至 stderr。測試 414 passed / 0 failed。
