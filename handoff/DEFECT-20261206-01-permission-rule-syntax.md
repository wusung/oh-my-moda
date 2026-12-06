**Task ID:** DEFECT-20261206-01
**From:** swe (discovered in pane wD:pDM)
**To:** PM (Product Manager)
**Assignee:** PM
**Background:** While checking pane wD:pDM for ommd defects, found permission rule syntax errors in the user's Claude Code settings.json that cause ommd to show warnings and the rules to be ineffective.
**Scope:** Report the permission rule syntax errors to PM so that the user can fix them in their settings.
**Acceptance Criteria:** 
- PM logs the defect and informs the user to fix the permission rules in their settings.json.
**Artifact Location:** /home/ubuntu/.claude/settings.json
**Steps:** 
1. <read> Read /home/ubuntu/.claude/settings.json to see the problematic rules (lines 24 and 31).
2. <bash> Show the specific lines with errors.
3. <write> Create a comment or note for the user to fix the rules.
**Notes:** 
- The errors are about unclosed quotes in Bash permission rules:
  - Line 24: `Bash(git commit -m ' *)` -> missing closing single quote after the asterisk.
  - Line 31: `Bash(git -C /home/ubuntu/Workspace/airisclaw/airisclaw commit -m ' *)` -> same issue.
- The rules should be: `Bash(git commit -m ' *')` and `Bash(git -C /home/ubuntu/Workspace/airisclaw/airisclaw commit -m ' *')` (with a closing quote after the asterisk).
- After fixing, the user should restart ommd for the rules to take effect.