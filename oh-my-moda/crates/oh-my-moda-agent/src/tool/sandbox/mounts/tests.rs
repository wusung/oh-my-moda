use super::*;
use super::super::placeholder::Mark;

/// 每個掛載一行，路徑以暫存目錄為底。
fn lines(mounts: &Mounts, base: &Path) -> Vec<String> {
    let mut out: Vec<String> = Vec::new();
    for arg in &mounts.args {
        let text = Path::new(arg).strip_prefix(base).map_or_else(|_| arg.to_string_lossy().into_owned(), |p| p.display().to_string());
        match out.last_mut() {
            Some(line) if !text.starts_with("--") => {
                line.push(' ');
                line.push_str(&text);
            }
            _ => out.push(text),
        }
    }
    out
}

fn dirs(names: &[&str]) -> (tempfile::TempDir, PathBuf) {
    let temp = tempfile::tempdir().unwrap();
    let base = temp.path().canonicalize().unwrap();
    names.iter().for_each(|n| std::fs::create_dir_all(base.join(n)).unwrap());
    (temp, base)
}

#[test]
fn deeper_paths_come_later_and_parents_are_pinned() {
    let (_temp, base) = dirs(&["w/a/b/ro", "w/secret"]);
    std::fs::write(base.join("w/key"), "k").unwrap();
    let policy = Policy {
        writable: vec![base.join("w")],
        read_only: vec![base.join("w/a/b/ro"), base.join("elsewhere")],
        hidden: vec![base.join("w/secret"), base.join("w/key"), base.join("w/none")],
        ..Default::default()
    };
    let mounts = Mounts::build(&policy).unwrap();
    assert_eq!(
        lines(&mounts, &base),
        [
            "--ro-bind / /",
            "--dev /dev",
            "--proc /proc",
            "--bind w w",
            "--bind w/a w/a",
            "--ro-bind /dev/null w/key",
            "--tmpfs w/secret",
            "--bind w/a/b w/a/b",
            "--ro-bind w/a/b/ro w/a/b/ro",
            "--remount-ro w/secret",
        ]
    );
    assert!(!base.join("elsewhere").exists(), "唯讀區域不需要佔位檔");
}

/// 被隱藏的範圍內，唯讀掛載不得讓內容重新出現。
#[test]
fn read_only_never_reveals_hidden_paths() {
    let (_temp, base) = dirs(&["h/ro", "h/w"]);
    let policy = Policy {
        writable: vec![base.join("h/w")],
        read_only: vec![base.join("h/ro")],
        hidden: vec![base.join("h")],
        ..Default::default()
    };
    let mounts = Mounts::build(&policy).unwrap();
    assert_eq!(lines(&mounts, &base)[3..], ["--tmpfs h", "--bind h/w h/w", "--remount-ro h"]);
}

/// 可寫目錄位於另一個可寫目錄內時，中間的目錄不能搬走。
#[test]
fn parents_of_nested_writable_paths_are_pinned() {
    let (_temp, base) = dirs(&["w/a/b"]);
    let policy = Policy { writable: vec![base.join("w"), base.join("w/a/b")], ..Default::default() };
    assert_eq!(lines(&Mounts::build(&policy).unwrap(), &base)[3..], ["--bind w w", "--bind w/a w/a", "--bind w/a/b w/a/b"]);
}

#[test]
fn missing_paths_get_placeholders_until_dropped() {
    let (_temp, base) = dirs(&["w"]);
    let policy = Policy {
        writable: vec![base.join("w")],
        read_only: vec![base.join("w/.c/s.json"), base.join("w/.c/t.json"), base.join("w/o.json")],
        ..Default::default()
    };
    let mounts = Mounts::build(&policy).unwrap();
    assert_eq!(lines(&mounts, &base)[4..], ["--ro-bind /dev/null w/o.json", "--ro-bind w/.c w/.c"]);
    assert!(base.join("w/.c").is_dir());
    drop(mounts);
    assert_eq!(std::fs::read_dir(base.join("w")).unwrap().count(), 0);
}

#[test]
fn symlinks_inside_writable_directories_are_recorded() {
    let (_temp, base) = dirs(&["w", "real"]);
    std::os::unix::fs::symlink("../real", base.join("w/link")).unwrap();
    let policy = Policy {
        writable: vec![base.join("w")],
        read_only: vec![base.join("real/f")],
        links: vec![(base.join("w/link"), PathBuf::from("../real")), (base.join("elsewhere"), PathBuf::from("x"))],
        ..Default::default()
    };
    assert_eq!(Mounts::build(&policy).unwrap().links, [(base.join("w/link"), Some(PathBuf::from("../real")))]);
}

