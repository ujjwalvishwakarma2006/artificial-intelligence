//! Simple SAT solver using uninformed search algorithms (BFS, DFS, DFID).
//!
//! - The SAT problem is represented as a 2D matrix of integers.
//! - Each row represents a clause (disjunction of literals).
//! - Each literal is encoded as:
//!   - `1`  → variable (positive literal)
//!   - `-1` → negation (negative literal)
//!   - `0`  → variable not present in this clause
//!
//! Example: `(p ∨ q ∨ r) ∧ (¬p ∨ q ∨ ¬r) ∧ (p ∨ ¬q ∨ r)`

mod planning_utils;
mod configuration_utils;

use configuration_utils::configuration::{simple_search_bfs, simple_search_dfs, simple_search_dfid};

/// Static SAT problem definition.
/// Each row is a clause, each column is a variable position.
static SAT_PROBLEM: [[i32; 5]; 5] = [
    [1, -1, 0, 0, 0],
    [-1, 0, 1, 0, 0],
    [0, 1, 0, 1, 0],
    [0, 0, 1, 0, -1],
    [0, 0, 0, -1, -1],
];

/// Generates all possible children states by flipping each variable.
///
/// For example, if the current state is `[-1, -1, -1]`,
/// then one child could be `[1, -1, -1]` (first variable flipped).
fn move_gen(curr_state: &Vec<i32>) -> Vec<Vec<i32>> {
    let mut children = Vec::new();

    for i in 0..curr_state.len() {
        let mut new_state = curr_state.clone();
        new_state[i] = -new_state[i]; // flip the variable
        children.push(new_state);
    }

    children
}

/// Tests if the given state satisfies all clauses of the SAT problem.
///
/// - A clause is satisfied if **at least one literal** in it evaluates to true.
/// - A literal evaluates to true if:
///   - `1`  and the corresponding state variable is `1`
///   - `-1` and the corresponding state variable is `-1`
fn goal_test(state: &Vec<i32>) -> bool {
    for clause in SAT_PROBLEM.iter() {
        let mut clause_satisfied = false;

        for (i, &literal) in clause.iter().enumerate() {
            if literal == 1 && state[i] == 1 {
                clause_satisfied = true;
                break;
            } else if literal == -1 && state[i] == -1 {
                clause_satisfied = true;
                break;
            }
        }

        if !clause_satisfied {
            return false; // this clause failed → whole formula unsatisfied
        }
    }

    true // all clauses satisfied
}

fn main() {
    // Start with all variables set to `-1` (false).
    let start_node: Vec<i32> = vec![-1, -1, -1, -1, -1];

    // Depth-First Search
    let config = simple_search_dfs(&start_node, move_gen, goal_test, false);
    println!("DFS result: {:?}", config);

    // Breadth-First Search
    let config = simple_search_bfs(&start_node, move_gen, goal_test, false);
    println!("BFS result: {:?}", config);

    // Depth-First Iterative Deepening
    let config = simple_search_dfid(&start_node, move_gen, goal_test, false);
    println!("DFID result: {:?}", config);
}
