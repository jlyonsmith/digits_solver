use anyhow::bail;
use clap::Parser;
use itertools::Itertools;

#[derive(Parser, Debug)]
#[command(author, version, about, long_about = None)]
struct Args {
    /// Target value
    target_num: i32,

    /// Array of 6 integers
    #[arg(num_args = 6)]
    numbers: Vec<i32>,
}

#[derive(Debug, Clone, Copy)]
enum Op {
    Add,
    Sub,
    Mul,
    Div,
}

fn main() -> anyhow::Result<()> {
    let args = Args::parse();

    println!("Target number: {}", args.target_num);
    println!("Numbers: {:?}", args.numbers);

    if args.numbers.contains(&0) {
        bail!("Numbers cannot contain zero");
    }

    let mut stack: Vec<(i32, Op, i32)> = Vec::new();
    let mut solutions: Vec<Vec<(i32, Op, i32)>> = Vec::new();

    search(args.target_num, &args.numbers, &mut stack, &mut solutions);

    if solutions.is_empty() {
        println!("No solutions found!");
    } else {
        println!("Solutions found: {}", solutions.len());
        for (i, stack) in solutions.iter().enumerate() {
            println!("Solution {}:", i + 1);

            for (a, op, b) in stack {
                let op_str = match op {
                    Op::Add => "+",
                    Op::Sub => "-",
                    Op::Mul => "*",
                    Op::Div => "/",
                };
                println!(
                    "{} {} {} = {}",
                    a,
                    op_str,
                    b,
                    match op {
                        Op::Add => a + b,
                        Op::Sub => a - b,
                        Op::Mul => a * b,
                        Op::Div => a / b,
                    }
                );
            }
        }
    }

    Ok(())
}

fn search(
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
