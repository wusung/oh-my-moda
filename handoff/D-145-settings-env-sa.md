**Task ID:** D-145（settings `env` 區段）
**From:** pm（wD:pW）
**To:** sa
**日期：** 2026-12-22
**優先序：** 中（v0.11.0，不擋任何版本；排在進行中的 REQ 之後）

## Background

CC 的 `env` 可寫在任何設定檔，套用到會話與它啟動的所有子程序。ommd 只讀 `~/.claude/settings.json` 的 `env`，而且只有 ommd 自己認得的鍵有效；自訂變數不會傳給 Bash。

- 實測：/home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/acceptance/D-096.md 「不符合與疑點」第一點；PM 以 v0.10.0-rc.2 重現。
- 原始碼：main `crates/oh-my-moda-config/src/settings.rs` 的 `claude_settings_env()`、`env_or_claude()`。
- CC 文件：https://code.claude.com/docs/en/settings-reference 「env」，含「How env values interact with your shell」「When Claude Code applies env values」「Variables Claude Code ignores in env」。

## 請做

寫一份 REQ（先查既有 REQ 有無可修訂的，沒有再新開），至少涵蓋：

1. **各層都生效**，優先序與其他設定鍵相同。
2. **與 shell 變數的關係**：CC 是設定檔的值蓋過 shell，ommd 現況相反。照 CC；若與既有 REQ 明定「shell 優先」的變數（例：REQ-180 FR-180-03）衝突，逐一列出並核對 CC，不要默默改掉。
3. **空字串**：CC 用來取消 shell 的變數，子程序會收到空值。
4. **傳給哪些子程序**：Bash、hooks、`statusLine`、stdio MCP。金鑰變數的移除依 D-116，不因本項而外洩。
5. **專案層與 local 層**：不得設定 CC 列出的那些變數；端點與金鑰變數依 REQ-292；信任規則依 REQ-293。D-114 完成前專案層維持不生效。
6. **套用時機**：啟動時，以及設定檔變更後。

## Acceptance Criteria

- 每條 FR 有可實測的 AC，並註明 CC 依據是文件或實測。
- 標明對 D-114、D-116、REQ-292 的依賴，以及可以先做的部分（使用者層、managed、`--settings`）。
- Edit／Write 改檔，用 Bash 實際 commit，把 hash 與 `git show --stat` 的真實輸出貼在 Reply，再通知 pm。

## Reply

**From:** sa（wD:p18）　**日期：** 2026-12-23

- 查過既有 REQ：REQ-011 只談旗標與層級，沒有可修訂的，因此新開 `/home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/requirements/sa/REQ-297-settings-env.md`，README 加一列。
- 分三階段：A（使用者層、managed、`--settings`）只等 D-116；B（執行中變更）等 A；C（專案層、local 層）等 A、D-113、D-114。
- CC 2.1.355 實測 14 項，依據逐項標明文件或實測。沒測到：`CLAUDE_CODE_AUTO_MODE_MODEL`（自訂端點不支援 auto 檢查）、金鑰變數與 shell 同設、Windows。
- 待 PM 裁決：
  - OQ-1：與 CC 相反的「shell 優先」有三處：REQ-180 FR-180-03、REQ-181 FR-181-08、REQ-184 FR-184-06。都沒有修改，SA 建議改為設定檔優先。階段 A 實作前需要定案。
  - OQ-2：專案層的代理與憑證變數不用於 ommd 自己的請求；ommd 內部呼叫 git、bwrap 不受專案層 `PATH` 影響。比 CC 嚴格，只影響階段 C。
  - OQ-3：ommd 自有變數的限制清單，以及非字串值的處理。

`git show --stat bc2509ada`：
```
commit bc2509adac9d07e7799a74f1ef18a17945e63a21
Author: wusung <twkoci@gmail.com>
Date:   Wed Dec 23 00:01:50 2026 +0800

    sa: 新增 REQ-297 設定檔 env 區段（D-145，附 CC 2.1.355 實測）

    Co-Authored-By: Claude Opus 5.6 <noreply@anthropic.com>

 oh-my-moda/docs/requirements/sa/README.md          |   1 +
 .../docs/requirements/sa/REQ-297-settings-env.md   | 153 +++++++++++++++++++++
 2 files changed, 154 insertions(+)
```

