# NYT Digits Puzzle Solution Finder

In a moment of frustration at not being able to solve the [NYT Digits](https://nytdigits.org) puzzle one day I wrote a program to find all the solutions.  I was immediately humbled by how many solutions exist for most of the puzzles.

My solution involves a depth first search of all the possible equations, truncated when an expression equals the answer or length of the remaining numbers is less than 2.

Example:

```bash
cargo run --features cli -- 431 2 7 8 12 13 21
Solution 1:
2 + 13 = 15
15 + 21 = 36
8 - 7 = 1
36 * 12 = 432
432 - 1 = 431
Solution 2:
2 + 13 = 15
15 + 21 = 36
36 * 12 = 432
432 + 7 = 439
439 - 8 = 431
#
# ... and so on until ...
#
Solution 137:
7 * 12 = 84
84 - 2 = 82
13 - 8 = 5
82 * 5 = 410
410 + 21 = 431
Solution 138:
7 * 12 = 84
13 - 8 = 5
84 - 2 = 82
82 * 5 = 410
410 + 21 = 431
```