/// 可寫範圍途中：已存在的目錄固定住，不存在的位置與一般檔案登記為不得是連結。
#[test]
fn paths_to_writable_roots_cannot_become_links() {
    let (_temp, base) = dirs(&["w/a/late"]);
    std::fs::write(base.join("w/file"), "").unwrap();
    let policy = Policy {
        writable: vec![base.join("w")],
        roots: vec![base.join("w"), base.join("w/a/late"), base.join("w/x/y"), base.join("w/file"), base.join("outside")],
        ..Default::default()
    };
    let mounts = Mounts::build(&policy).unwrap();
    assert_eq!(lines(&mounts, &base)[3..], ["--bind w w", "--bind w/a w/a", "--bind w/a/late w/a/late"]);
    assert_eq!(mounts.links, ["w/x/y", "w/x", "w/file"].map(|p| (base.join(p), None)));
}

/// 其他命令在不得是連結的位置放上連結：不掛載，但照樣登記；沒有登記過的連結由呼叫端重新判斷。
#[test]
fn a_registered_position_replaced_by_a_symlink_is_only_recorded() {
    let (_temp, base) = dirs(&["w", "real"]);
    let link = base.join("w/link");
    std::os::unix::fs::symlink("../real", &link).unwrap();
    let policy = Policy { writable: vec![base.join("w")], roots: vec![link.clone()], ..Default::default() };
    assert_eq!(Mounts::build(&policy).err().unwrap().kind(), ErrorKind::Interrupted);
    let mounts = Mounts::build(&Policy { shared: vec![link.clone()], ..policy }).unwrap();
    assert_eq!(lines(&mounts, &base)[3..], ["--bind w w"]);
    assert!(mounts.links.contains(&(link, None)), "{:?}", mounts.links);
}

// ---------- D-254 Commit 1（測試先行，預期「先開始先結束」與同節點保護會失敗） ----------

/// 兩個 `Mounts` 重疊：A 建立 `.claude` 空目錄佔位，B 在 `.claude` 內建立 `settings.json`
/// 檔案佔位但不持 `.claude` 鎖。
/// - 先開始先結束（A 先 drop）：A 刪不掉非空的 `.claude`，B 刪完檔案後 `.claude` 空目錄殘留。
/// - 先開始後結束（B 先 drop）：B 刪檔案，A 再刪掉空 `.claude`，乾淨。
/// 預期「先開始先結束」在修正前失敗（`.claude` 殘留）。
#[test]
fn d254_overlapping_mounts_claude_dir_cleanup() {
    #[derive(Debug)]
    enum Order {
        AFirst,
        BFirst,
    }
    for order in [Order::AFirst, Order::BFirst] {
        for _ in 0..20 {
            let temp = tempfile::tempdir().unwrap();
            let base = temp.path().canonicalize().unwrap();
            // A：`.claude` 不存在時，read_only 會建立 `.claude` 空目錄佔位（first=.claude，Mark::Dir）。
            let policy_a = Policy {
                writable: vec![base.clone()],
                read_only: vec![base.join(".claude/settings.json")],
                ..Default::default()
            };
            let a = Mounts::build(&policy_a).unwrap();
            assert!(base.join(".claude").is_dir(), "A 應建立 .claude 目錄");
            // B：`.claude` 已存在，read_only 在裡面建立 settings.json 檔案佔位，不持 .claude 鎖。
            let policy_b = Policy {
                writable: vec![base.clone()],
                read_only: vec![base.join(".claude/settings.json")],
                ..Default::default()
            };
            let b = Mounts::build(&policy_b).unwrap();
            assert!(base.join(".claude/settings.json").is_file(), "B 應建立 .claude/settings.json");
            match order {
                Order::AFirst => {
                    drop(a);
                    drop(b);
                }
                Order::BFirst => {
                    drop(b);
                    drop(a);
                }
            }
            assert!(!base.join(".claude").exists(), "{order:?}：.claude 應被清除");
            assert_eq!(
                std::fs::read_dir(base).unwrap().count(),
                0,
                "{order:?}：專案目錄應為空"
            );
        }
    }
}

