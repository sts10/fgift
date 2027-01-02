use std::fs;
use std::path::Path;
use std::process::{Command, Output};

fn with_files(test: &str, check: impl FnOnce(&Path)) {
    let dir =
        Path::new(env!("CARGO_TARGET_TMPDIR")).join(format!("fgift-{}-{test}", std::process::id()));
    fs::create_dir(&dir).unwrap();
    fs::write(dir.join("names.csv"), "Name\nAlice\nBob\n").unwrap();
    check(&dir);
    fs::remove_dir_all(dir).unwrap();
}

fn run(dir: &Path, args: &[&str], input: &[u8]) -> Output {
    let stdin = dir.join("answer.txt");
    fs::write(&stdin, input).unwrap();
    Command::new(env!("CARGO_BIN_EXE_fgift"))
        .current_dir(dir)
        .args(args)
        .stdin(fs::File::open(stdin).unwrap())
        .output()
        .unwrap()
}

fn assert_error(output: Output, expected: &str) {
    let stderr = String::from_utf8_lossy(&output.stderr);
    assert_eq!(output.status.code(), Some(1), "{stderr}");
    assert!(stderr.contains(expected), "{stderr}");
    assert!(!stderr.contains("panicked"), "{stderr}");
    assert!(output.stdout.is_empty());
}

#[test]
fn reports_bad_names_files() {
    with_files("names", |dir| {
        for name in ["names", "names.txt"] {
            assert_error(run(dir, &[name], b""), ".csv or .json");
        }
        fs::write(dir.join("bad.csv"), "Name\nAlice,Bob\n").unwrap();
        fs::write(dir.join("bad.json"), "{").unwrap();
        for name in ["missing.csv", "missing.json", "bad.csv", "bad.json"] {
            assert_error(run(dir, &[name], b""), name);
        }
    });
}

#[test]
fn reports_unreadable_optional_files_and_unwritable_output() {
    with_files("paths", |dir| {
        for option in ["--previous", "--special", "--output"] {
            let path = "missing/file.txt";
            assert_error(run(dir, &[option, path, "names.csv"], b""), path);
        }
        fs::create_dir(dir.join("folder")).unwrap();
        assert_error(run(dir, &["-o", "folder", "names.csv"], b""), "folder");
    });
}

#[test]
fn lines_back_requires_a_previous_years_file() {
    with_files("missing-history", |dir| {
        let output = run(dir, &["--lines-back", "2", "names.csv"], b"");
        assert_eq!(output.status.code(), Some(2));
        assert!(String::from_utf8_lossy(&output.stderr).contains("--previous"));
    });
}

#[test]
fn lines_back_only_reads_the_requested_lines() {
    with_files("history", |dir| {
        fs::write(dir.join("history.txt"), b"2025\n\n\xff\n").unwrap();
        let draw = |limit| {
            run(
                dir,
                &["-p", "history.txt", "--lines-back", limit, "names.csv"],
                b"",
            )
        };
        assert!(draw("2").status.success());
        assert_error(draw("3"), "history.txt");
        assert_error(
            run(dir, &["-p", "history.txt", "names.csv"], b""),
            "history.txt",
        );
    });
}

#[test]
fn invalid_special_requests_leave_existing_output_untouched() {
    with_files("requests", |dir| {
        let output = dir.join("gifts.txt");
        fs::write(&output, "keep this").unwrap();
        for request in [
            "Bob to Alice",
            "Bob gives to Eve",
            "Bob gives to Bob",
            "Alice gives to Alice",
        ] {
            fs::write(
                dir.join("requests.txt"),
                format!("Alice gives to Bob\n{request}\n"),
            )
            .unwrap();
            let result = run(
                dir,
                &["-s", "requests.txt", "-o", "gifts.txt", "names.csv"],
                b"y\n",
            );
            assert_eq!(fs::read_to_string(&output).unwrap(), "keep this");
            assert_error(result, "line 2");
        }
    });
}

#[test]
fn writes_valid_assignments_to_stdout_or_a_new_file() {
    with_files("success", |dir| {
        fs::write(dir.join("names.JSON"), r#"{"names":[["Alice"],["Bob"]]}"#).unwrap();
        let expected = b"Alice gives to Bob\nBob gives to Alice\n";
        let terminal = run(dir, &["names.JSON"], b"");
        assert!(terminal.status.success(), "{terminal:?}");
        assert_eq!(terminal.stdout, expected);
        let file = run(dir, &["-o", "gifts.txt", "names.csv"], b"");
        assert!(file.status.success(), "{file:?}");
        assert!(file.stdout.is_empty());
        assert_eq!(fs::read(dir.join("gifts.txt")).unwrap(), expected);
    });
}

#[test]
fn overwriting_requires_explicit_confirmation() {
    with_files("overwrite", |dir| {
        let output = dir.join("gifts.txt");
        fs::write(&output, "keep this").unwrap();
        let args = ["-o", "gifts.txt", "names.csv"];
        for answer in ["n\n", "\n", ""] {
            let result = run(dir, &args, answer.as_bytes());
            assert!(result.status.success(), "{result:?}");
            assert!(result.stdout.is_empty());
            assert_eq!(fs::read_to_string(&output).unwrap(), "keep this");
        }
        let result = run(dir, &args, b"y\r\n");
        assert!(result.status.success(), "{result:?}");
        assert_eq!(
            fs::read_to_string(output).unwrap(),
            "Alice gives to Bob\nBob gives to Alice\n"
        );
    });
}
