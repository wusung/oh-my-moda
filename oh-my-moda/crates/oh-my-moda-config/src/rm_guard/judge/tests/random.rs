//! 隨機的目錄樹與寫法（L3）：與另一個獨立的算法比對。
//!
//! 參考算法先取得每個目標解析後的路徑文字，再以文字比對；判定程式則比對裝置與 inode。

use super::*;

/// xorshift；固定種子，失敗時可以重現。
struct Random(u64);

impl Random {
    fn next(&mut self, below: usize) -> usize {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        (self.0 % below as u64) as usize
    }

    fn pick<'a>(&mut self, from: &[&'a str]) -> &'a str {
        from[self.next(from.len())]
    }
}

const TOP: [&str; 9] = ["usr", "etc", "bin", "System", "tmp", "data", "work", "proc", "home"];
const NAMES: [&str; 12] = ["u", "a", "b", ".c", ".d", "Volumes", "bin", "usr", "etc", "home", "l1", "l2"];

/// 家目錄固定是 `/home/u`，其餘隨機。
fn random_tree(random: &mut Random) -> (Tree, Vec<String>) {
    let mut tree = Tree::empty();
    let mut dirs = vec!["/".to_string(), "/home".to_string(), "/home/u".to_string()];
    tree.dir("home/u");
    for _ in 0..12 + random.next(10) {
        let parent = dirs[random.next(dirs.len())].clone();
        let name = if parent == "/" { random.pick(&TOP) } else { random.pick(&NAMES) };
        let path = format!("{}/{name}", parent.trim_end_matches('/'));
        if tree.at(&path).symlink_metadata().is_ok() {
            continue;
        }
        match random.next(5) {
            0 => tree.file(&path),
            1 | 2 => {
                let target = dirs[random.next(dirs.len())].clone();
                let up = "../".repeat(path.matches('/').count() - 1);
                let relative = format!("{up}{}", target.trim_start_matches('/'));
                tree.link(if random.next(2) == 0 || relative.is_empty() { &target } else { &relative }, &path);
            }
            _ => {
                tree.dir(&path);
                dirs.push(path);
            }
        }
    }
    tree.cwd = dirs[random.next(dirs.len())].clone();
    (tree, dirs)
}

fn random_target(random: &mut Random, dirs: &[String]) -> String {
    let mut out = match random.next(4) {
        0 => "/".to_string(),
        1 | 2 => dirs[random.next(dirs.len())].clone(),
        _ => String::new(),
    };
    for _ in 0..random.next(4) {
        if !out.is_empty() && !out.ends_with('/') {
            out.push('/');
        }
        out.push_str(match random.next(8) {
            0 | 1 => "..",
            2 => ".",
            3 => random.pick(&TOP),
            _ => random.pick(&NAMES),
        });
        out.push_str(random.pick(&["", "", "/", "//"]));
    }
    out
}

/// `path` 跟隨連結後在樹中的絕對路徑。
fn real(tree: &Tree, path: &str) -> Option<String> {
    let fd = tree.open(path.as_ref(), libc::O_PATH)?;
    let real = std::fs::read_link(format!("/proc/self/fd/{}", fd.as_raw_fd())).unwrap();
    let base = tree.base.path().canonicalize().unwrap();
    Some(format!("/{}", real.strip_prefix(base).unwrap().display()))
}

/// `/System` 可能是連結，所以 `/System/Volumes` 也要先解析。
fn is_system(tree: &Tree, path: &str) -> bool {
    path.strip_prefix('/').is_some_and(|name| SYSTEM_DIRS.contains(&name)) || entry(tree, "/System/Volumes").as_deref() == Some(path)
}

fn protects(tree: &Tree, path: &str) -> bool {
    path == "/" || is_system(tree, path) || Path::new("/home/u").starts_with(path)
}

/// 目標本身的絕對路徑：解析所在的目錄，不跟隨最後一段。
fn entry(tree: &Tree, target: &str) -> Option<String> {
    place(tree, target).map(|(parent, name)| format!("{}/{name}", parent.trim_end_matches('/')))
}

/// 目標所在的目錄與名稱，都已解析；名稱是 `.`、`..` 或空的時回 `None`。
fn place(tree: &Tree, target: &str) -> Option<(String, String)> {
    let trimmed = target.trim_end_matches('/');
    let (parent, name) = match trimmed.rsplit_once('/') {
        Some((parent, name)) => (format!("{parent}/"), name),
        None => (".".to_string(), trimmed),
    };
    (!matches!(name, "" | "." | "..")).then_some(())?;
    Some((real(tree, &parent)?, name.to_string()))
}

fn expected(tree: &Tree, targets: &[String]) -> bool {
    let one = |target: &String| {
        if target.is_empty() {
            return false;
        }
        // 刪除的是這個名稱本身
        let itself = entry(tree, target).is_some_and(|path| {
            let kind = tree.at(&path).symlink_metadata().ok();
            kind.is_some_and(|k| (k.is_dir() && protects(tree, &path)) || (k.is_symlink() && is_system(tree, &path)))
        });
        // 結尾的斜線會跟隨連結
        let followed = target.ends_with('/') && real(tree, target).is_some_and(|path| tree.at(&path).is_dir() && protects(tree, &path));
        itself || followed
    };
    let named: Vec<String> = targets.iter().filter_map(|t| place(tree, t)).filter(|(parent, _)| parent == "/home/u").map(|(_, name)| name).collect();
    let all: Vec<String> = std::fs::read_dir(tree.at("home/u")).unwrap().map(|e| e.unwrap().file_name().into_string().unwrap()).collect();
    let covered = |hidden: bool| {
        let group: Vec<&String> = all.iter().filter(|n| n.starts_with('.') == hidden).collect();
        group.len() > 1 && group.iter().all(|n| named.contains(n))
    };
    targets.iter().any(one) || covered(true) || covered(false)
}

#[test]
fn l3_agrees_with_resolved_paths() {
    let mut random = Random(0x9e37_79b9_7f4a_7c15);
    let (mut refused, mut total) = (0, 0);
    for _ in 0..400 {
        let (tree, dirs) = random_tree(&mut random);
        for round in 0..60 {
            // 每隔幾次列出家目錄的項目，才測得到「全部內容」
            let targets: Vec<String> = if round % 6 == 0 {
                let entries = std::fs::read_dir(tree.at("home/u")).unwrap().map(|e| format!("/home/u/{}", e.unwrap().file_name().display()));
                entries.filter(|_| random.next(6) > 0).collect()
            } else {
                (0..1 + random.next(3)).map(|_| random_target(&mut random, &dirs)).collect()
            };
            let hit = judge(&targets, Some("/home/u".as_ref()), &tree);
            assert_eq!(hit.is_some(), expected(&tree, &targets), "{targets:?}（目前目錄 {}，家目錄項目 {:?}）：{hit:?}", tree.cwd, tree.list("/home/u".as_ref()));
            refused += usize::from(hit.is_some());
            total += 1;
        }
    }
    // 兩種結果都要夠多，比對才有意義
    assert!(refused > total / 10 && refused < total * 9 / 10, "{refused}/{total}");
}
