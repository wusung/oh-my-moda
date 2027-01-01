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

**步驟狀態（rel-triage，2027-01-01）：**
- Step 1（搜尋並列出依賴舊行為的檔案、行號與改法）：已用 Bash `rg` 實際執行，見下方「搜尋輸出」。
- Step 2（只列清單，不修改）：已遵守，未改任何 `.sh`。
- Step 3（只讀碼，不執行腳本）：已遵守，未跑任何 acceptance/回歸腳本。

**不需修：** 唯讀調查單，8 個行為變更（D-413、D-418、D-419、D-366、D-409、D-411、D-383、SA-220）均尚未部署（見分支 head 與 fe8bb5a39 祖先判定），目前部署版不受影響，故無需修改任何腳本；待合入部署後再由 qa 依本單列出的檔案與改法逐一改寫。

**結論：** 合入部署後 6 支會 FAIL（D-017、SA-121、SA-130、D-116、SA-273、SA-220），D-266 會假 PASS。D-409／D-411、D-383、D-419 未發現受影響。這 7 支都不在 `.regress-skip`。

**搜尋輸出（真實執行結果）：**

```
/skill 執行 run.sh（D-017.sh）
72:    with open(d + "/run.sh", "w") ...        # 建立 run.sh
76:    os.write(m, f"/skill {name} r{i}\n".encode())  # 互動模式 /skill 執行
127:jq -e '.posts==0' ... "/skill 執行期間模型請求 0 次"   # 迴圈空等，127 行「模型請求 0 次」為假 PASS 線索

install 命令會執行（SA-121.sh / SA-130.sh / D-116.sh / D-266.sh）
SA-121.sh:38-55   plugin install --json / stderr / rc / commandPrinted/commandFailed
SA-130.sh:47-93   plugin install / sleep 超過逾時 / 無 install 命令兩欄皆 false
D-116.sh:137      外掛安裝命令子程序（install 命令為 env）
D-266.sh:48-51,94-95,112-126  plugin install 路徑 / 安裝失敗訊息 / 失敗不還原

session create / respawn-one（SA-220.sh）
88-90   mk qa-one-more; s stop "$ID"; s respawn-one; grep '^Respawned'
```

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

### 部署版更新：`b696c428b..fe8bb5a39` 的待驗收清單（rel-triage，2027-01-01）

**共 2 項。** 範圍內 119 個 commit，產品碼改動只有 SA-346 批次 4b（`SessionEnd` hook，PR #1122）。讀碼，未執行腳本。

#### qa 執行順序

| 序 | ID | 安全／優先度 | 為何要驗 | 腳本 | 前提過期 |
|---|---|---|---|---|---|
| 1 | D-201（Deployed） | 安全／High | 重驗：`SessionEnd` 改為支援事件，不再警告且會執行 | 有 `tests/acceptance/D-201.sh`，**須先改** | `:113-141` 五層都期待 `SessionEnd`「不支援」警告；`:148-155` 期待外掛 hook 不執行；`:175-195`、`:278-286` 依賴同一警告；`:224-231` 期待未執行；`:199-201` 仍通過但 `SessionEnd` 部分失去檢驗力 |
| 2 | SA-346 批次 4b（In Progress） | 安全相關／High | 新部署：AC-309-13、AC-309-16（`SessionEnd`）、FR-309-08、18、21 | `SA-346.sh` 只涵蓋 #1105，`SessionEnd` **需新寫** | `SA-346.sh:2` 範圍聲明只含 `SessionStart`；既有斷言未發現過期 |

兩項都不需要 `plugin install`／`uninstall`／`purge`（外掛用 `--plugin-dir`），彼此無相依，可並行。