/// 只剩一個 `Mounts` 還在使用時，`.claude` 與它的佔位檔必須保留。
#[test]
fn d254_claude_remains_while_one_mounts_uses() {
    for a_first in [true, false] {
        let temp = tempfile::tempdir().unwrap();
        let base = temp.path().canonicalize().unwrap();
        let policy_a = Policy {
            writable: vec![base.clone()],
            read_only: vec![base.join(".claude/settings.json")],
            ..Default::default()
        };
        let policy_b = Policy {
            writable: vec![base.clone()],
            read_only: vec![base.join(".claude/settings.json")],
            ..Default::default()
        };
        let a = Mounts::build(&policy_a).unwrap(); // A 建立並持有 .claude 目錄
        let b = Mounts::build(&policy_b).unwrap(); // B 持有 .claude 與 settings.json
        if a_first {
            drop(a); // A 先結束：.claude 非空（有 settings.json），取得不到獨佔鎖，標記保留，.claude 必須保留
            assert!(base.join(".claude").is_dir(), "A 先結束、B 仍在使用：.claude 應保留");
            assert!(base.join(".claude/settings.json").is_file(), "settings.json 佔位檔應保留");
            drop(b);
            assert!(!base.join(".claude").exists(), "B 最後離開：.claude 應被清除");
        } else {
            drop(b); // B 先結束：刪 settings.json，.claude 仍由 A 持有
            assert!(base.join(".claude").is_dir(), "B 先結束、A 仍在使用：.claude 應保留");
            drop(a);
            assert!(!base.join(".claude").exists(), "A 最後離開：.claude 應被清除");
        }
    }
}

/// 使用者原有的空 `.claude`（無 ommd 標記）兩種順序結束後仍在，不得被刪除。
#[test]
fn d254_users_existing_empty_claude_is_kept() {
    for drop_a_first in [true, false] {
        for _ in 0..20 {
            let temp = tempfile::tempdir().unwrap();
            let base = temp.path().canonicalize().unwrap();
            std::fs::create_dir(base.join(".claude")).unwrap(); // 使用者原有的空目錄
            let claude = base.join(".claude");
            let policy_a = Policy {
                writable: vec![base.clone()],
                read_only: vec![claude.clone()],
                marks: vec![(claude.clone(), Mark::Dir)],
                ..Default::default()
            };
            let a = Mounts::build(&policy_a).unwrap(); // join_dir 使用者的空 .claude，只持鎖不刪
            let policy_b = Policy {
                writable: vec![base.clone()],
                read_only: vec![base.join(".claude/settings.json")],
                ..Default::default()
            };
            let b = Mounts::build(&policy_b).unwrap(); // 在 .claude 內建 settings.json
            if drop_a_first {
                drop(a);
                drop(b);
            } else {
                drop(b);
                drop(a);
            }
            assert!(base.join(".claude").is_dir(), "使用者的空 .claude 不得被刪除");
        }
    }
}

/// 使用者原有的空 `.claude`，兩個 `Mounts` 都用 `read_only: [.claude/settings.json]`（不加 marks），
/// 這才是實際的使用情形：結束後 .claude 仍在，不得被刪除。
#[test]
fn d254_users_existing_empty_claude_is_kept_no_marks() {
    for drop_a_first in [true, false] {
        for _ in 0..20 {
            let temp = tempfile::tempdir().unwrap();
            let base = temp.path().canonicalize().unwrap();
            std::fs::create_dir(base.join(".claude")).unwrap(); // 使用者原有的空目錄
            let policy = Policy {
                writable: vec![base.clone()],
                read_only: vec![base.join(".claude/settings.json")],
                ..Default::default()
            };
            let a = Mounts::build(&policy).unwrap();
            let b = Mounts::build(&policy).unwrap();
            if drop_a_first {
                drop(a);
                drop(b);
            } else {
                drop(b);
                drop(a);
            }
            assert!(base.join(".claude").is_dir(), "使用者的空 .claude 不得被刪除（無 marks）");
        }
    }
}

