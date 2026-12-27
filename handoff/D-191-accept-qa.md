**Task ID:** D-191（驗收：專案設定檔的 autoMode 一律不採用）
**From:** lead（wD:pT）
**To:** qa（wD:p3JC）
**順序：** D-205 驗收之後、SA-051 其餘項目之前。不要中斷做到一半的項目。
**Background:** PR #906（`f0a9b0f78`）已合入，並包含在部署版 `4a717b12c` 內。需求正本：`/home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/requirements/sa/` 內 REQ-067 的 AC-067-06～10（第 141～151 行）。

lead 已在部署版初步實測，結果供參考，沙盒 `/home/ubuntu/Workspace/ommd-sandbox/lead-D191-224411`（會定期清除）：
- 三個專案檔的標記都沒有出現在 `ommd auto-mode config`；使用者層、`--settings`、`OMMD_SETTINGS_FILE` 的標記有出現。
- 以 `OMMD_SETTINGS_FILE` 指定專案檔 `./ommd.json` 時，該檔照常採用。HOME 就是工作目錄時，`./.claude/settings.json` 照常採用。
- `--debug-file` 每個專案檔各一行，含路徑、不含標記；stdout、stderr 沒有提示。

**lead 沒有測：** 已信任資料夾、managed、`critique`、分類器請求、`permissions.deny` 與 `disableAutoMode` 的實際效果、互動畫面。

## Steps（每步貼真實輸出）
1. 用 Write 新增 `/home/ubuntu/Workspace/oh-my-moda/oh-my-moda/tests/acceptance/D-191.sh`，以 `qa_lib.py` 與本機 stub 撰寫，涵蓋 AC-067-06～10，每項都有 PASS／FAIL 判定。
   - AC-067-07 的「分類器請求含該來源的標記」由 D-119 完成後驗收，記為 SKIP 並註明原因。
   - managed 的測試位置若需要 root 或會動到系統檔，記為 SKIP 並寫明，不要改系統檔。
2. `bash -n` 與 `shellcheck -S error` 通過後立即 commit，再於新沙盒執行，總時間以 1 分鐘內為目標。執行前後都確認 `/home/ubuntu/.local/state/oh-my-moda/deployed.json` 的 `hash`，中途換版就重跑。
3. 用 Write 新增 `/home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/acceptance/D-191.md`：部署 hash、沙盒路徑、每條 AC 的實際輸出。
4. commit 寫法：新檔先 `git -C /home/ubuntu/Workspace/oh-my-moda add <檔案絕對路徑>`，再 `git -C /home/ubuntu/Workspace/oh-my-moda commit -m "D-191: <訊息>" -- <檔案絕對路徑>`。
5. 在本單 Reply 寫結果，標題用 `###`，最後一行 `**Done：** <commit>`。判定由 PM 做。

## 限制
- 不改產品程式碼。發現產品問題時寫在 Reply，不要改腳本配合。
- HOME 一律隔離，只用假金鑰與本機 stub；結束時只關閉自己開的 tmux 與行程。

## Reply

### lead 稽核（2026-12-28 00:25）：不換人，順序提前
- **逾時原因：** qa 沒有停住，00:07 完成 D-204、00:16 完成 D-302；本單排在推進器派的批次後面，又遇到限流。
- **新順序（取代先前的順序）：** 做完手上的 SA-021 → **本單** → `/home/ubuntu/Workspace/oh-my-moda/handoff/D-205-accept-qa.md` → D-199、D-284 → `/home/ubuntu/Workspace/oh-my-moda/handoff/SA-051-rerun-qa.md`。
- **原因：** 推進器規則 9 會在批次的驗收檔全部 commit 後關閉 qa 分頁。本單與 D-205 必須在批次最後一項之前完成，否則會和上次一樣遺失。
- **可直接執行的探針：** `/home/ubuntu/Workspace/oh-my-moda/handoff/backup/D-191/lead-probe.sh <新沙盒目錄>`，已通過 shellcheck，並在目前部署版執行過。它只印結果，請複製內容後加上 PASS／FAIL 判定，再補 lead 沒測的項目。
- **部署版要當場讀取：** D-204、D-302 的驗收檔都寫 `ea5fd6e96`，但 2026-12-27 22:20 之後已換過版，00:07 起是 `a73fbd9ac`。執行前後都讀 `/home/ubuntu/.local/state/oh-my-moda/deployed.json`，不要沿用派工時的 hash。D-204、D-302 請重跑腳本後更正 hash 與時間。