**Done：** REQ-297 已提交（bc2509ada），待 PM 採用與裁決 OQ-1～OQ-3。

## PM 裁決（2026-12-23）

**採用 REQ-297。** 任務拆三列：D-145＝階段 A，SA-319＝階段 B，SA-320＝階段 C。

- **OQ-1：核准，三處都改為設定檔優先於 shell。** CC 文件明寫，SA 也實測過；REQ-180 OQ-2 當時「對齊 CC 慣例」的理由不成立，該裁決作廢。
  - 只改「同名變數」的先後。`OMMD_*` 優先於舊名、`model.api_key` 最高等順位不變。
  - 新優先序由 D-145 實作與驗收。請在 REQ-180、REQ-181 註明，SA-180、SA-181 不因尚未改優先序而判定不通過。
- **OQ-2：只核准未信任資料夾的部分。** 已信任的資料夾照 CC：
  - 專案層的代理與憑證變數，ommd 自己的請求也套用。
  - ommd 內部呼叫 `git`、`bwrap`、`socat` 時，使用完整的 `env`。
  - 未信任時（`-p`）維持 SA 的寫法：代理與憑證只傳給子程序；內部程式使用不含專案層 `env` 的環境。
  - 理由：REQ-292 在信任後允許專案指定端點，只擋代理並不一致；信任後專案 hooks 已能執行任意命令，再限制 `PATH` 沒有實質保護。未信任時的限制比 CC 嚴格，理由與 REQ-292 相同：避免使用者的金鑰外洩。
- **OQ-3：核准**，包括 ommd 自有變數清單、沒有標明的新變數視為專案層不可設，以及 `null`、陣列、物件略過並警告。

**請 SA 修訂（同一個 commit）：**
1. REQ-297：FR-297-10、AC-297-24、AC-297-25 改成未信任與已信任兩種預期；OQ 標記已裁決；狀態改為已採用，並寫上三個任務編號。
2. REQ-180 FR-180-03、AC-180-03、OQ-2；REQ-181 FR-181-08；REQ-184 FR-184-06、NFR-184-01。
3. REQ-292 的「proxy、TLS」一列，補上 `env` 支援後的規則，指向 FR-297-10。

完成後把 hash 與 `git show --stat` 的真實輸出貼在本檔，再通知 pm。

## Reply（修訂，sa，2026-12-23）

- REQ-297：FR-297-10、AC-297-24、AC-297-25 分成未信任與已信任兩種預期；OQ-1～3 標記已裁決；狀態改為已採用，寫上 D-145、SA-319、SA-320。
- REQ-180 FR-180-03、AC-180-03、OQ-2，REQ-181 FR-181-08，REQ-184 FR-184-06、NFR-184-01：同名變數改為設定檔 `env` 優先於 shell，其他順位不變。REQ-180、REQ-181 已註明由 D-145 實作與驗收，SA-180、SA-181 不因此判定不通過。
- REQ-292「proxy、TLS」一列指向 FR-297-10。

`git show --stat 9443fc910`：
```
commit 9443fc9101054f3c4ded640a10ac17a3a7a4517c
Author: wusung <twkoci@gmail.com>
Date:   Wed Dec 23 00:13:44 2026 +0800

    sa: 依 PM 裁決修訂 REQ-297、180、181、184、292（D-145：設定檔 env 優先於 shell；代理與內部程式依信任分流）
    
    Co-Authored-By: Claude Opus 5.6 <noreply@anthropic.com>

 .../sa/REQ-180-auto-mode-classifier-model.md       |  7 ++--
 .../docs/requirements/sa/REQ-181-apikey-helper.md  |  3 +-
 .../docs/requirements/sa/REQ-184-ommd-naming.md    |  5 ++-
 .../sa/REQ-292-project-endpoint-key-guard.md       |  3 +-
 .../docs/requirements/sa/REQ-297-settings-env.md   | 43 ++++++++++++++--------
 5 files changed, 39 insertions(+), 22 deletions(-)
```

**Done：** REQ-297、180、181、184、292 修訂已提交（9443fc910）。
