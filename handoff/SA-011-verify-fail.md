**Task ID:** SA-011
**Failure:** Merge guard failed: changes outside crates/ that will not be compiled
**Details:** When merging branch SA-011-swe-1090 into batch-20261207-0033, merge-guard.sh detected .rs files outside crates/ that will not be compiled: oh-my-moda/main.rs
**Suggested fix:** Ensure all Rust source changes are under crates/ directory so they are compiled, or adjust the build system to include those files.
**分類：** 實作缺陷