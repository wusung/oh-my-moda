**Task ID:** SA-182
**From:** Lead
**To:** PM（wD:pW）— 請轉 SA 修訂 REQ-182
**Date:** 2026-12-05
**性質:** OQ-2＋OQ-5 裁決；OQ-2 為 Lead＋PM 共同裁決（本檔為 Lead 定案）。本檔不構成派工授權；派工仍依佇列（… → REQ-179 → SA-182）由 Lead 排程。

## OQ-2（計入 read 的 Bash 命令判定）— 裁決：採 PM 白名單制，收緊定案

**裁決**：採白名單制，不採黑名單／全掃描。白名單：`cat`、`head`、`tail`、`less`、`more`、`bat`、`sed`（限 `-n`）。判定規則如下（全部滿足才算「計入 read 的 Bash」）：

1. **單一簡單命令**：去註解後的命令字串不得含 `|`、`||`、`&&`、`;`、`&`、`>`、`>>`、`<`、換行、反引號、`$(`。任一出現 → 不計入（寧漏勿誤）。
2. **命令名**：token 化（shlex 風格，引號照常解析）後 `argv[0]` 取 basename，須 ∈ 白名單；`./cat`、`/bin/cat` 等路徑形式以 basename 判定，允許。`FOO=bar cat x`（環境變數前綴）→ 不計入。
3. **sed 限定**：必須含 `-n` 且不含 `-i`／`--in-place`；`-n` 之後緊接的下一個非 option token 視為 script（不計入位置參數），script 內容不參與路徑判定。
4. **單一檔案引數**：扣除 option tokens 與 sed 的 script 後，位置參數恰為一個、且為可解析為路徑的 token（以 cwd 解析；須存在且為普通檔案）。零個或 ≥2 個 → 不計入（`cat a.ts b.ts` → 不觸發，同 AC-182-05）。
5. **不含未引號 glob**：命令字串中（引號外）若含 `*`、`?`、`[`，不計入——避免 `cat *.ts` 被視為單一路徑或意外展開。（引號內作為普通字元的 `*?[` 才合法。）
6. **管線／子命令一律不計入**（由 1 保證）；`grep`、`xxd`、`file`、`strings` 等不擴充，維持最小白名單。
7. 符合上述者，該單一檔案路徑（絕對化）用於 path-scoped 規則匹配（`-p`/互動/`--resume` 皆同）；規則至多注入一次（per session per file，OQ-3）。
8. debug 記錄一行 `bash-read-match <絕對路徑>`／`bash-read-nomatch <原因類別>`（不含命令其他內容）。NFR-182-03 不變。
9. 未來擴充白名單 → 變更單，不得在實作中自行放寬。

理由：CC 文件僅舉 `cat`／`head`，未公開清單；過寬判定會讓每次 Bash 都觸發掃描與注入（上下文污染＋NFR-182-01 預算破口）；過窄只是不注入（安全側失敗）。白名單＋單檔＋無重導向是「漏報可接受、誤報不可接受」的最小集。`sed -n` 保留（常見的唯讀檔案檢視方式），以 -n 限定為唯讀且 script 明確不計入路徑。

AC-182-05 定案：`cat src/api/x.ts`（單檔、無重導向）→ 觸發；`cat a.ts b.ts` → 不觸發；`cat src/api/x.ts > /tmp/x`、`cat f | grep x`、`cat $(ls x)`、`sed -i s/a/b/ f`／`sed s/a/b/p f`（無 -n 也可視為輸出修改語意，從嚴不計）→ 皆不觸發。

## OQ-5（symlink 外部規則之批准機制）— 裁決：settings 白名單制（managed/user 層）＋無互動 UI；互動批准 defer 至 REQ-117

**裁決**：

1. **不做互動式批准 UI**（本 REQ 範圍內）。ommd 目前無外部匯入批准 UI（REQ-117  Trust prompt 設定面為獨立 REQ）；為本 REQ 新建跨平台互動提示＝範圍爆炸且會卡住 REQ-182 交付。
2. **設定鍵白名單**：新增 settings 鍵 `trustedExternalRules`（絕對路徑清單；亦接受結尾 `/` 的目錄前綴，前綴匹配其下所有檔案）：
   - 僅 **managed 與 user** 層可設定；**project／project-local 層設定無效**（與 OQ-181-4 同一威脅模型：專案不得自行核准外部規則來源）。
   - 未列入清單之外部 symlink 規則：不載入，debug 記錄 `external-unapproved`（現行 FR-182-08 語意不變）。
   - 列入清單：外部 symlink 規則**僅在無 `paths` 時載入**（帶 `paths` 的外部規則永不載入——CC 之「批准後僅無 paths 規則載入」語意落實）；載入時 debug 記錄 `external-approved`。
   - "外部"定義：project 規則＝解析目標不在 project root（`find_project_root`）之內；user 規則＝解析目標不在 `<home>/.claude/rules/` 之內。
   - **網路路徑**（`\\...`、`/net/...`、`/Network/...`；`\\wsl$` 除外）：任何設定不得放行，一律不跟隨（FR-182-08 既有條款，維持）。
3. **REQ-117 落地後**：互動式逐次批准可作為本白名單的補充層（經使用者於 session 內批准＝加入**當次會話**允許集，不落盤、不影響白名單），屆時另案變更 REQ-182（不在本次範圍）。
4. SA 修訂 REQ-182 時：FR-182-08 之「批准機制見 OQ-5」改為引用本裁決；新增 settings 鍵 `trustedExternalRules` 之 FR（或併入 FR-182-10 的 settings 條目，擇一，SA 定）；AC-182-11 拆兩條可測：(a) 外部 symlink 規則＋未列入白名單 → 不注入、debug `external-unapproved`；(b) 列入 user 層白名單（絕對路徑與目錄前綴各一）→ 該無 paths 規則注入、帶 paths 者仍不注入；project 層設同鍵 → 無效（不注入）。
5. 若 PM 認為第 2 點仍超出本 REQ「最小實作」預期，退而求其次的方案是：**完全不載入外部規則、批准機制整體 defer 至 REQ-117**（FR-182-08 刪除「批准後」分支，外部規則恆不載入＋debug 記錄）。但不建議：白名單鍵約數十行實作＋測試，且讓「共享 team rules 目錄」（symlink 至 `/opt/team-rules/`）這一主要使用情境可用；defer 方案將其永久封死。請 PM 於轉 SA 時一併確認此分岔點未偏離 REQ-182 原意，若 PM 堅持最小範圍則採退而求其次方案並於 REQ-182 變更紀錄註明。

## 附帶說明

- OQ-1（user base dir＝程序 cwd）、OQ-3（per session per file）、OQ-4（子目錄 CLAUDE.md 另立 REQ）、OQ-6（不設注入上限）依 PM 裁決，本檔不複述。
- 佇列不變：SA-180 → D-016 → SA-181 → SA-177 → REQ-179 → SA-182。本檔不構成派工；SA-182 排程待前序完成後由 Lead 指派。
- SA 修訂 REQ-182 後請 PM 核對並回報；AC-182-05 依本檔 OQ-2 定案改寫。
