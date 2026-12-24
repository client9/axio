use std::fs;
use std::path::PathBuf;
use std::process::{Command, Output};

struct Workspace(PathBuf);

impl Workspace {
    fn new(name: &str) -> Self {
        let path = std::env::temp_dir().join(format!("axio-{}-{name}", std::process::id()));
        fs::create_dir(&path).unwrap();
        Self(path)
    }
    fn cli(&self, args: &[&str]) -> Output {
        Command::new(env!("CARGO_BIN_EXE_experiment01"))
            .current_dir(&self.0)
            .args(args)
            .output()
            .unwrap()
    }
    fn generate(&self, name: &str, options: &[&str]) {
        let mut args = vec!["--out", name];
        args.extend(options);
        let output = self.cli(&args);
        assert!(
            output.status.success(),
            "{}",
            String::from_utf8_lossy(&output.stderr)
        );
        assert!(output.stdout.is_empty());
        let path = self.0.join(name);
        assert_eq!(fs::read_dir(&path).unwrap().count(), 5);
        assert!(fs::read(path.join("COMPLETE")).unwrap().is_empty());
    }
    fn read(&self, name: &str, file: &str) -> String {
        let text = fs::read_to_string(self.0.join(name).join(file)).unwrap();
        assert!(!text.contains('\r'));
        text
    }
}
impl Drop for Workspace {
    fn drop(&mut self) {
        fs::remove_dir_all(&self.0).unwrap();
    }
}

#[test]
fn limits_and_invalid_arguments() {
    let w = Workspace::new("limits");
    assert!(w.cli(&["--help"]).status.success());
    assert!(!w.cli(&[]).status.success());
    assert!(!w.cli(&["--out"]).status.success());
    for (flag, value) in [
        ("--unknown", "1"),
        ("--max-cost", "0"),
        ("--max-cost", "11"),
        ("--max-arity", "0"),
        ("--max-arity", "5"),
        ("--sample-max", "16"),
        ("--fuel", "0"),
        ("--fuel", "-1"),
        ("--max-nodes", "0"),
        ("--max-observation-bytes", "0"),
        ("--max-nodes", "1"),
        ("--max-observation-bytes", "57983"),
    ] {
        let out = w.cli(&["--out", "reject", flag, value]);
        assert!(!out.status.success(), "{flag} {value}");
        let msg = String::from_utf8_lossy(&out.stderr);
        assert!(msg.contains("Incomplete run"));
        if value == "57983" {
            assert!(msg.contains("57984") && msg.contains("57983"));
        }
        if flag == "--max-nodes" && value == "1" {
            assert!(msg.contains("node limit"));
        }
        assert!(!w.0.join("reject/COMPLETE").exists());
    }
    w.generate("exact", &["--max-observation-bytes", "57984"]);
    let before = w.read("exact", "config.tsv");
    assert!(!w.cli(&["--out", "exact"]).status.success());
    assert_eq!(before, w.read("exact", "config.tsv"));
}

#[test]
fn reproducibility_and_generation_invariance() {
    let w = Workspace::new("repeat");
    w.generate("default", &[]);
    w.generate("repeat", &[]);
    for file in [
        "config.tsv",
        "functions.tsv",
        "groups.tsv",
        "summary.tsv",
        "COMPLETE",
    ] {
        assert_eq!(w.read("default", file), w.read("repeat", file));
    }
    let syntax = |name| {
        w.read(name, "functions.tsv")
            .lines()
            .map(|line| line.split('\t').take(4).collect::<Vec<_>>().join("\t"))
            .collect::<Vec<_>>()
    };
    let expected = syntax("default");
    assert_eq!(expected.len(), 274);
    for (name, options) in [
        ("small", ["--sample-max", "1"]),
        ("middle", ["--sample-max", "2"]),
        ("low", ["--fuel", "2"]),
    ] {
        w.generate(name, &options);
        assert_eq!(syntax(name), expected);
    }
    assert!(w
        .read("low", "functions.tsv")
        .contains("(rec 1 0 $0)\tfuel_exhausted\t\t1\n"));
    assert_eq!(w.read("low", "groups.tsv").lines().count(), 6);
    for (name, total) in [("default", 108), ("small", 69), ("middle", 108), ("low", 5)] {
        let summary = w.read(name, "summary.tsv");
        assert_eq!(summary.lines().count(), 13);
        let mut groups = 0;
        for (i, line) in summary.lines().skip(1).enumerate() {
            let row: Vec<usize> = line.split('\t').map(|x| x.parse().unwrap()).collect();
            assert_eq!(row.len(), 9);
            assert_eq!((row[0], row[1]), (i / 2 + 1, i % 2 + 1));
            assert_eq!(row[2] + row[3], row[4] + row[7] + row[8]);
            assert_eq!(row[4], row[5] + row[6]);
            groups += row[5];
        }
        assert_eq!(groups, total);
    }
}

#[test]
fn boundary_grids_and_empty_layers() {
    let w = Workspace::new("bounds");
    w.generate(
        "empty",
        &[
            "--max-cost",
            "1",
            "--max-arity",
            "4",
            "--sample-max",
            "15",
            "--max-nodes",
            "1",
        ],
    );
    assert_eq!(w.read("empty", "summary.tsv").lines().count(), 5);
    assert_eq!(w.read("empty", "functions.tsv").lines().count(), 1);
    w.generate(
        "single",
        &["--max-cost", "2", "--max-arity", "4", "--sample-max", "0"],
    );
    // At M=0 all projections give the same single output. Arity still separates them.
    assert_eq!(w.read("single", "groups.tsv").lines().count(), 5);
}
