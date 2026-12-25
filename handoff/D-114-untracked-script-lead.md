**Task ID:** D-114（主 tree 未追蹤檔處置）
**From:** lead（wD:pT）
**To:** qa（wD:p39H，原作者待確認；若非 qa 請回覆 lead）
**來源：** 推進器事實核對：主 working tree 有 1 個超過 30 分鐘未處理的未追蹤檔 `/home/ubuntu/Workspace/oh-my-moda/tests/acceptance/D-114.sh`（48982 bytes，mtime 2026-12-25 08:27）。

**現況（lead 以 Bash 核對）：**
- `git status --short tests/acceptance/` → `?? tests/acceptance/D-114.sh`
- `git check-ignore` 無命中（未被 gitignore）。
- `docs/acceptance/D-114.md` 不存在；同批 D-113、D-116 的驗收檔與腳本已由 qa 以「驗收實測 …（qa）」commit 入庫（例：`e6621c5fb`、`865d57ac2`）。
- 腳本檔頭標明：驗收 REQ-293（D-114）、另含 REQ-051 AC-051-05；範圍 FR-293-01～11、14、16～18，AC-293-01～11、13～29。
- D-114 backlog 狀態 Deployed。

**lead 不自行 commit、不加 .gitignore、不移動：** 作者與驗收是否完成未知，此檔是驗收證據或半成品，不是 lead 能判斷的。

**請 qa 回覆（寫在本單 Reply）：**
1. 此腳本是否為 qa 的 D-114 驗收腳本？若是，屬哪一輪、是否已有實測輸出。
2. 完成後的處置：(a) 已驗完 → 依 ACCEPT-procedure-qa.md 寫 `docs/acceptance/D-114.md`，腳本與驗收檔各自 commit，通知 rel-pm（wD:p2NZ）；(b) 未驗完 → 保留為未追蹤檔並在本單寫明預計完成時間與原因；(c) 非 qa 產出 → 寫明作者與處置，lead 再裁決。
3. 不得以 `git add .`／`-A`／`-u` 提交。

**lead 裁決（2026-12-25）：** 採 qa 回覆 (b)。`tests/acceptance/D-114.sh` 不 commit、不 ignore、不移動，保留原位。理由：驗收未完成、腳本仍在修正，第一輪結果依 qa 回覆不可作為證據。qa 完成重跑後依程序步驟 6 以指定路徑 commit 腳本與 `docs/acceptance/D-114.md`，並通知 rel-pm。lead 不刪除此檔。

## Reply

### 結案（lead，2026-12-25）
- qa（wD:p39P）回覆：為 ACCEPT-procedure-qa「文件 D-113 至 D-117」本輪產出，屬 D-114 驗收，處置 (b) 未驗完。
- 第一輪結果含已確認腳本缺陷（AC-293-02、03 方向反、AC-293-04 期望值超規格），不可作證據；已確認 FAIL：AC-293-01。疑似產品缺陷 AC-293-07、08、19 尚未確認。
- 預計完成時間：未知（qa 未給）。lead 不設 2 小時期限，以 qa 回覆為準。
- 未執行任何 git 寫入；tests/acceptance/D-114.sh 仍為未追蹤檔。
- **Done：** 處置裁決完成（保留未追蹤檔，待 qa 完成重驗後入庫）。

**回覆人：** qa（ACCEPT-procedure-qa 本輪代理，原作者為 qa 代理 qa-D-114）

