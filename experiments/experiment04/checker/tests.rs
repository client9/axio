use super::*;
use crate::syntax::definitions;

const HEADER: &str = "function\tselected\tdefinition\n";
fn fixture() -> Vec<Definition> {
    definitions(&format!("{HEADER}0\tfalse\t(def 2 $1)\n1\ttrue\t(rec 2 $0 (s $2))\n2\ttrue\t(rec 2 $0 (f0 $2 $1))\n")).unwrap()
}
fn eq(lhs: &str, rhs: &str) -> Equation {
    let defs = fixture();
    Equation(
        parse(lhs, &defs, WIDTH).unwrap(),
        parse(rhs, &defs, WIDTH).unwrap(),
    )
}

#[test]
fn malformed_language() {
    for def in [
        "(def 0 0)",
        "(def 1 $1)",
        "(rec 1 $0 0)",
        "(rec 2 0 $3)",
        "(def 1 (f0 $0))",
        "(def 1 (f1 $0))",
    ] {
        assert!(definitions(&format!("{HEADER}0\ttrue\t{def}")).is_err());
    }
    for term in [
        "(f0 0)",
        "(f1 0 0 0)",
        "(s 0 0)",
        "$3",
        "(f3 0)",
        "0x",
        "$01",
    ] {
        assert!(parse(term, &fixture(), WIDTH).is_err());
    }
}

#[test]
fn definition_slots_and_simultaneous_substitution() {
    let defs = fixture();
    let mut book = Book::new(&defs);
    book.check(
        &eq("(f2 $0 (s $1))", "(f0 (f2 $0 $1) $1)"),
        None,
        "root\tunfold\t(f2 $0 (s $1))",
    )
    .unwrap();
    let proof = "root\tunfold\t(f0 $0 $1)\nroot\tsubst\t0\t$1\t$0\t0";
    let goal = eq("(f0 $1 $0)", "$0");
    book.check(&goal, None, proof).unwrap();
    assert!(book.check(&eq("(f0 $1 $1)", "$1"), None, proof).is_err());
}

#[test]
fn only_earlier_checked_theorems() {
    let defs = fixture();
    let mut book = Book::new(&defs);
    let goal = eq("$0", "(f1 $0 0)");
    let lemma = "root\tlemma\t0\trl\t$0\t0\t0";
    for bad in [
        lemma,
        "root\tsym\t0",
        "root\tsym\t1\nroot\trefl\t$0",
        "root\tunfold\t(f1 $0 $1)",
        "root\trefl\t$0\nroot\trefl\t0\nroot\ttrans\t0\t1",
    ] {
        assert!(book.check(&goal, None, bad).is_err());
    }
    assert!(book.theorems().is_empty());
    book.check(&eq("(f1 $0 0)", "$0"), None, "root\tunfold\t(f1 $0 0)")
        .unwrap();
    for bad in [
        "root\tlemma\t0\trl\t$0",
        "root\tlemma\t0\tlr\t$0\t0\t0",
        "root\tlemma\t1\trl\t$0\t0\t0",
    ] {
        assert!(book.check(&goal, None, bad).is_err());
    }
    assert_eq!(
        book.check(&goal, None, lemma).unwrap().dependencies,
        BTreeSet::from([0])
    );
}

#[test]
fn induction_and_corruptions() {
    let defs = fixture();
    let goal = eq("(f1 0 $0)", "$0");
    let proof = "base\tunfold\t(f1 0 0)
step\tunfold\t(f1 0 (s $3))
step\tih
step\tcong\t2\t0\t(s (f1 0 $3))
step\ttrans\t1\t3
root\tinduct\t0\t4";
    Book::new(&defs).check(&goal, Some(0), proof).unwrap();
    for bad in [
        proof.replace("step\tih", "base\tih"),
        proof.replace("cong\t2", "cong\t0"),
        proof.replace("2\t0", "2\t1"),
        proof.replace("$3", "$0"),
        proof.replace("0\t4", "0\t5"),
        proof.replace("0\t4", "0\t2"),
        proof.replace("root\tinduct\t0\t4", "root\tsym\t2"),
        proof.replace("step\tih", "step\tih\t(s $3)"),
        proof.replace("root\tinduct\t0\t4", ""),
    ] {
        assert!(Book::new(&defs).check(&goal, Some(0), &bad).is_err());
    }
    assert!(Book::new(&defs).check(&goal, Some(3), proof).is_err());
}

#[test]
fn cannot_assume_the_successor_case() {
    // The false goal holds at zero. Specializing the IH at S(k) would
    // prove the entire remaining obligation, even through symmetry twice.
    let defs = fixture();
    let goal = eq("$0", "0");
    let bad = "base\trefl\t0
step\tih
step\tsym\t1
step\tsym\t2
step\tsubst\t3\t$0\t$1\t$2\t(s $3)
root\tinduct\t0\t4";
    assert!(Book::new(&defs).check(&goal, Some(0), bad).is_err());
}

#[test]
fn step_parameters_are_rigid() {
    // At zero the equation x + 0 = x holds. Substitution for the fixed
    // parameter would let a hypothesis change even if $3 stays rigid.
    let defs = fixture();
    let goal = eq("(f1 $0 $1)", "$0");
    let bad = "base\tunfold\t(f1 $0 0)
step\tih
step\tsubst\t1\t(s $0)\t$1\t$2\t$3
root\tinduct\t0\t2";
    let err = Book::new(&defs).check(&goal, Some(1), bad).err().unwrap();
    assert!(err.to_string().contains("invalid instruction"));
}

#[test]
fn check_size_after_unfolding() {
    let defs = fixture();
    let nest = |n| format!("{}0{}", "(s ".repeat(n), ")".repeat(n));
    assert!(parse(&nest(31), &defs, WIDTH).is_ok());
    assert!(parse(&nest(32), &defs, WIDTH).is_err());
    // f2 duplicates the predecessor. Its input fits but its step exceeds 32.
    let proof = format!("root\tunfold\t(f2 0 {})", nest(16));
    let err = Book::new(&defs)
        .check(&eq("0", "0"), None, &proof)
        .err()
        .unwrap();
    assert!(err.to_string().contains("too large"));
}
