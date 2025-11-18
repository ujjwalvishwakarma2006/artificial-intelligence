/// N-Queens Problem Solver
/// 
/// The N-Queens problem is to place N queens on an N×N chessboard 
/// such that no two queens attack each other.

use crate::config_utils::configuration;
use crate::plan_utils::planning;

/// State representation: Vec<usize> where index is row and value is column
/// For example, [1, 3, 0, 2] means:
/// - Queen in row 0 is at column 1
/// - Queen in row 1 is at column 3
/// - Queen in row 2 is at column 0
/// - Queen in row 3 is at column 2
type NQueensState = Vec<usize>;

const N: usize = 8; // 8-Queens problem

/// Generate initial state with queens placed randomly
fn initial_state() -> NQueensState {
    (0..N).collect() // Simple initial placement: [0,1,2,3,4,5,6,7]
}

/// Goal state: any state with no conflicts
fn goal_state() -> NQueensState {
    vec![1, 3, 5, 7, 2, 0, 6, 4] // One known solution for 8-queens
}

/// Move generator 1: Incremental placement (for constructive search)
/// Generates states by placing one more queen
fn move_gen_incremental(state: &NQueensState) -> Vec<NQueensState> {
    if state.len() >= N {
        return vec![]; // All queens placed
    }
    
    let mut children = Vec::new();
    let row = state.len();
    
    // Try placing queen in each column of the next row
    for col in 0..N {
        let mut new_state = state.clone();
        new_state.push(col);
        
        // Only add if placement doesn't create immediate conflicts
        if !has_conflicts_with_last(&new_state) {
            children.push(new_state);
        }
    }
    
    children
}

/// Move generator 2: Queen repositioning (for local search)
/// Generates states by moving one queen to a different column
fn move_gen_reposition(state: &NQueensState) -> Vec<NQueensState> {
    let mut children = Vec::new();
    
    for row in 0..state.len() {
        for new_col in 0..N {
            if new_col != state[row] {
                let mut new_state = state.clone();
                new_state[row] = new_col;
                children.push(new_state);
            }
        }
    }
    
    children
}

/// Check if the last placed queen conflicts with previous queens
fn has_conflicts_with_last(state: &NQueensState) -> bool {
    if state.len() <= 1 {
        return false;
    }
    
    let last_row = state.len() - 1;
    let last_col = state[last_row];
    
    for row in 0..last_row {
        let col = state[row];
        
        // Check column conflict
        if col == last_col {
            return true;
        }
        
        // Check diagonal conflicts
        let row_diff = last_row - row;
        let col_diff = if last_col > col { last_col - col } else { col - last_col };
        
        if row_diff == col_diff {
            return true;
        }
    }
    
    false
}

/// Heuristic 1: Count total number of attacking queen pairs
fn conflicts_heuristic(state: &NQueensState) -> i32 {
    let mut conflicts = 0;
    
    for i in 0..state.len() {
        for j in (i + 1)..state.len() {
            let row_diff = j - i;
            let col_diff = if state[j] > state[i] { 
                state[j] - state[i] 
            } else { 
                state[i] - state[j] 
            };
            
            // Same column or diagonal conflict
            if state[i] == state[j] || row_diff == col_diff {
                conflicts += 1;
            }
        }
    }
    
    conflicts
}

/// Heuristic 2: Weighted conflicts (conflicts in center matter more)
fn weighted_conflicts_heuristic(state: &NQueensState) -> i32 {
    let mut weighted_conflicts = 0;
    
    for i in 0..state.len() {
        for j in (i + 1)..state.len() {
            let row_diff = j - i;
            let col_diff = if state[j] > state[i] { 
                state[j] - state[i] 
            } else { 
                state[i] - state[j] 
            };
            
            if state[i] == state[j] || row_diff == col_diff {
                // Weight conflicts based on distance from center
                let center = N / 2;
                let i_weight = if state[i] > center { state[i] - center } else { center - state[i] };
                let j_weight = if state[j] > center { state[j] - center } else { center - state[j] };
                weighted_conflicts += (i_weight + j_weight + 1) as i32;
            }
        }
    }
    
    weighted_conflicts
}

