use anyhow::bail;
use clap::Parser;
use solve_digits::{Op, search};

#[derive(Parser, Debug)]
#[command(author, version, about, long_about = None)]
struct Args {
    /// Target value
    target_num: i32,

    /// Array of 6 integers
    #[arg(num_args = 6)]
    numbers: Vec<i32>,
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
