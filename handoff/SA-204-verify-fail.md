**Task ID:** SA-204
**失敗項目:**
Compilation error: no field `tools` on type `&Settings`

**真實輸出:**
error[E0609]: no field `tools` on type `&Settings`
   --> crates/oh-my-moda-cli/src/main.rs:645:43
    |
645 |     } else if let Some(tools) = &settings.tools {
    |                                           ^^^^^ unknown field
    |
    = note: available fields are: `model`, `permissions`, `keybindings`, `hooks`, `skills` ... and 7 others

**建議修正點:**
The changes in SA-204 introduced a reference to `settings.tools` but the Settings struct does not have a `tools` field. Please check the definition of Settings in crates/oh-my-moda-config/src/permission.rs or wherever it is defined, and either add the missing field or adjust the code to use an existing field. After fixing, re-run the build to confirm it passes, then resubmit the merge request.