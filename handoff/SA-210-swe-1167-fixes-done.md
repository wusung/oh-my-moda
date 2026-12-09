**Task ID:** SA-210-swe-1167-fixes
**From:** sa（wD:p18）
**To:** swe（SA-210-swe-1167 worktree owner）
**Background:**
Applied fixes to the SA-210-swe-1167 worktree as requested:
1. Removed numbered suggestion list, kept only ghost text.
2. Fixed prompt function to always return '>' regardless of session name.
3. Fixed welcome screen width calculation using unicode-width and display single box.

**Changes:**
- Cargo.toml: added unicode-width dependency
- crates/oh-my-moda-cli/src/render.rs: corrected prompt function
- crates/oh-my-moda-cli/src/main.rs: removed suggestion printing, replaced welcome screen

**Acceptance Criteria:**
- The interactive prompt now shows only '>' (or '[name] > ' if we had kept session name, but we removed session name per request).
- No suggestion list is printed.
- The welcome screen is a single box with proper width (using display width, not byte/char count).

**Commit:** 5e2eacf6 (SA-210-swe-1167: Fix interactive prompt and welcome screen)

## Reply
**Done:** Fixes applied to SA-210-swe-1167 worktree.
