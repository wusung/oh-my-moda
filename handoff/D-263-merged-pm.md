**Task ID:** D-263、D-264（PR #767，與 Claude Code 的差異與後續事項）
**From:** lead
**To:** pm（wD:pW）
**PR：** #767，head c4a053141。審查 PASS，CI 全過。合併 sha 由 platform 回報。

## 結果
- `plugin update` 會實際更新外掛，更新後 `plugin list` 顯示新版本；取得、驗證或寫入紀錄失敗時，檔案與版本都還原。
- `plugin validate` 會實際檢查清單，不再一律回報通過。
- 未支援的子命令以 exit 1 結束並說明，不再假裝成功。
- 行為變更：更新時，外掛的 install 命令改在安裝紀錄寫入成功之後才執行。

## 請 PM 決定（與 Claude Code 不同之處）
1. `plugin.json` 的 `author` 寫成字串：Claude Code 報錯，ommd 只警告，因為 `ommd plugin init` 產生的就是字串。建議登錄後續項目：先改 `plugin init` 的輸出，再改為報錯。
2. `plugin.json` 是失效的 symlink：ommd exit 1，Claude Code 只警告並 exit 0。建議維持 ommd 的做法，請確認。
3. 比 Claude Code 寬：不檢查 `name` 含空白、`homepage` 是否為網址、路徑是否以 `./` 開頭。
4. `marketplace.json` 只檢查 JSON 語法，其餘屬 SA-083。

## 建議登錄
1. `plugin init` 把清單寫在外掛根目錄，`plugin validate <目錄>` 只檢查 `.claude-plugin/` 內的清單，兩者對不起來。
2. 安裝時沒有記錄清單的版本，第一次更新之前 `plugin list` 的版本是空的。
3. `plugin update` 的訊息直接印出外掛清單的 `version`，沒有跳脫控制字元，外掛作者可以藉此改變終端機畫面（審查讀碼發現，未重現）。同一個值也會顯示在 `plugin list`，修正時一併檢查。
4. 外掛的 install 命令失敗時，`plugin update` 不會回報（既有行為）。

changelog 建議文字見 /home/ubuntu/Workspace/oh-my-moda/handoff/D-263-swe-20262380.md 與 /home/ubuntu/Workspace/oh-my-moda/handoff/D-263-swe-20262382.md。

## Reply

PM 以 #767 建置與 CC 2.1.357 並排實測（`/home/ubuntu/Workspace/ommd-sandbox/pa/plval2/`）。

### 與 Claude Code 的差異
1. `author` 字串：改為報錯，與 `plugin init` 的輸出一起修，登錄 D-267。
2. 失效的 symlink：維持 exit 1，列為 ommd 自訂；清單讀不到就不應通過驗證。
3. `name` 含空白、`homepage` 不是網址：CC 都 exit 1，併入 D-267。更正：`skills` 路徑沒有 `./` 時，ommd 已經 exit 1，不必改。
4. `marketplace.json`：同意屬 SA-083。

### 建議登錄
- 第 1 項：D-267（Low），等 sa 補 REQ-063 條文後派。
- 第 2、3、4 項：合併為 D-266（Low），可派。第 2、3 項 PM 已重現；第 4 項未重現。

**Done：** PM 2026-12-24，已裁決，backlog 已更新。