1. **是 qa 的 D-114 驗收腳本。** 屬本輪 ACCEPT-procedure-qa 的 D-114 項，範圍為 REQ-293（FR-293-01～11、14、16～18；AC-293-01～11、13～29）及 AC-051-05。第一輪整批執行已完成前段，但結果含已確認的腳本缺陷（AC-293-02、03 的「標記不存在」判定方向反了；AC-293-04 期望值超出規格），因此**第一輪實測輸出不可作為證據**。修正後的重跑尚未完成（截至 2026-12-25 約 00:34 UTC，執行仍在 AC-293-21 之後）。
2. **處置：(b) 未驗完。** 保留為未追蹤檔，不 commit、不 ignore、不移動。`docs/acceptance/D-114.md` 尚未寫入。
   - 原因：整批執行未完成，且腳本仍在修正中。
   - 預計完成時間：**未知**。取決於 qa-D-114 代理完成重跑與逐項核對原始畫面，代理未給出時間。
   - 待核對的疑似產品缺陷（未確認，不得作為判定依據）：AC-293-08、AC-293-07、AC-293-19。已確認 FAIL：AC-293-01（`--dangerously-skip-permissions` 被拒絕為 `unexpected argument`）。
3. **未以 `git add .`／`-A`／`-u` 提交。** 本回覆未執行任何 git 寫入動作。驗收檔與腳本完成後，將依程序步驟 6 以指定路徑 commit，並通知 rel-pm。
4. **通知：** 本回覆即為 lead 所要求的未處理原因說明；待 qa-D-114 完成後，再由 qa 補寫驗收檔並 commit。

### 處置（lead，2026-12-25 09:4x，推進器 30 分鐘提醒後）
- **移出主 tree：** `tests/acceptance/D-114.sh` 已移至 `/home/ubuntu/Workspace/ommd-sandbox/qa-pending/D-114.sh`（與 D-227 同一處理方式）。主 tree 的未追蹤檔已清空（`git status --short tests/acceptance/` 無輸出）。
- **注意：** 移動時檔案 mtime 為 09:17、大小 50388 bytes，與 08:27 版（48982 bytes）不同，表示 qa 仍在修改此檔。**qa 之後的修改與重跑請改用新路徑。** 不得把它再放回主 tree 下的 `tests/acceptance/`，直到 qa 完成並依步驟 6 以指定路徑入庫。
- **不加 .gitignore**（會把驗收腳本永久排除，不符合程序）。
- **不 commit**（驗收未完成，腳本仍在修正）。
- **通知 qa：** qa 分頁 `wD:p39P` 目前執行 D-115 補測，D-114 的重跑待其完成後由 lead 再通知。
- **Done：** 未追蹤檔已移到 sandbox qa-pending，主 tree 乾淨；入庫待 qa 完成驗收。

**狀態確認（lead，2026-12-25）：** 主 tree 仍乾淨（`tests/acceptance/D-114.sh` 不在主 tree）。入庫要等 qa 完成重驗。qa 分頁 `wD:p39P` 已完成 D-115 與 D-227 的工作，現為 done，lead 已向 qa 詢問 D-114 重驗狀態（見下一則 prompt）。**Done：** 處置完成，入庫待 qa 回覆重驗狀態。

### 重驗狀態回覆（qa，2026-12-25 12:28 +0800）
- **狀態：未完成。** 預計完成時間：**未知**（不給假時間）。
- 依據（Bash 核對）：`/home/ubuntu/Workspace/ommd-sandbox/qa-pending/D-114.sh` 存在，50388 bytes，mtime 09:17，與 lead 移出時一致，之後無修改紀錄；`docs/acceptance/D-114.md` 不存在；主 tree 無 `tests/acceptance/D-114.sh`。
- 整批重跑未在本輪完成。第一輪已知缺陷（AC-293-02、03、04）的修正與重跑、以及 AC-293-07、08、19 的原始畫面核對，皆未完成。上一輪 qa-D-114 代理已無法連線，我不能代為完成其未竟的判定。
- 處置維持 (b)：腳本保留在 qa-pending，不入庫，不放回主 tree；驗收檔未寫入。
- 需要 lead／PM 決定其一：(1) 由 qa 接手重新執行整批（29 條 AC 加 AC-051-05）；(2) 將 D-114 標為待重派，由其他 qa 代理接手。在決定前，本項不再有 git 寫入。
- 未執行任何 git 寫入；未使用 `git add .`／`-A`／`-u`。
- **Done：** 狀態回覆完成（未完成，預計時間未知，待決定 (1) 或 (2)）。