/// Goal test: no conflicts between queens
fn goal_test(state: &NQueensState) -> bool {
    state.len() == N && conflicts_heuristic(state) == 0
}

/// Display the chess board
fn display_board(state: &NQueensState) {
    println!("N-Queens Solution:");
    for row in 0..N {
        for col in 0..N {
            if row < state.len() && state[row] == col {
                print!("Q ");
            } else {
                print!(". ");
            }
        }
        println!();
    }
    println!("Conflicts: {}", conflicts_heuristic(state));
}

/// Main solver function with unified interface
pub fn solve(method: &str, plan: bool) -> Result<String, String> {
    let start_state = vec![0, 2, 5, 7, 1, 3, 6, 4]; // A state with some conflicts
    
    let result = match (method, plan) {
        // Configuration methods (return final state only)
        ("hc", false) => {      // hill_climbing
            configuration::hill_climbing(&start_state, move_gen, goal_test, manhattan_distance, true, false)
                .map(|state| format!("Hill Climbing found solution:\n{:?}\nManhattan distance: {}", state, manhattan_distance(&state)))
        },
        ("vnd", false) => {     // variable_neighbourhood_descent
            configuration::variable_neighbourhood_descent(&start_state, vec![move_gen, move_gen_dense], goal_test, manhattan_distance, true, false)
                .map(|state| format!("VND found solution:\n{:?}\nManhattan distance: {}", state, manhattan_distance(&state)))
        },
        ("tbs", false) => {     // tabu_search
            configuration::tabu_search(&start_state, move_gen, goal_test, manhattan_distance, true, 100, false)
                .map(|state| format!("Tabu Search found solution:\n{:?}\nManhattan distance: {}", state, manhattan_distance(&state)))
        },
        // Random state generation is not there for iterative_hill_climbing
        // ("ihc", false) => {    // iterative_hill_climbing
        //     configuration::iterative_hill_climbing(&start_state, move_gen, goal_test, manhattan_distance, true, 1000, false)
        //         .map(|state| format!("Iterative Hill Climbing found solution:\n{:?}\nManhattan distance: {}", state, manhattan_distance(&state)))
        // },
        ("bms", false) => {     // beam_search
            configuration::beam_search(&start_state, move_gen, goal_test, manhattan_distance, false, 3, false)
                .map(|state| format!("Beam Search found solution:\n{:?}\nManhattan distance: {}", state, manhattan_distance(&state)))
        },
        
        // Planning methods (return solution path)
        ("bfs", true) => {      // best_first_search
            planning::best_first_search(&start_state, move_gen, goal_test, manhattan_distance, false)
                .map(|path| format!("Best-First Search found path with {} moves", path.len() - 1))
        },
        ("hc", true) => {       // hill_climbing
            planning::hill_climbing(&start_state, move_gen, goal_test, manhattan_distance, true, false)
                .map(|path| format!("Hill Climbing found path with {} moves", path.len() - 1))
        },
        
        _ => return Err(format!("Unsupported combination: method='{}', plan={}", method, plan))
    };
    
    match result {
        Some(solution) => Ok(solution),
        None => Err("No solution found".to_string())
    }
}

/// Demonstration function
pub fn demo() {
    println!("=== N-Queens Problem Demo ===");
    let test_state = vec![0, 2, 5, 7, 1, 3, 6, 4];
    display_board(&test_state);
    
    println!("\nAvailable methods:");
    println!("- solve(\"bfs\", false) - BFS for configuration");
    println!("- solve(\"hill_climbing\", false) - Hill Climbing");
    println!("- solve(\"tabu_search\", false) - Tabu Search");
    println!("- solve(\"bfs\", true) - BFS with full path");
    println!("- solve(\"best_first\", true) - Best-First Search with path");
}

#[cfg(test)]
mod tests {
    use super::*;
    
    #[test]
    fn test_goal_state() {
        let goal = goal_state();
        assert!(goal_test(&goal));
        assert_eq!(conflicts_heuristic(&goal), 0);
    }
    
    #[test]
    fn test_move_generation() {
        let state = vec![0, 2];
        let moves = move_gen_incremental(&state);
        assert!(!moves.is_empty());
    }
}
