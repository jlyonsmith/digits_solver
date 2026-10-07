use solve_digits::{Op, search};

type Step = (i32, Op, i32);

fn solve(target: i32, numbers: &[i32]) -> Vec<Vec<Step>> {
    let mut stack = Vec::new();
    let mut solutions = Vec::new();

    search(target, numbers, &mut stack, &mut solutions);
    assert!(stack.is_empty(), "stack should be empty after search");

    solutions
}

fn apply(a: i32, op: Op, b: i32) -> i32 {
    match op {
        Op::Add => a + b,
        Op::Sub => a - b,
        Op::Mul => a * b,
        Op::Div => a / b,
    }
}

fn take(pool: &mut Vec<i32>, n: i32) {
    let i = pool
        .iter()
        .position(|&x| x == n)
        .unwrap_or_else(|| panic!("{n} is not available in {pool:?}"));
    pool.remove(i);
}

/// Replays a solution against the starting numbers, checking that each step
/// only uses available numbers, obeys the Digits rules, and that only the
/// final step reaches the target.
fn assert_valid(target: i32, numbers: &[i32], solution: &[Step]) {
    assert!(!solution.is_empty());

    let mut pool = numbers.to_vec();

    for (i, &(a, op, b)) in solution.iter().enumerate() {
        take(&mut pool, a);
        take(&mut pool, b);

        if let Op::Div = op {
            assert_eq!(a % b, 0, "inexact division {a} / {b}");
        }

        let n = apply(a, op, b);
        assert!(n > 0, "non-positive result {a} {op:?} {b} = {n}");

        if i + 1 == solution.len() {
            assert_eq!(n, target);
        } else {
            assert_ne!(n, target, "target reached before the last step");
        }

        pool.push(n);
    }
}

#[test]
fn finds_single_addition() {
    let solutions = solve(5, &[2, 3]);

    assert_eq!(solutions.len(), 1);
    assert!(matches!(solutions[0][..], [(2, Op::Add, 3)]));
}

#[test]
fn finds_subtraction_in_correct_order() {
    let solutions = solve(4, &[3, 7]);

    assert_eq!(solutions.len(), 1);
    assert!(matches!(solutions[0][..], [(7, Op::Sub, 3)]));
}

#[test]
fn finds_exact_division() {
    let solutions = solve(4, &[3, 12]);

    assert_eq!(solutions.len(), 1);
    assert!(matches!(solutions[0][..], [(12, Op::Div, 3)]));
}

#[test]
fn skips_non_positive_subtraction() {
    // 3 - 3 = 0 must never be produced.
    assert!(solve(0, &[3, 3]).is_empty());
}

#[test]
fn skips_inexact_division() {
    // 7 / 2 would truncate to 3.
    assert!(solve(3, &[7, 2]).is_empty());
}

#[test]
fn needs_at_least_two_numbers() {
    assert!(solve(5, &[5]).is_empty());
    assert!(solve(5, &[]).is_empty());
}

#[test]
fn reports_no_solution() {
    assert!(solve(100, &[1, 2]).is_empty());
}

#[test]
fn stops_when_target_reached() {
    // 2 + 3 hits the target, so that branch must not continue with the 10.
    let solutions = solve(5, &[2, 3, 10]);

    assert!(solutions.iter().any(|s| matches!(s[..], [(2, Op::Add, 3)])));
    for solution in &solutions {
        assert_valid(5, &[2, 3, 10], solution);
    }
}

#[test]
fn can_use_all_numbers() {
    let solutions = solve(25, &[2, 3, 5]);

    assert!(
        solutions
            .iter()
            .any(|s| matches!(s[..], [(2, Op::Add, 3), (5, Op::Mul, 5)]))
    );
}

#[test]
fn readme_example() {
    let numbers = [2, 7, 8, 12, 13, 21];
    let solutions = solve(431, &numbers);

    assert_eq!(solutions.len(), 138);
    for solution in &solutions {
        assert_valid(431, &numbers, solution);
    }
}
