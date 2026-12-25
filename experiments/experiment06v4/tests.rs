use super::*;

const SMALL: &str = "function\tselected\tdefinition
0\ttrue\t(rec 2 $0 (s $2))
1\ttrue\t(def 2 $0)
2\ttrue\t(rec 2 0 (f0 $2 $0))
";

fn tiny() -> (Plan, Settings) {
    let plan = Plan {
        term_size: 4,
        ..Plan::load().unwrap()
    };
    let settings = Settings {
        shared: 200_000,
        measured: 25,
        max_measured: 3_200,
        median_taken: 15,
        quota: 3,
        learned: (20, 3),
        random: (30, 4),
        frequent: (40, 2),
        exceed: 4,
        largest: 20,
        matched: (0, 100),
        windows: [10, 20],
        overlap: 100,
        min_taken: 5,
        supply: 1,
        ..Settings::load().unwrap()
    };
    (plan, settings)
}

struct Case(PathBuf);

impl Case {
    fn new(name: &str) -> Self {
        let root = std::env::temp_dir().join(format!("axio-06v4-{name}-{}", std::process::id()));
        fs::create_dir(&root).unwrap();
        Self(root)
    }
    fn go(&self, name: &str, s: &Settings, replay: bool) -> Result<(Verdict, Vec<Run>)> {
        let path = self.0.join(name);
        if !replay {
            fs::create_dir(&path)?;
        }
        let library = Library::new(vec![
            ("(?0 $0 (s $1)) = (?0 (s $0) $1)".into(), 2),
            ("(s (?0 $0 $1)) = (s (?0 $1 $0))".into(), 1),
        ])?;
        compare(
            "test",
            SMALL,
            &library,
            &tiny().0,
            s,
            &Output { path, replay },
        )
    }
    fn read(&self, name: &str) -> String {
        fs::read_to_string(self.0.join(name)).unwrap()
    }
}

impl Drop for Case {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}

fn dirs(path: &Path) -> Vec<String> {
    let mut names: Vec<_> = fs::read_dir(path)
        .unwrap()
        .map(|e| e.unwrap())
        .filter(|e| e.path().is_dir())
        .map(|e| e.file_name().into_string().unwrap())
        .collect();
    names.sort();
    names
}

#[test]
fn random_arms_alone_set_the_budget() {
    let case = Case::new("budget");
    let (_, s) = tiny();
    let (verdict, runs) = case.go("a", &s, false).unwrap();
    assert!(!matches!(
        verdict,
        Verdict::Uninformative | Verdict::Inconclusive
    ));
    assert_eq!(runs.len(), 10);
    let table = case.read("a/budget.tsv");
    let rows: Vec<Vec<&str>> = table
        .lines()
        .skip(1)
        .map(|l| l.split('\t').collect())
        .collect();
    assert!(rows.len() > 1, "the test must double at least once");
    for (k, r) in rows.iter().enumerate() {
        assert_eq!(r[0].parse::<usize>().unwrap(), s.measured << k);
        let enough = r[2].parse::<usize>().unwrap() >= 2 * s.median_taken;
        assert_eq!(r[5] == "true", enough);
        assert_eq!(enough, k == rows.len() - 1);
        // Rejected rounds hold random arms and nothing else.
        let names = dirs(&case.0.join(format!("a/budget-{}", r[0])));
        assert_eq!(names.len(), if enough { 10 } else { 4 });
        assert!(enough || names.iter().all(|n| n.starts_with("random")));
    }
    let budget: usize = rows.last().unwrap()[0].parse().unwrap();
    assert!(runs.iter().all(|r| r.spent() == budget));

    let rejected: usize = rows[..rows.len() - 1]
        .iter()
        .map(|r| 4 * r[0].parse::<usize>().unwrap())
        .sum();
    let cost = format!("rejected_budget_rounds\t{rejected}\n");
    assert!(case.read("a/accounting.tsv").contains(&cost));

    // Starting at the accepted budget gives the same evidence.
    let direct = Settings {
        measured: budget,
        ..s.clone()
    };
    case.go("b", &direct, false).unwrap();
    for name in ["summary.tsv", "decision.tsv", "groups.tsv", "theorems.tsv"] {
        assert_eq!(
            case.read(&format!("a/{name}")),
            case.read(&format!("b/{name}"))
        );
    }

    case.go("a", &s, true).unwrap();
    for name in ["budget.tsv", "shared/certificates.txt", "accounting.tsv"] {
        let path = case.0.join("a").join(name);
        let text = fs::read_to_string(&path).unwrap();
        let end = text.trim_end().rfind('\n').unwrap();
        fs::write(&path, &text[..end + 1]).unwrap();
        assert!(case.go("a", &s, true).is_err(), "{name}");
        fs::write(&path, text).unwrap();
    }
}

