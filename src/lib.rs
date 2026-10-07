use itertools::Itertools;

/// An arithmetic operation applied to a pair of numbers in a solution step.
#[derive(Debug, Clone, Copy)]
pub enum Op {
    /// Addition, `a + b`.
    Add,
    /// Subtraction, `a - b`. Only used when the result is positive.
    Sub,
    /// Multiplication, `a * b`.
    Mul,
    /// Division, `a / b`. Only used when `b` divides `a` exactly.
    Div,
}

/// Finds every way to reach `target` by combining `numbers` with [`Op`]s,
/// following the NYT Digits rules.
///
/// Each solution is a list of `(a, op, b)` steps. A step takes two available
/// numbers and replaces them with the result, which later steps can use.
/// Subtraction must give a positive result and division must be exact.
/// A solution ends as soon as a step produces `target`, so it may not use
/// every number.
///
/// Solutions are appended to `solutions`. `stack` holds the steps of the path
/// being explored and is used as scratch space; pass an empty `Vec`, and it
/// will be empty again when `search` returns.
///
/// Solutions are not deduplicated: the same steps done in a different order
/// are reported separately.
///
/// # Examples
///
/// ```
/// use solve_digits::{Op, search};
///
/// let mut stack = Vec::new();
/// let mut solutions = Vec::new();
///
/// search(5, &[2, 3], &mut stack, &mut solutions);
///
/// assert_eq!(solutions.len(), 1);
/// assert!(matches!(solutions[0][..], [(2, Op::Add, 3)]));
/// ```
pub fn search(
    target: i32,
    numbers: &[i32],
    stack: &mut Vec<(i32, Op, i32)>,
    solutions: &mut Vec<Vec<(i32, Op, i32)>>,
) {
    let k = numbers.len();

    if k < 2 {
        return;
    }

    let combinations = (0..k).combinations(2).collect_vec();
    let permutations = (0..k).permutations(2).collect_vec();

    fn new_numbers_after_op(numbers: &[i32], i: usize, j: usize, n: i32) -> Vec<i32> {
        let mut new_numbers = numbers.to_vec();
        new_numbers[i] = n;
        new_numbers.remove(j);
        new_numbers
    }

    for p in combinations.iter() {
        let a = numbers[p[0]];
        let b = numbers[p[1]];
        let n = a + b;

        stack.push((a, Op::Add, b));

        if n == target {
            solutions.push(stack.clone());
        } else {
            let new_numbers = new_numbers_after_op(numbers, p[0], p[1], n);

            search(target, &new_numbers, stack, solutions);
        }

        stack.pop();
    }

    for p in permutations.iter() {
        let a = numbers[p[0]];
        let b = numbers[p[1]];
        let n = a - b;

        if n <= 0 {
            continue;
        }

        stack.push((a, Op::Sub, b));

        if n == target {
            solutions.push(stack.clone());
        } else {
            let new_numbers = new_numbers_after_op(numbers, p[0], p[1], n);

            search(target, &new_numbers, stack, solutions);
        }

        stack.pop();
    }

    for p in combinations.iter() {
        let a = numbers[p[0]];
        let b = numbers[p[1]];
        let n = a * b;

        stack.push((a, Op::Mul, b));

        if n == target {
            solutions.push(stack.clone());
        } else {
            let new_numbers = new_numbers_after_op(numbers, p[0], p[1], n);

            search(target, &new_numbers, stack, solutions);
        }

        stack.pop();
    }

    for p in permutations.iter() {
        let a = numbers[p[0]];
        let b = numbers[p[1]];

        if a % b != 0 {
            continue;
        }

        let n = a / b;

        stack.push((a, Op::Div, b));

        if n == target {
            solutions.push(stack.clone());
        } else {
            let new_numbers = new_numbers_after_op(numbers, p[0], p[1], n);

            search(target, &new_numbers, stack, solutions);
        }

        stack.pop();
    }
}