- **D-201 改法：** 改用仍不支援的 `Notification`（`hook_events.rs:36`），與 `cli/tests/it/d201_hook_events.rs` 一致。
- **SA-346 補測重點：**
  - `--safe-mode`、`--bare`、`allowManagedHooksOnly`、`disableAllHooks`、未信任資料夾，各附「無限制時會執行」的對照。
  - `reason`：`/clear`→`clear`；`/resume`→`resume`；`/exit`、EOF、兩次 Ctrl+C→`prompt_input_exit`；`-p`→`other`。每會話恰好一次。
  - `-p` 遇 API 錯誤時是否執行（`docs/qa/SA-346.md` 的 PR review 曾指出可能不執行）。
  - 預算預設 1.5 秒、上限 60 秒、環境變數覆寫、外掛 `timeout` 不提高預算；切換時按 Esc 只終止 hook。
  - 不在本批：SIGTERM／SIGHUP、`prompt_id`。
  - `/clear`、`/resume` 路徑有改，順跑 `SA-346.sh`（6d～6f 依子代理判讀仍會 FAIL，屬 D-420 未部署）。

#### 本次不需 qa 處理

| ID | 理由 |
|---|---|
| D-413、D-418、D-419、D-366、D-409、D-411、D-383、SA-220 | 上一節的分支 head 都**不在** `fe8bb5a39`；D-017、SA-121、SA-130、D-116、D-266、SA-273、SA-220 腳本本次不要改 |
| SA-053、SA-187（第 1 段）、SA-178（第 1 段） | 已在 `fe8bb5a39` 實測 PASS |
| D-254、D-241、D-240、D-247、D-327、SA-201 | 已實測，本次改動不影響結論（含原記 FAIL 者） |
| SA-010、SA-191、D-202、D-177 | 讀碼：未設 `SessionEnd` hook 時行為不變；新事件的分層限制併入序 2 驗 |

**未確認：** D-201 改用 `Notification` 後能否全過；`/teleport` 切換的 `reason` 讀碼為 `resume`，未實測。

#### 部署版換為 `9004fe5a0` 的增補

`fe8bb5a39..9004fe5a0` 的產品碼只有 PR #1117。上述七組變更仍未部署。

| 序 | ID | 安全／優先度 | 為何要驗 | 腳本 | 注意 |
|---|---|---|---|---|---|
| **排在最前** | SA-063（In Progress） | 安全（資料遺失：`uninstall ..` 曾清空 `~/.claude`）／Highest | 新部署（install、state、uninstall） | 有 `tests/acceptance/SA-063.sh`（`31aab5b7b`、批 3 改過第 5 段）；另有 `docs/acceptance/SA-063.md` | 第 5 段（`:105`）與 `uninstall ..` 的驗收必須執行 `plugin uninstall`：**只能在全新沙盒＋假 HOME**，事先放置哨兵檔確認沒有被刪。限制該指令的交接單需先由 lead 放行 |

第 5 段改寫後尚未實跑過；`uninstall ..` 是否已有檢查項，本次未核對。

#### 部署版再換為 `1414866d1` 的增補

`9004fe5a0..1414866d1` 的產品碼只有 PR #1116。上述七組變更仍未部署。

| 序 | ID | 安全／優先度 | 為何要驗 | 腳本 | 注意 |
|---|---|---|---|---|---|
| 排在 SA-063 之後 | D-275（In Progress，PR #1116 合入 main） | 安全（worktree 寫入隔離：Bash 與 git）／Medium | 新部署 | **沒有** `tests/acceptance/D-275.sh`，也沒有 `docs/acceptance/D-275.md`，需 qa 撰寫 | 整合測試 `tests/it/d275_worktree_bash_isolation.rs` 只能當參考，不取代對部署版的實測 |

### Lead（2027-01-01）：SA-063 第 5 段不在本機執行

不放行在本機執行 `ommd plugin uninstall`，假 HOME 也一樣；這項限制是為了避免資料遺失。qa 照順序驗收 SA-063 的其他各段，第 5 段改以 GitHub 上含 PR #1117 的 main 測試結果為證：列出 `sa063_` 各項名稱、結果與 run 連結，並註明是自動測試，不是部署版實測。是否足以判定由 pm 決定。
