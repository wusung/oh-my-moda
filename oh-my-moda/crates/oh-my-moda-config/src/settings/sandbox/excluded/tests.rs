use super::is_command_excluded;

fn check(list: &[&str], leaves: &[&str], stays: &[&str]) {
    let list: Vec<String> = list.iter().map(|s| s.to_string()).collect();
    for c in leaves {
        assert!(is_command_excluded(c, &list), "應離開沙箱：{c}");
    }
    for c in stays {
        assert!(!is_command_excluded(c, &list), "應留在沙箱：{c}");
    }
}

#[test]
fn every_segment_must_be_listed() {
    check(
        &["docker", "podman"],
        &["docker", "docker ps", "docker ps && podman ps; docker x | podman y", "docker rm $(docker ps -q)", "docker ps 2>&1", "docker ps &"],
        &[
            "touch x",
            "docker ps && touch ~/x",
            "docker ps || touch ~/x",
            "docker ps; touch ~/x",
            "docker ps\ntouch ~/x",
            "docker ps & touch ~/x",
            "docker ps | tee ~/x",
            "docker ps $(touch ~/x)",
            "docker ps `touch ~/x`",
            "docker ps \"$(touch ~/x)\"",
            "docker ps <(touch ~/x)",
            "docker ps <<E\n$(touch ~/x)\nE",
            "",
        ],
    );
}

#[test]
fn shapes_that_stay_sandboxed() {
    check(
        &["docker"],
        &[],
        &[
            "docker ps > ~/x",
            "(docker ps)",
            "if docker ps; then docker ps; fi",
            "docker() { touch x; }; docker",
            "$X ps",
            "LD_PRELOAD=./x.so docker ps",
            "/tmp/docker ps",
            "sudo docker ps",
            "docker 'unclosed",
        ],
    );
}

#[test]
fn patterns() {
    check(&["docker compose *"], &["docker compose", "docker compose up -d"], &["docker ps", "docker composer"]);
    check(&["npm run a && npm run b"], &["npm run a && npm run b"], &["npm run a"]);
    check(&["*"], &["touch ~/x; (anything) > y"], &[]);
    check(&[], &[], &["docker ps", ""]);
}
