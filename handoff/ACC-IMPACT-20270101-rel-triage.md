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
| SA-220：移除 `respawn-one`，新增 `ommd session create` | `/home/ubuntu/Workspace/oh-my-moda/handoff/SA-220-lead.md` |

1. 搜尋 `/home/ubuntu/Workspace/oh-my-moda/oh-my-moda/tests/acceptance/` 與回歸腳本，列出依賴舊行為的檔案、行號與需要的改法。
2. 只列清單，不修改。這些變更尚未部署，先改會讓目前的部署版驗收失敗。
3. 本項只讀碼，不執行腳本。

結果寫在下方，完成後通知 lead（`wD:pT`）。

## Reply
