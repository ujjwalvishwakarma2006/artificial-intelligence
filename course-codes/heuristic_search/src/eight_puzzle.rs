#[allow(dead_code)]
use crate::configuration_utils::configuration::tabu_search;

#[allow(dead_code)]
static GOAL_STATE: [[u8; 3]; 3] = [[1, 2, 3], [4, 5, 6], [7, 8, 0]];

/// Sparse move generator for 8-puzzle
/// Generate children states of the 8-puzzle by moving the empty tile (0).
#[allow(dead_code)]
fn move_gen(state: &[[u8; 3]; 3]) -> Vec<[[u8; 3]; 3]> {
    let mut children = Vec::new();
    let directions = [(0, 1), (1, 0), (0, -1), (-1, 0)];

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
        if new_row >= 0 && new_row < 3 && new_col >= 0 && new_col < 3 {
            let mut new_state = *state;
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
#[allow(dead_code)]
fn move_gen_2(state: &[[u8; 3]; 3]) -> Vec<[[u8; 3]; 3]> {
    let mut children = Vec::new();
    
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
    for i in 0..3 {
        for j in 0..3 {
            if i != zero_row || j != zero_col {
                let mut new_state = *state;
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
#[allow(dead_code)]
fn hamming_distance(state: &[[u8; 3]; 3]) -> i32 {
    let mut distance = 0;
    for i in 0..3 {
        for j in 0..3 {
            if state[i][j] != GOAL_STATE[i][j] {
                distance += 1;
            }
        }
    }
    distance
}

/// Heuristic function: Manhattan Distance
/// Calculates the sum of the distances of each tile from its goal position.
#[allow(dead_code)]
fn manhattan_distance(state: &[[u8; 3]; 3]) -> i32 {
    let mut distance = 0;
    for i in 0..3 {
        for j in 0..3 {
            let val = state[i][j];
            if val != 0 {
                let target_row = (val - 1) as usize / 3;
                let target_col = (val - 1) as usize % 3;
                distance += (i as i32 - target_row as i32).abs() + (j as i32 - target_col as i32).abs();
            }
        }
    }
    distance
}

#[allow(dead_code)]
fn goal_test(state: &[[u8; 3]; 3]) -> bool {
    state == &GOAL_STATE
}

#[allow(dead_code)]
pub fn main() {
    let initial_state = [[8, 6, 7], [2, 5, 4], [3, 0, 1]];

    // Perform Tabu Search
    if let Some(path) = tabu_search(&initial_state, move_gen, goal_test, hamming_distance, true, 1000, true) {
        println!("Solution path (Tabu Search):");
        println!("{:?}", path);
        // println!("Number of moves: {}", path.len() - 1);
        // for state in path {
        //     for row in &state.0 {
        //         println!("{:?}", row);
        //     }
        //     println!("heuristic: {}", state.1);
        //     println!("---");
        // }
    } else {
        println!("No solution found.");
    }
}
