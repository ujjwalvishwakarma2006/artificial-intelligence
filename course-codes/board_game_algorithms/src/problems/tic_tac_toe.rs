use crate::plan_utils::planning::minimax;
use crate::plan_utils::planning::k_ply_minimax;
use crate::plan_utils::planning::alpha_beta;

/// Prints the Tic-Tac-Toe board to the console.
/// 
/// Displays the board in a grid format with separators.
/// 
/// # Arguments
/// * `board` - A reference to the 2D vector representing the board.
fn print_board(board: &Vec<Vec<char>>) {
    let n = board.len();
    let line = "\t---+---+---";
    for i in 0..n {
        print!("\t");
        for j in 0..n {
            print!(" {} ", board[i][j]);
            if j < n - 1 {
                print!("|");
            }
        }
        println!();
        if i < n - 1 {
            println!("{}", line);
        }
    }
}

/// Checks if there is a winner on the board.
/// 
/// Scans rows, columns, and diagonals for a sequence of identical non-empty characters.
/// 
/// # Returns
/// * `Some(char)` - The winning character ('X' or 'O').
/// * `None` - If there is no winner yet.
fn get_winner(board: &Vec<Vec<char>>) -> Option<char> {
    let n = board.len();

    // Check rows and columns
    for i in 0..n {
        // Check row i
        if board[i][0] != ' ' {
            let mut row_win = true;
            for j in 1..n {
                if board[i][j] != board[i][0] {
                    row_win = false;
                    break;
                }
            }
            if row_win { return Some(board[i][0]); }
        }

        // Check col i
        if board[0][i] != ' ' {
            let mut col_win = true;
            for j in 1..n {
                if board[j][i] != board[0][i] {
                    col_win = false;
                    break;
                }
            }
            if col_win { return Some(board[0][i]); }
        }
    }

    // Check diagonals
    if board[0][0] != ' ' {
        let mut diag1_win = true;
        for i in 1..n {
            if board[i][i] != board[0][0] {
                diag1_win = false;
                break;
            }
        }
        if diag1_win { return Some(board[0][0]); }
    }

    if board[0][n - 1] != ' ' {
        let mut diag2_win = true;
        for i in 1..n {
            if board[i][n - 1 - i] != board[0][n - 1] {
                diag2_win = false;
                break;
            }
        }
        if diag2_win { return Some(board[0][n - 1]); }
    }

    None
}

/// Determines if the current board state is terminal.
/// 
/// A state is terminal if there is a winner.
/// Note: This function returns false for a draw (full board with no winner),
/// but `move_gen` handles that case by returning an empty list of children.
fn is_terminal(board: &Vec<Vec<char>>) -> bool {
    get_winner(board).is_some()
}

/// Generates all possible next moves from the current board state.
/// 
/// If the game is already won, returns an empty list.
/// Otherwise, it finds all empty cells (' ') and places the current player's symbol there.
/// 
/// # Arguments
/// * `board` - The current board state.
/// * `player` - `true` for 'X' (Max), `false` for 'O' (Min).
fn move_gen(board: &Vec<Vec<char>>, player: bool) -> Vec<Vec<Vec<char>>> {
    if is_terminal(board) {
        return Vec::new();
    }
    let n = board.len();
    let mut children = Vec::new();
    let symbol = if player { 'X' } else { 'O' };
    for i in 0..n {
        for j in 0..n {
            if board[i][j] == ' ' {
                let mut new_board = board.clone();
                new_board[i][j] = symbol;
                children.push(new_board);
            }
        }
    }
    children
}

