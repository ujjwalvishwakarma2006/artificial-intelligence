mod planning_utils;
use planning_utils::planning::simple_search_bfs;

static GOAL_STATE: [[u8; 3]; 3] = [[1, 2, 3], [4, 5, 6], [7, 8, 0]];

/// Generate children states of the 8-puzzle by moving the empty tile (0).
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

fn goal_test(state: &[[u8; 3]; 3]) -> bool {
    state == &GOAL_STATE
}

pub fn main() {
    let initial_state = [[8, 6, 7], [2, 5, 4], [3, 0, 1]];

    // Perform BFS search
    if let Some(path) = simple_search_bfs(&initial_state, move_gen, goal_test, true) {
        println!("Solution path (BFS):");
        println!("Number of moves: {}", path.len() - 1);
        for state in path {
            for row in &state {
                println!("{:?}", row);
            }
            println!();
        }
    } else {
        println!("No solution found.");
    }
}