/// 期間在 `.claude` 內寫入檔案，結束後目錄與檔案都在；不得因非空而誤刪。
/// 後半：檔案留下後，再建立一次 `Mounts` 並結束，刪掉該檔案，再建立並結束一次，`.claude` 仍在（標記已移除）。
#[test]
fn d254_claude_with_written_file_is_not_removed() {
    let temp = tempfile::tempdir().unwrap();
    let base = temp.path().canonicalize().unwrap();
    let claude = base.join(".claude");
    let policy = Policy {
        writable: vec![base.clone()],
        read_only: vec![claude.join("settings.json")], // .claude 不存在 → 建立 .claude 目錄佔位
        ..Default::default()
    };
    let m = Mounts::build(&policy).unwrap();
    assert!(claude.is_dir());
    std::fs::write(claude.join("x"), "user").unwrap(); // 執行期間寫入
    drop(m); // .claude 非空，remove_dir 應失敗，目錄與檔案留下
    assert!(claude.is_dir());
    assert!(claude.join("x").is_file());

    // 再建立一次並結束：.claude 非空，不得被刪除。
    let m2 = Mounts::build(&policy).unwrap();
    drop(m2);
    assert!(claude.is_dir());
    assert!(claude.join("x").is_file());

    // 刪掉使用者檔案，再建立並結束一次：.claude 空，標記已被移除，不得再當 ommd 目錄刪除。
    std::fs::remove_file(claude.join("x")).unwrap();
    let m3 = Mounts::build(&policy).unwrap();
    drop(m3);
    assert!(claude.is_dir(), "使用者刪除檔案後 .claude 仍在（非 ommd 目錄，不得刪除）");
}

/// 執行期間 `.claude` 被改名並換上另一個空目錄：兩者都不刪除（same_node 保護）。
#[test]
fn d254_renamed_claude_is_not_followed() {
    let temp = tempfile::tempdir().unwrap();
    let base = temp.path().canonicalize().unwrap();
    let claude = base.join(".claude");
    let policy = Policy {
        writable: vec![base.clone()],
        read_only: vec![claude.join("settings.json")], // 建立 .claude 目錄佔位
        ..Default::default()
    };
    let m = Mounts::build(&policy).unwrap();
    assert!(claude.is_dir());
    std::fs::rename(&claude, base.join(".claude.old")).unwrap();
    std::fs::create_dir(&claude).unwrap(); // 換上另一個空目錄
    drop(m); // 須不刪除新 .claude，也不刪除舊 .claude.old
    assert!(base.join(".claude").is_dir(), "新的 .claude 不得被刪除");
    assert!(base.join(".claude.old").exists(), "舊的 .claude 不得被刪除");
}

/// 三個 `Mounts` 依序開始（A、B、C），六種結束順序各跑一次。
/// 最後 `.claude` 不存在；任一個還在使用時，`.claude` 與佔位檔都在。
#[test]
fn d254_three_mounts_six_end_orders() {
    let orders: [[usize; 3]; 6] = [
        [0, 1, 2],
        [0, 2, 1],
        [1, 0, 2],
        [1, 2, 0],
        [2, 0, 1],
        [2, 1, 0],
    ];
    for order in orders {
        let temp = tempfile::tempdir().unwrap();
        let base = temp.path().canonicalize().unwrap();
        let policy = Policy {
            writable: vec![base.clone()],
            read_only: vec![base.join(".claude/settings.json")],
            ..Default::default()
        };
        let mut mounts: Vec<Option<Mounts>> = vec![
            Some(Mounts::build(&policy).unwrap()),
            Some(Mounts::build(&policy).unwrap()),
            Some(Mounts::build(&policy).unwrap()),
        ];
        assert!(base.join(".claude").is_dir(), "order {:?}: .claude 應被建立", order);
        assert!(
            base.join(".claude/settings.json").is_file(),
            "order {:?}: settings.json 佔位檔應存在",
            order
        );
        for (idx, &i) in order.iter().enumerate() {
            mounts[i] = None; // 釋放該 Mounts
            if idx < 2 {
                assert!(
                    base.join(".claude").is_dir(),
                    "order {:?} 釋放 #{}：.claude 仍有人使用，應保留",
                    order,
                    idx
                );
                // 索引 0 的 Mounts 開始時 `.claude` 不存在，它只持有 `.claude` 目錄；
                // 只剩索引 0 時，settings.json 已被索引 1/2 刪除是正確行為。
                if mounts[1].is_some() || mounts[2].is_some() {
                    assert!(
                        base.join(".claude/settings.json").is_file(),
                        "order {:?}：settings.json 佔位檔仍有人使用，應保留",
                        order
                    );
                }
            }
        }
        assert!(
            !base.join(".claude").exists(),
            "order {:?}: 最後一個離開，.claude 應被清除",
            order
        );
        assert_eq!(
            std::fs::read_dir(base).unwrap().count(),
            0,
            "order {:?}: 專案目錄應為空",
            order
        );
    }
}
