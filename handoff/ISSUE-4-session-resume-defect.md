**Task ID:** ISSUE-4（§4 session 接續雙缺陷，待 PM 登錄）
**From:** lead（wD:pT）
**To:** pm（wD:pW）
**日期：** 2026-12-05
**來源：** lead 於 2026-12-05 依 coordinator 轉知的 §4 實測回報（ommd 037e1d4）做的 code 核對；非使用者直接交辦修 Bug，登錄與定級由 PM 決定。

## 缺陷概要（兩個症狀、同一根因）

### 症狀 (a) `ommd -c` 載入錯誤的 session
使用者於目錄內執行 `ommd --name tut-a`，結束後同目錄 `ommd -c` 卻載入 `3c9675e9…`，答不出剛才的內容。

### 症狀 (b) `--name` 的 session 顯示固定佔位 id、具名 session 互相覆蓋
`ommd -r tut-a` 能接上，但顯示 `Session: 00000000-0000-0000-0000-000000000001`（`Uuid::from_u128(1)`）；多個具名 session 共用同一筆記錄，互相覆寫 `name`／`cwd`／`last_used_unix`，舊名稱從此查無此人。

## 根因（已對照原始碼）

1. `crates/oh-my-moda-cli/src/main.rs:22`：`const DEFAULT_SESSION_UUID: Uuid = Uuid::from_u128(1);`
2. 具名互動 session 的兩處附掛點都寫死這個 UUID：
   - `main.rs:1415`（resolution 階段：`else if args.name.is_some()` → `resolved_session = Some(DEFAULT_SESSION_UUID)`）
   - `main.rs:2132-2134`（互動模式 startup store the name：`store.load_or_create(DEFAULT_SESSION_UUID)` 並覆寫 `record.name`）
3. `session.rs:252` `most_recent_for_cwd()` 以 `list_sessions()` 過濾 `r.cwd == 本目錄`，取 `last_used_unix` 最大者——**具名 session 沒有自己的 session 檔，`-c` 永遠不可能選中它**，只能選到其他正常 session（如 3c9675e9）。
4. `session.rs:252` 的 `cwd` 是「建立當下」的目錄；共享記錄 00000000-…-0001 的 cwd 是它**第一次**被建立時的目錄，之後 `--name` 在別的目錄執行不會更新它（只覆寫 name）→ 跨目錄或首次建立目錄之外，`-c` 也選不到它。
5. `last_used_unix` 更新時機在 `load_or_create`／`load_existing`（即啟動時），不在 session 結束時，排序依據是「最近啟動」而非「最近結束」。
6. `--resume <name>` 以 name 比對所有記錄；因具名 session 全部寫入同一個 00000000-…-0001.json，其 `name` 欄位永遠只留最新一次 `--name` 的值 → 舊名稱永久查不到（症狀 b 的「互相覆蓋」）。
7. 歷史沿革：SA-056 曾為避免互動模式無謂建 session（interactive_eof 測試不穩定），將具名 session 收斂到固定 UUID（見 `handoff/INTEGRATE-fix-c83474a-swe-1055.md`、`c83474a`）。此設計把「避免過度持久化」與「具名 session 的身份」耦合，是本缺陷的直接來源。

## 修正方向（供 PM 評估是否需 SA REQ）

1. `--name` 的互動 session 改用**獨立 UUID** 建檔（行為對齊一般 session）：name/cwd/last_used_unix 各自獨立，`-c` 與 `-r <name>` 自然正確。
2. 既有 `00000000-…-0001.json` 保留原檔不刪（含歷史合併內容），新具名 session 不再寫入；`--resume <name>` 對其相容（該檔有 name 即可命中）。
3. 無 `--name` 的互動 session 維持現行「不落盤」行為（REQ/SA-056 決策不變）。
4. 是否需 SA REQ（CC parity 條文：`--name` / `--resume <name>` / `-c` 語意）由 SA/PM 判定；Lead 傾向：行為修正、語意未變更外延，可直接以 defect 處理，必要時 SA 補一條 FR 對齊 CC。

## 影響面

- 資料模型：`~/.moda/sessions/00000000-0000-0000-0000-000000000001.json` 內含**多個**具名 session 合併後的 `last_used_unix`／`name`，transcript 若亦以此 UUID 為鍵則多個具名 session 的對話內容寫入同一檔（覆蓋風險，待查 transcript 路徑；不影響缺陷成立與修正方向）。
- 回溯風險低：修正後舊共享記錄仍可讀（`-r <最新name>` 可命中）。

## 建議

登錄為 defect（建議 High；症狀 (a) 會讓互動使用者 `-c` 直接拿到別的工作階段內容，且 `-r <舊名>` 配額全失）。ID 與排序由 PM 決定；建議與 D-019/D-020 同窗口處理（皆為 session/互動路徑），派工排在 SA-184 之後。若 PM 認為需先有 SA REQ，請先派 SA。

附：coordinator 轉知的完整實測紀律見 `handoff/USAGE-PROBE-boottest.md`；報告將由 boot-test 產出 `docs/bootstrap/usage-<hash>.md`（尚未產出，不得引用其內容）。
