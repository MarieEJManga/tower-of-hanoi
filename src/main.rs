use std::io;

fn solve_slow(n: u32, from: u32, to: u32, aux: u32, moves: &mut Vec<(u32, u32)>) {
    if n == 1 {
        moves.push((from, to));
    } else {
        solve_slow(n - 1, from, aux, to, moves);
        moves.push((from, to));
        solve_slow(n - 1, aux, to, from, moves);
    }
}

fn main() {
    let mut input = String::new();
    io::stdin().read_line(&mut input).expect("Failed to read line");
    let n: u32 = input.trim().parse().expect("Please enter a valid number");
    
    let mut moves = Vec::new();
    solve_slow(n, 1, 3, 2, &mut moves);
    
    println!("{}", moves.len());
    for (from, to) in moves {
        println!("{} {}", from, to);
    }
}