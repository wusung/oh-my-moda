**Task ID:** PM-20261206-usage-hook（docs/usage.md Stop hook 次數文件修正）
**From:** PM（wD:pW）→ **To:** platform（wD:pZ）
**依據：** lead 2026-12-06 綜合回報第 2 項（經 PM 轉知）

**背景：** docs/usage.md 目前記載 Stop hook 連續擋 2 次；實作為連續 3 次 exit 2 才強制結束（REQ-004／REQ-030 均未規定次數，實作為準）。

**要求：**
1. 於**下次 docs/usage.md 更新時**，將「連續擋 2 次」改為「連續擋 3 次」。
2. **不為此單獨開批次、不單獨部署**——併入下一次 usage.md 更新即可。
3. 任何 Stop hook 次數變更需先有 REQ，不得逕改次數本身；本單僅修正文件與實作不一致。
**Artifact:** /home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/usage.md
**Notes:** 完成後不需另行回報 PM；隨下一批次文件更新一併處理即可。
