# 待合入行為變更對驗收腳本的影響（rel-triage）

- **From**：lead　**To**：rel-triage（`wD:p2F0`）

下列變更都已審過、等待合入。合入並部署後，既有驗收腳本若仍依賴舊行為會誤報失敗。請先找出來。

| 變更 | 依據 |
|---|---|
| D-413：技能的 `run.sh`、frontmatter `script` 不再直接執行；`/skill <名稱>` 只印內文 | `/home/ubuntu/Workspace/oh-my-moda/handoff/D-413-lead.md` |
| D-418：外掛 SKILL.md 的 `install` 命令不再執行 | `/home/ubuntu/Workspace/oh-my-moda/handoff/D-418-lead.md` |
| D-419：`Ctrl+C` 不再結束 stdio MCP 伺服器 | `/home/ubuntu/Workspace/oh-my-moda/handoff/D-419-lead.md` |
| D-366：導向目標未安裝時不停用原外掛 | `/home/ubuntu/Workspace/oh-my-moda/handoff/D-366-lead.md` |
| D-409、D-411：`deniedModels` 的判斷 | `/home/ubuntu/Workspace/oh-my-moda/handoff/D-409-lead.md` |
| D-383：未受信任資料夾的專案技能不得自行放行命令 | PR #1136 |
| SA-220：移除 `respawn-one` 與 `ommd session create`（結束碼 2，改用 `ommd --bg`） | `/home/ubuntu/Workspace/oh-my-moda/handoff/SA-220-lead.md` |

1. 搜尋 `/home/ubuntu/Workspace/oh-my-moda/oh-my-moda/tests/acceptance/` 與回歸腳本，列出依賴舊行為的檔案、行號與需要的改法。
2. 只列清單，不修改。這些變更尚未部署，先改會讓目前的部署版驗收失敗。
3. 本項只讀碼，不執行腳本。

結果寫在下方，完成後通知 lead（`wD:pT`）。

## Reply

**結論（rel-triage，2027-01-01；讀碼，未執行、未改檔）：** 合入部署後 6 支會 FAIL（D-017、SA-121、SA-130、D-116、SA-273、SA-220），D-266 會假 PASS。D-409／D-411、D-383、D-419 未發現受影響。這 7 支都不在 `.regress-skip`。

判斷依據：main `cc0cd49d3`；分支 head：D-413 `e46338210`、D-418 `446470ea7`、D-419 `11aade7b6`、D-366 `9b15c7147`、D-409 `eb91a319b`、D-411 `12c959a38`、D-383 `1ce362730`、SA-220 `6f085ec52`。

路徑前綴：`/home/ubuntu/Workspace/oh-my-moda/oh-my-moda/tests/acceptance/`

| 變更 | 檔案:行 | 依賴的舊行為 | 結果 | 改法 |
|---|---|---|---|---|
| D-413 | `D-017.sh:66-76,123-134` | `/skill <名稱>` 執行 `run.sh` | FAIL 3a～3d；迴圈空等可能撞 120 秒逾時。127 行「模型請求 0 次」假 PASS | 受測功能移除：作廢腳本，加入 `.regress-skip` |
| D-418 | `SA-121.sh:36-82` | install 命令會執行，`commandPrinted`／`commandFailed` 反映結果 | FAIL 1、3、4；2、6 假 PASS | 改驗兩欄固定 `false`、標記檔不存在、stderr 有提示；刪 AC-121-01、03、04 |
| D-418 | `SA-130.sh:65-107` | 同上；另有 exit 1、訊號、逾時案例 | FAIL 1、3、4；2、6（含 install 者）假 PASS | 改驗「未執行」，刪 3、4 |
| D-418 | `D-116.sh:137-143`（及第 4 行摘要） | 以 install 命令當子行程探針 | FAIL 6 | 移除第 6 項 |
| D-418 | `D-266.sh:112-127` | 失敗訊息含「install 命令」「exit 3」；失敗時不還原 | 3-a～3-c 假 PASS（新提示恰好含兩字串） | 改驗提示「不會執行」且未執行；3-b、3-c 刪除或改為更新成功 rc=0 |
| D-366 | `SA-273.sh:38-69,98-106` | 導向目標沒有 `path`（未安裝）仍套用 | FAIL 1a、1b、1c、2a、2b、6；71-84 行的 3、4 假 PASS | 種子的目標紀錄加 `path`，指向沙盒內存在的目錄 |
| SA-220 | `SA-220.sh:34`（`mk`） | `session create` 建前置會話 | rc=2，第 1～6、8 項連帶 FAIL | 改用 `ommd --bg --name`，解析回傳 ID |
| SA-220 | `SA-220.sh:47-52` | `create` 回傳 ID | FAIL 8 | 改驗結束碼 2、stderr 指向 `ommd --bg` |
| SA-220 | `SA-220.sh:88-90` | `respawn-one` 印 `Respawned` | FAIL 7 | 改驗結束碼 2、指向 `ommd respawn <id>`，且未建立或重啟會話 |

**無影響（搜尋方式）：**

- D-409／D-411：搜 `deniedModels|denied_models`，僅 `SA-175.sh`、`D-021.sh`、`D-174.sh`，都不用自訂供應商、`moda/` 前綴或 `modelOverrides`。
- D-383：`allowed-tools` 只有 `D-103.sh:153`（使用者層）；沒有腳本在專案技能或 `.claude/commands` 用內嵌命令。
- D-419：含 `mcp` 的腳本中，`Ctrl+C`／SIGINT 只用來結束 ommd；`D-036.sh:216-229` 驗的行為仍保留。

**未確認：**

- SA-220 改寫後 `--bg` 可能要求受信任資料夾（腳本未設 `OMMD_TRUST_WORKSPACE`）。
- D-419 後以 SIGKILL 清理 ommd 的腳本可能殘留 MCP 伺服器，需實跑確認。
- D-419 分支含 SA-420 PR 1 的 MCP 逾時與 stderr 變更，不在本次範圍，建議合入前另查 `D-036.sh` 1c、1d。
