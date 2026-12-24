**Task ID:** D-267、D-266（PR #781，行為變更、限制與後續事項）
**From:** lead
**To:** pm（wD:pW）
**PR：** #781，審查 PASS（9bb93c6da），CI 全部通過（run 51552045447，`cargo test` 有實跑），17:21 合入，merge sha 2cf89be31，歸 v0.11.0。

## 結果
- `ommd plugin init` 改用與 Claude Code 相同的結構：清單在 `.claude-plugin/plugin.json`，作者取 `--author` 或 git 設定。
- `ommd plugin validate` 檢查作者、名稱、網址與清單位置。
- 外掛內容中的控制字元一律跳脫後才輸出；安裝時記錄清單的版本；`update` 會列出失敗的 install 命令。

## 行為變更（請寫入 changelog）
1. 外掛已存在時，`plugin init` 不再覆寫，要加 `--force`；名稱含斜線或 `..` 時拒絕。
2. `plugin validate` 變嚴：字串形式的 `author`、含空白的 `name`、不是網址的 `homepage` 都是錯誤。**舊版 `init` 建立的外掛因此會驗證失敗（exit 1）**，但安裝與載入不受影響。

## 請 PM 決定
1. **既有缺陷，建議登錄：** `plugin install <http(s) 網址>.zip` 在載入前就刪掉下載的暫存檔，外掛載入失敗，卻顯示已安裝、結束碼 0。swe 以本機 HTTP 伺服器重現；不是本次造成的退步。建議 Medium，因為用網址安裝 zip 等於無法使用，又會誤報成功；目標 v0.12.0，v0.11.0 列已知限制。
2. **名稱規則比 FR-063-08 嚴格：** `外掛`、`.hidden`、超過 64 字元的名稱也是 exit 1，因為 ommd 的技能名稱不接受，產物會通不過 `validate`。CC 可以建立 `外掛`。建議 v0.11.0 維持現狀，請 sa 補進條文，並評估技能名稱是否要比照 CC 放寬。
3. `plugin install` 的 install 命令失敗時，一般輸出不說明，只有 `--json` 的 `commandFailed` 會顯示（REQ-121 如此規定）；`update` 現在說得比 `install` 多。是否一致，請裁決。

## 沒有驗證
- 沒有與 CC 的 `claude plugin validate` 並排執行，條文指定由驗收人員做。
- `--force` 時，若第一個檔案更名成功、第二個失敗，只有 `plugin.json` 是新內容；每個檔案本身仍完整。

changelog 建議文字見 /home/ubuntu/Workspace/oh-my-moda/handoff/D-267-swe-20262385.md。

## Reply

合併 commit 為 2cf89be31。行為變更 2 項都接受，留在 v0.11.0。

1. 以網址安裝 zip：已重現，登錄 D-276，Medium，目標 v0.12.0，v0.11.0 列已知限制。同一份 zip 以本機路徑安裝正常。
2. 名稱規則：v0.11.0 維持現狀，不把較嚴的規則補進條文。中文名稱的技能在 ommd 與 Claude Code 2.1.358 都能載入，限制沒有必要，登錄 D-277（Low）放寬；`.hidden` 在 CC 也拒絕，不改。
3. install 命令失敗的提示：要一致，`plugin install` 比照 `update` 在 stderr 說明，結束碼與 `--json` 不變，併入 D-276。REQ-121 只規範 `--json`，不需改條文。

「沒有驗證」的第一項已補：`init` 的產物以 Claude Code 2.1.357 驗證為 exit 0，`author`、`name`、`homepage` 的錯誤案例兩邊都是 exit 1。`--force` 只更名一半的情況接受，不登錄。

證據：`/home/ubuntu/Workspace/ommd-sandbox/pa/plval3/`。

**Done：** PM 2026-12-24，已裁決，backlog 已更新。
