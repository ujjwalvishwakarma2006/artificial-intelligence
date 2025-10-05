#![allow(dead_code)]
/// Enhanced N-Puzzle Problem Solver
/// 
/// The N-puzzle consists of an NxN grid with N²-1 numbered tiles and one empty space.
/// The goal is to arrange the tiles in order with the empty space in the bottom-right.

// use crate::config_utils::configuration;
use crate::plan_utils::planning;

type Board = Vec<Vec<u8>>;

static GOAL_STATE_3X3: [[u8; 3]; 3] = [
    [1, 2, 3],
    [4, 5, 6],
    [7, 8, 0]
];

// static GOAL_STATE_4X4: [[u8; 4]; 4] = [
//     [1, 2, 3, 4],
//     [5, 6, 7, 8],
//     [9, 10, 11, 12],
//     [13, 14, 15, 0]
// ];

/// Sparse move generator for N-puzzle
/// Generate children states of the N-puzzle by moving the empty tile (0).

fn move_gen(state: &Board) -> Vec<Board> {
    let mut children = Vec::new();
    let directions = [(0, 1), (1, 0), (0, -1), (-1, 0)];
    let n = state.len();

    // Find the position of the empty tile (0)
    let (zero_row, zero_col) = state
        .iter()
        .enumerate()
        .flat_map(|(i, row)| row.iter().enumerate().map(move |(j, &val)| (i, j, val)))
        .find(|&(_, _, val)| val == 0)
        .map(|(i, j, _)| (i as isize, j as isize))
        .unwrap();

    // Generate new states by swapping the empty tile
    for &(dr, dc) in &directions {
        let new_row = zero_row + dr;
        let new_col = zero_col + dc;
        if new_row >= 0 && new_row < n as isize && new_col >= 0 && new_col < n as isize {
            // .clone() is only needed for types that do not implement Copy.
            // For Vec<Vec<u8>>, we need to clone since it doesn't implement Copy.
            let mut new_state = state.clone();
            new_state[zero_row as usize][zero_col as usize] =
                new_state[new_row as usize][new_col as usize];
            new_state[new_row as usize][new_col as usize] = 0;
            children.push(new_state);
        }
    }

    children
}

/// Denser move generator for VND
/// Generates children states by moving any tile into the empty space.

fn move_gen_dense(state: &Board) -> Vec<Board> {
    let mut children = Vec::new();
    let n = state.len();
    
    // Find the position of the empty tile (0)
    let (zero_row, zero_col) = state
        .iter()
        .enumerate()
        .flat_map(|(i, row)| row.iter().enumerate().map(move |(j, &val)| (i, j, val)))
        .find(|&(_, _, val)| val == 0)
        .map(|(i, j, _)| (i, j))
        .unwrap();
        
    // Generate moves by swapping adjacent tiles with the empty space
    // and also non-adjacent tiles (for a denser neighborhood)
    for i in 0..n {
        for j in 0..n {
            if i != zero_row || j != zero_col {
                // .clone() is only needed for types that do not implement Copy.
                // For Vec<Vec<u8>>, we need to clone since it doesn't implement Copy.
                let mut new_state = state.clone();
                new_state[zero_row][zero_col] = new_state[i][j];
                new_state[i][j] = 0;
                children.push(new_state);
            }
        }
    }
    
    children
}

/// Heuristic function: Hamming Distance
/// Counts the number of tiles out of place compared to the goal state.

fn hamming_distance(state: &Board) -> i32 {
    let n = state.len();
    let goal_state = &GOAL_STATE_3X3;
    let mut distance = 0;
    for i in 0..n {
        for j in 0..n {
            if state[i][j] != goal_state[i][j] && state[i][j] != 0 {
                distance += 1;
            }
        }
    }
    distance
}

/// Heuristic function: Manhattan Distance
/// Calculates the sum of the distances of each tile from its goal position.

fn manhattan_distance(state: &Board) -> i32 {
    let n = state.len();
    let mut distance = 0;
    for i in 0..n {
        for j in 0..n {
            let val = state[i][j];
            if val != 0 {
                let target_row = (val - 1) as usize / n;
                let target_col = (val - 1) as usize % n;
                distance += (i as i32 - target_row as i32).abs() + (j as i32 - target_col as i32).abs();
            }
        }
    }
    distance
}

/// Goal test: Check if the current state matches the goal state

fn goal_test(state: &Board) -> bool {
    state == &GOAL_STATE_3X3
}

/// Display the puzzle state
fn display_puzzle(state: &Board) {
    println!("Puzzle state:");
    for row in state {
        for &val in row {
            if val == 0 {
                print!("  ");
            } else {
                print!("{} ", val);
            }
        }
        println!();
    }
    println!("Manhattan distance: {}", manhattan_distance(state));
    println!("Hamming distance: {}", hamming_distance(state));
}

/// Main solver function with unified interface
pub fn solve(method: &str, plan: bool) -> Result<String, String> {
    let start_state = vec![
        vec![8, 6, 7],
        vec![2, 5, 4],
        vec![3, 0, 1]
    ]; // A solvable puzzle as Board type
    
    let result = match (method, plan) {
        ("shc", true) => {       // stochastic_hill_climbing
            planning::stochastic_hill_climbing(&start_state, move_gen, manhattan_distance, true, 0.3, 1000, true)
                .map(|path| format!("Stochastic Hill Climbing found path with {} moves", path.len() - 1))
        },
        ("san", true) => {       // simulated_annealing
            planning::simulated_annealing(&start_state, move_gen, manhattan_distance, true, 0.8, 200, true)
                .map(|path| format!("Simulated Annealing found path with {} moves", path.len() - 1))
        },

        _ => return Err(format!("Unsupported combination: method='{}', plan={} ", method, plan))
    };
    
    match result {
        Some(solution) => Ok(solution),
        None => Err("No solution found".to_string())
    }
}

pub fn main() {
    let method = "san"; // Options: "hc", "tbs", "vnd", "bms" for configuration; "bfs", "hc" for planning
    let plan = true;   // true for planning (path), false for configuration (final state)
    
    match solve(method, plan) {
        Ok(solution) => println!("{}", solution),
        Err(err) => println!("Error: {}", err),
    }
}