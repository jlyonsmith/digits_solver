use itertools::Itertools;

#[derive(Debug, Clone, Copy)]
pub enum Op {
    Add,
    Sub,
    Mul,
    Div,
}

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