/// Heuristic evaluation function for the board.
/// 
/// 1. **Terminal Check**: Returns +1000 if 'X' wins, -1000 if 'O' wins.
/// 2. **Heuristic**: If no winner, calculates score based on "open lines".
///    - Counts rows/cols/diagonals where 'X' exists but 'O' doesn't (potential win for X).
///    - Counts rows/cols/diagonals where 'O' exists but 'X' doesn't (potential win for O).
///    - Returns (Max Potential Lines - Min Potential Lines).
fn evaluate(board: &Vec<Vec<char>>) -> i32 {
    // Check for a winner first
    if let Some(winner) = get_winner(board) {
        return if winner == 'X' { 1000 } else { -1000 };
    }

    // This function evaluates the board state based on the number of possible winning lines for 'X' and 'O'.
    let n = board.len();
    let mut max_win = vec![false; 2 * n + 2]; // Rows, Columns, Diagonals
    let mut min_win = vec![false; 2 * n + 2]; // Rows, Columns, Diagonals

    // Assuming max is 'X' and min is 'O'
    for i in 0..n {
        for j in 0..n {
            if board[i][j] == 'X' {
                max_win[i] = true; // Row
                max_win[n + j] = true; // Column
                if i == j {
                    max_win[2 * n] = true; // Main diagonal
                }
                if i + j == n - 1 {
                    max_win[2 * n + 1] = true; // Anti diagonal
                }
            } else if board[i][j] == 'O' {
                min_win[i] = true; // Row
                min_win[n + j] = true; // Column
                if i == j {
                    min_win[2 * n] = true; // Main diagonal
                }
                if i + j == n - 1 {
                    min_win[2 * n + 1] = true; // Anti diagonal
                }
            }
        }
    }

    let mut max_count = 0;
    let mut min_count = 0;

    for i in 0..(2 * n + 2) {
        if max_win[i] && !min_win[i] {
            max_count += 1;
        }
        if min_win[i] && !max_win[i] {
            min_count += 1;
        }
    }

    max_count - min_count
}

use std::time::Instant;

/// Runs a benchmark comparing Minimax and Alpha-Beta Pruning on an empty Tic-Tac-Toe board.
pub fn demo() {
    let initial_board = vec![
        vec![' ', ' ', ' '],
        vec![' ', ' ', ' '],
        vec![' ', ' ', ' '],
    ];

    println!("--- Benchmarking Minimax vs Alpha-Beta ---");
    println!("Player 'X' (Max) starting on empty board.");

    // Benchmark Minimax
    let start = Instant::now();
    let result_mm = minimax(initial_board.clone(), true, &move_gen, &evaluate, false, &print_board);
    let duration_mm = start.elapsed();
    println!("Minimax: Score = {}, Time = {:?}", result_mm.score, duration_mm);

    // Benchmark Alpha-Beta
    let start = Instant::now();
    let result_ab = alpha_beta(initial_board.clone(), true, i32::MIN, i32::MAX, &move_gen, &evaluate, false, &print_board);
    let duration_ab = start.elapsed();
    println!("Alpha-Beta: Score = {}, Time = {:?}", result_ab.score, duration_ab);

    if duration_ab < duration_mm {
        println!("Alpha-Beta was {:.2}x faster!", duration_mm.as_secs_f64() / duration_ab.as_secs_f64());
    } else {
        println!("Alpha-Beta was not faster. (This is unexpected for empty board)");
    }

    if let Some(best_move) = result_ab.best_move {
        println!("Best move (Alpha-Beta):");
        print_board(&best_move);
    }
}

pub fn demo_k_ply() {
    let initial_board = vec![
        vec![' ', ' ', ' '],
        vec![' ', ' ', ' '],
        vec![' ', ' ', ' '],
    ];

    println!("--- Benchmarking K-Ply vs Alpha-Beta ---");
    println!("Player 'X' (Max) starting on empty board.");

    // Benchmark K-Ply
    let start = Instant::now();
    let result_kp = k_ply_minimax(initial_board.clone(), true, 7, &move_gen, &evaluate, false, &print_board);
    let duration_kp = start.elapsed();
    println!("K-Ply: Score = {}, Time = {:?}", result_kp.score, duration_kp);

    // Benchmark Alpha-Beta
    let start = Instant::now();
    let result_ab = alpha_beta(initial_board.clone(), true, i32::MIN, i32::MAX, &move_gen, &evaluate, false, &print_board);
    let duration_ab = start.elapsed();
    println!("Alpha-Beta: Score = {}, Time = {:?}", result_ab.score, duration_ab);

    if duration_ab < duration_kp {
        println!("Alpha-Beta was {:.2}x faster!", duration_kp.as_secs_f64() / duration_ab.as_secs_f64());
    } else {
        println!("Alpha-Beta was not faster. (This is unexpected for empty board)");
    }

    if let Some(best_move) = result_kp.best_move {
        println!("Best move (K-Ply):");
        print_board(&best_move);
    }
    if let Some(best_move) = result_ab.best_move {
        println!("Best move (Alpha-Beta):");
        print_board(&best_move);
    }
}