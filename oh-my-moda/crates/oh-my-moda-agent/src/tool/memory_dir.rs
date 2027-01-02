//! 單一記憶目錄解析（SA-178 seg2a）。
//!
//! 供 CLI、帶入、擷取、`memory` 工具、`protected_paths.rs`、`block_gate.rs` 共用。
//! 順序：`--project`（預設位置下的 slug，不截斷、不雜湊）＞
//! `OMMD_MEMORY_DIR`（`lookup_env`，含 `OMD_` 舊名；相對路徑接 cwd）＞
//! `<HOME>/.claude/projects/<key>/memory`。不讀 `CLAUDE_CONFIG_DIR`。
//!
//! 長專案鍵：UTF-16 code unit 非 `[A-Za-z0-9]` 換成 `-`；≤200 原樣；>200 取前 200＋`-`＋base36(h)。
//! h = h*31 + c（i32 wrapping，初值 0），c 取原始路徑的 UTF-16。i32::MIN 尾碼 zik0zk，不用 abs()。

use std::path::{Path, PathBuf};

/// 將 `--project` 的值編碼為目錄安全的 slug（不截斷、不雜湊，向後相容）。
fn project_slug(s: &str) -> String {
    s.chars()
        .map(|c| if c.is_ascii_alphanumeric() { c } else { '-' })
        .collect()
}

/// 以 UTF-16 code unit 編碼專案鍵：非 `[A-Za-z0-9]` 代碼單元換成 `-`。
/// 長度 ≤200 原樣；>200 取前 200 ＋ `-` ＋ `base36(h.unsigned_abs())`。
pub fn project_key_for(path: &Path) -> String {
    let lossy = path.to_string_lossy();
    let utf16: Vec<u16> = lossy.encode_utf16().collect();
    let mut slug = String::with_capacity(utf16.len());
    for &cu in &utf16 {
        if let Some(ch) = char::from_u32(cu as u32) {
            if ch.is_ascii_alphanumeric() {
                slug.push(ch);
            } else {
                slug.push('-');
            }
        } else {
            slug.push('-');
        }
    }
    if slug.len() <= 200 {
        return slug;
    }
    let h: i32 = utf16.iter().fold(0, |h, &c| h.wrapping_mul(31).wrapping_add(c as i32));
    let base36 = to_base36(h.unsigned_abs());
    format!("{}-{}", &slug[..200], base36)
}

/// 舊式專案鍵（不截斷、不雜湊，僅 char 逐元替換）：用於回退判斷，與
/// `project_key_for` 在 ≤200 字元時結果相同。
pub fn old_project_key_for(path: &Path) -> String {
    path.to_string_lossy()
        .chars()
        .map(|c| if c.is_ascii_alphanumeric() { c } else { '-' })
        .collect()
}

fn to_base36(mut n: u32) -> String {
    if n == 0 {
        return "0".to_string();
    }
    let mut digits = Vec::new();
    while n > 0 {
        let rem = (n % 36) as u8;
        digits.push(if rem < 10 { b'0' + rem } else { b'a' + rem - 10 });
        n /= 36;
    }
    digits.reverse();
    String::from_utf8(digits).unwrap()
}

/// 目錄內是否有 `.md` 檔（用於回退判斷，不只看目錄是否存在）。
fn has_md_files(dir: &Path) -> bool {
    let Ok(entries) = std::fs::read_dir(dir) else { return false };
    entries
        .filter_map(|e| e.ok())
        .any(|e| e.path().extension().map_or(false, |ext| ext == "md"))
}

/// 解析記憶目錄（含舊/新鍵回退）。`project_override` 為 `Some` 時代表 `--project`，
/// 不套用回退；為 `None` 時走預設導出並檢查舊目錄相容性。
pub fn resolve_memory_dir(
    cwd: &Path,
    home: &Path,
    project_override: Option<&str>,
) -> Option<PathBuf> {
    let default_dir = || -> Option<PathBuf> {
        let root = oh_my_moda_config::trust::trust_unit(cwd);
        let key = project_key_for(&root);
        Some(
            home.join(".claude")
                .join("projects")
                .join(key)
                .join("memory"),
        )
    };

    match project_override {
        Some(project) if !project.is_empty() => {
            let key = project_slug(project);
            Some(
                home.join(".claude")
                    .join("projects")
                    .join(key)
                    .join("memory"),
            )
        }
        _ => {
            let new_dir = default_dir()?;
            // 回退：檢查新舊目錄的 .md 檔，不可只看目錄存在與否。
            let root = oh_my_moda_config::trust::trust_unit(cwd);
            let old_key = old_project_key_for(&root);
            let old_dir = home.join(".claude").join("projects").join(old_key).join("memory");
            let new_has_md = has_md_files(&new_dir);
            let old_has_md = has_md_files(&old_dir);
            match (new_has_md, old_has_md) {
                (true, true) => {
                    eprintln!(
                        "ommd: warning: memory directory changed: {} (old: {})",
                        new_dir.display(),
                        old_dir.display()
                    );
                    Some(new_dir)
                }
                (true, false) => Some(new_dir),
                (false, true) => {
                    eprintln!(
                        "ommd: warning: memory directory changed: {} (old: {})",
                        new_dir.display(),
                        old_dir.display()
                    );
                    Some(old_dir)
                }
                (false, false) => Some(new_dir),
            }
        }
    }
}

/// 符號連結若指向 `memory_dir` 以外，則不安全；讀寫不應跟隨。
/// 非連結或目標在內部 → false；連出目錄外 → true；讀取失敗 → true（保守）。
pub fn symlink_outside(link: &Path, memory_dir: &Path) -> bool {
    let Ok(meta) = std::fs::symlink_metadata(link) else {
        return false;
    };
    if !meta.file_type().is_symlink() {
        return false;
    }
    let Ok(target) = std::fs::read_link(link) else {
        return true;
    };
    let target = if target.is_absolute() {
        target
    } else {
        link.parent().unwrap_or(link).join(target)
    };
    !target.starts_with(memory_dir)
}

/// 以 0o700 建立目錄（僅新建目錄受影響，既有目錄權限不變）。
pub fn create_dir_700(dir: &Path) -> std::io::Result<()> {
    let newly = matches!(
        std::fs::metadata(dir),
        Err(e) if e.kind() == std::io::ErrorKind::NotFound
    );
    let mut builder = std::fs::DirBuilder::new();
    builder.recursive(true);
    #[cfg(unix)]
    {
        use std::os::unix::fs::DirBuilderExt;
        builder.mode(0o700_u32);
    }
    builder.create(dir)?;
    if newly {
        #[cfg(unix)]
        {
            use std::os::unix::fs::PermissionsExt;
            let metadata = std::fs::metadata(dir)?;
            let mut permissions = metadata.permissions();
            permissions.set_mode(0o700_u32);
            std::fs::set_permissions(dir, permissions)?;
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests;