#[test]
fn both_safety_limits_end_without_a_comparison() {
    let case = Case::new("limits");
    let (_, s) = tiny();
    let capped = Settings {
        max_measured: 50,
        median_taken: 1_000,
        ..s.clone()
    };
    let (verdict, _) = case.go("cap", &capped, false).unwrap();
    assert_eq!(verdict, Verdict::Inconclusive);
    assert_eq!(
        dirs(&case.0.join("cap")),
        ["budget-25", "budget-50", "shared"]
    );
    for round in ["budget-25", "budget-50"] {
        let names = dirs(&case.0.join("cap").join(round));
        assert!(names.iter().all(|n| n.starts_with("random")));
    }
    case.go("cap", &capped, true).unwrap();
    let short = Settings { shared: 10, ..s };
    let (verdict, _) = case.go("short", &short, false).unwrap();
    assert_eq!(verdict, Verdict::Inconclusive);
    assert_eq!(dirs(&case.0.join("short")), ["shared"]);
}

#[test]
fn learned_arms_need_a_supply_of_matched_shapes() {
    let split = Split {
        shared: vec![],
        largest: (0..12).collect(),
        shapes: [(0, 0..5), (4, 5..7), (9, 7..12)]
            .into_iter()
            .enumerate()
            .map(|(stratum, (score, members))| shapes::Shape {
                stratum,
                score,
                members: members.collect(),
            })
            .collect(),
    };
    assert_eq!(supply(&split, 3), 5); // two of one shape and three of another
    assert_eq!(supply(&split, 100), 7);
    let order = shapes::passes(&split.shapes, &[2, 1, 0], 3);
    assert!(order[..5].iter().all(|&i| i >= 5) && order[5] < 5);

    let case = Case::new("supply");
    let (_, s) = tiny();
    let (_, runs) = case.go("enough", &s, false).unwrap();
    let table = case.read("enough/supply.tsv");
    assert_eq!(table.lines().count(), 4);
    for (line, r) in table
        .lines()
        .skip(1)
        .zip(runs.iter().filter(|r| r.name.starts_with("learned")))
    {
        let f: Vec<_> = line.split('\t').collect();
        let n: usize = f[1].parse().unwrap();
        assert_eq!(f[0], r.name);
        assert_eq!(f[2], r.events.len().min(n).to_string());
        assert_eq!(f[3] == "-", r.events.len() < n);
    }
    // One more than the pool offers ends the suite before any proof search.
    let n: usize = table
        .lines()
        .nth(1)
        .unwrap()
        .split('\t')
        .nth(1)
        .unwrap()
        .parse()
        .unwrap();
    let exact = Settings {
        supply: n,
        ..s.clone()
    };
    assert_ne!(
        case.go("exact", &exact, false).unwrap().0,
        Verdict::Uninformative
    );
    let scarce = Settings { supply: n + 1, ..s };
    assert_eq!(
        case.go("scarce", &scarce, false).unwrap().0,
        Verdict::Uninformative
    );
    assert!(dirs(&case.0.join("scarce")).is_empty());
    let checks = case.read("scarce/checks.tsv");
    let failed: Vec<_> = checks.lines().filter(|l| l.ends_with("false")).collect();
    assert!(failed.len() == 1 && failed[0].starts_with("matched_first_pass\t"));
}
