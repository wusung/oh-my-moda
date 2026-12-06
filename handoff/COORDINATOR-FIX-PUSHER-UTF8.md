**Task ID:** COORDINATOR-FIX-PUSHER-UTF8
**From:** lead → **To:** coordinator
**Assignee:** coordinator
**Background:** ommd pane (wD:pDM) repeatedly crashes with "Error reading input: stream did not contain valid UTF-8" when the推進器 (pusher) sends prompts via herdr send-text. Investigation shows that herdr send-text segments multi-byte UTF-8 strings, causing ommd to receive incomplete UTF-8 sequences and crash. This is a流程工具缺陷 (process tool defect) in the推進器, not an ommd缺陷.
**Scope:** Fix the推進器's herdr send-text usage to ensure UTF-8 safety: either send ASCII-only prompts, or send complete lines without segmentation, or ensure segmentation respects UTF-8 character boundaries.
**Acceptance Criteria:** 
- No more ommd crashes due to invalid UTF-8 from推進器 prompts.
- Coordinator verifies by monitoring ommd pane for a period (e.g., 10 minutes) without UTF-8 errors.
**Artifact Location:** 
- 推進器 script: /home/ubuntu/Workspace/oh-my-moda/scripts/coordinator-watch.sh (or similar)
- Specific location: where herdr agent send-text or herdr pane send-text is used to send prompts to ommd pane.
**Steps:**
1. Read /home/ubuntu/Workspace/oh-my-moda/scripts/coordinator-watch.sh to locate herdr send-text or pane send-text calls.
   <read> /home/ubuntu/Workspace/oh-my-moda/scripts/coordinator-watch.sh
2. Identify where prompts containing multi-byte Chinese (or any non-ASCII) are sent to ommd pane (wD:pDM).
3. Modify the sending logic to either:
   a. Convert prompts to ASCII (e.g., remove non-ASCII) before sending, or
   b. Send the entire prompt as a single message without segmentation, or
   c. Use a UTF-8 safe segmentation method (e.g., split by grapheme clusters) if segmentation is necessary for length limits.
   <edit> /home/ubuntu/Workspace/oh-my-moda/scripts/coordinator-watch.sh old_string "<existing send-text command>" new_string "<fixed send-text command>"
   (Repeat as needed for each occurrence.)
4. Test by triggering a prompt to ommd pane and verifying no crash.
   <bash> # Example test: send a simple ASCII prompt and observe ommd does not crash
   herdr pane send-text wD:pDM "test"
   <bash> # Wait a moment and check pane for crash
   <read> /home/ubuntu/Workspace/oh-my-moda/wt/SA-197-swe-ommd/oh-my-moda/some-log-file  (if applicable)
5. Commit the fix.
   <bash> cd /home/ubuntu/Workspace/oh-my-moda && git add scripts/coordinator-watch.sh && git commit -m "COORDINATOR-FIX-PUSHER-UTF8: Fix herdr send-text UTF-8 segmentation to prevent ommd crashes
Co-Authored-By: Claude Code <noreply@anthropic.com>"
6. Write this handoff file.
   <write> /home/ubuntu/Workspace/oh-my-moda/handoff/COORDINATOR-FIX-PUSHER-UTF8.md (content as shown)
**Notes:** 
- Do not load any skill.
- lead 不自己改程式碼 (§8.3); 此任務由 coordinator 執行.
- After fixing, coordinator should monitor ommd pane and report to lead if the issue persists.
