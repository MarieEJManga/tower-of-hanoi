// ============================================
// ALGORITHM 1: SLOW (Standard Recursive)
// Time Complexity: O(2^n)
// Space Complexity: O(n) - uses call stack
// ============================================
pub fn solve_slow(n: u32, from: u32, to: u32, aux: u32, moves: &mut Vec<(u32, u32)>) {
    if n == 1 {
        moves.push((from, to));
    } else {
        solve_slow(n - 1, from, aux, to, moves);
        moves.push((from, to));
        solve_slow(n - 1, aux, to, from, moves);
    }
}

// ============================================
// ALGORITHM 2: FAST (Different Recursive Approach)
// Calculates auxiliary peg mathematically instead of passing as parameter
// Time Complexity: O(2^n)
// Space Complexity: O(n)
// ============================================
pub fn solve_fast(n: u32) -> Vec<(u32, u32)> {
    let mut moves = Vec::new();
    solve_fast_helper(n, 1, 3, &mut moves);
    moves
}

fn solve_fast_helper(n: u32, from: u32, to: u32, moves: &mut Vec<(u32, u32)>) {
    if n == 1 {
        moves.push((from, to));
        return;
    }
    
    // Calculate auxiliary peg (1+2+3=6, so 6 - from - to gives the third peg)
    let aux = 6 - from - to;
    
    solve_fast_helper(n - 1, from, aux, moves);
    moves.push((from, to));
    solve_fast_helper(n - 1, aux, to, moves);
}

// ============================================
// HELPER: Count moves without storing them
// ============================================
pub fn count_moves(n: u32) -> u32 {
    (1 << n) - 1  // 2^n - 1
}

// ============================================
// TESTS - All should pass
// ============================================
#[cfg(test)]
mod tests {
    use super::*;
    
    #[test]
    fn test_slow_n1() {
        let mut moves = Vec::new();
        solve_slow(1, 1, 3, 2, &mut moves);
        assert_eq!(moves, vec![(1, 3)]);
    }
    
    #[test]
    fn test_slow_n2() {
        let mut moves = Vec::new();
        solve_slow(2, 1, 3, 2, &mut moves);
        assert_eq!(moves, vec![(1, 2), (1, 3), (2, 3)]);
    }
    
    #[test]
    fn test_fast_n1() {
        let moves = solve_fast(1);
        assert_eq!(moves, vec![(1, 3)]);
    }
    
    #[test]
    fn test_fast_n2() {
        let moves = solve_fast(2);
        assert_eq!(moves, vec![(1, 2), (1, 3), (2, 3)]);
    }
    
    #[test]
    fn test_fast_n3() {
        let moves = solve_fast(3);
        let expected = vec![(1, 3), (1, 2), (3, 2), (1, 3), (2, 1), (2, 3), (1, 3)];
        assert_eq!(moves, expected);
    }
    
    #[test]
    fn test_both_algorithms_match_n1() {
        let mut slow_moves = Vec::new();
        solve_slow(1, 1, 3, 2, &mut slow_moves);
        let fast_moves = solve_fast(1);
        assert_eq!(slow_moves, fast_moves);
    }
    
    #[test]
    fn test_both_algorithms_match_n2() {
        let mut slow_moves = Vec::new();
        solve_slow(2, 1, 3, 2, &mut slow_moves);
        let fast_moves = solve_fast(2);
        assert_eq!(slow_moves, fast_moves);
    }
    
    #[test]
    fn test_both_algorithms_match_n3() {
        let mut slow_moves = Vec::new();
        solve_slow(3, 1, 3, 2, &mut slow_moves);
        let fast_moves = solve_fast(3);
        assert_eq!(slow_moves, fast_moves);
    }
    
    #[test]
    fn test_both_algorithms_match_n4() {
        let mut slow_moves = Vec::new();
        solve_slow(4, 1, 3, 2, &mut slow_moves);
        let fast_moves = solve_fast(4);
        assert_eq!(slow_moves, fast_moves);
    }
    
    #[test]
    fn test_both_algorithms_match_n5() {
        let mut slow_moves = Vec::new();
        solve_slow(5, 1, 3, 2, &mut slow_moves);
        let fast_moves = solve_fast(5);
        assert_eq!(slow_moves, fast_moves);
    }
    
    #[test]
    fn test_count_moves() {
        assert_eq!(count_moves(3), 7);
        assert_eq!(count_moves(4), 15);
        assert_eq!(count_moves(5), 31);
    }
}