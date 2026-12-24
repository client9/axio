use super::*;
use input::Goal;
use syntax::{definitions, parse, Equation, WIDTH};

fn fixture() -> Input {
    // Main challenges.tsv, first refutation (terms 0, 93) at [2,0,0].
    // Renumber its dependency closure f39,f324 to f0,f1.
    let vocabulary = "function\tselected\tdefinition\n0\ttrue\t(rec 2 $0 (s $2))\n1\ttrue\t(rec 2 $0 (f0 $1 $2))\n".to_string();
    let defs = definitions(&vocabulary).unwrap();
    let t = |x| parse(x, &defs, WIDTH).unwrap();
    let mut goals = vec![];
    for (candidate, (lhs, rhs)) in [
        ("0", "(f1 0 $0)"),
        ("$0", "(f0 0 $0)"),
        ("(f0 0 $0)", "(f0 $0 0)"),
    ]
    .into_iter()
    .enumerate()
    {
        goals.push(Goal {
            candidate,
            equation: Equation(t(lhs), t(rhs)),
            row: format!("{candidate}\t0\t1\t{lhs}\t{rhs}"),
        });
    }
    Input {
        source: "fixture".into(),
        defs,
        goals,
        vocabulary,
        queue: String::new(),
    }
}

#[test]
fn negative_control_and_budget() {
    let input = fixture();
    for arm in ARMS {
        let mut budget = PER_GOAL;
        assert!(
            search::search(&input.defs, &input.goals[0].equation, arm, &[], &mut budget).is_none()
        );
        assert!(budget < PER_GOAL);
        let mut one = 1;
        assert!(
            search::search(&input.defs, &input.goals[1].equation, arm, &[], &mut one).is_none()
        );
        assert_eq!(one, 0);
    }
}

#[test]
fn replay_detects_tampering() {
    let input = fixture();
    let dir = std::env::temp_dir().join(format!("axio-{}-proof", std::process::id()));
    let run = |replay| run_arm(&dir, &input, Arm::Reuse, replay);
    assert_eq!(run(false).unwrap(), run(true).unwrap());
    assert!(run(false).is_err());
    let path = dir.join("certificates.txt");
    let text = fs::read_to_string(&path).unwrap();
    for bad in [
        text.replace("fixture", "wrong-source"),
        text.replace("lemma\t0", "lemma\t1"),
        text.replace("step\tih", "step\tih\t(s $3)"),
        text.split_once("\n\n").unwrap().0.to_owned(),
    ] {
        assert_ne!(bad, text);
        fs::write(&path, bad).unwrap();
        assert!(run(true).is_err());
    }
    fs::write(&path, text).unwrap();
    fs::write(dir.join("dependencies.tsv"), "theorem\tuses\n1\t2\n").unwrap();
    assert!(run(true).is_err());
    fs::remove_dir_all(dir).unwrap();
}
