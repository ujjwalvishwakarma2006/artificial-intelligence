/// Water Jug Problem Solver
/// 
/// Classic puzzle involving two jugs of different capacities.
/// Goal is to measure exactly a target amount of water using
/// fill, empty, and pour operations.

use crate::configuration_utils::configuration::*;
use crate::planning_utils::planning;

/// State representation: (jug1_water, jug2_water)
/// Jug capacities: Jug1 = 4 liters, Jug2 = 3 liters
/// Goal: Get exactly 2 liters in one of the jugs
type WaterJugState = (u32, u32);

const JUG1_CAPACITY: u32 = 4;
const JUG2_CAPACITY: u32 = 3;
const TARGET_AMOUNT: u32 = 2;

/// Initial state: both jugs empty
fn initial_state() -> WaterJugState {
    (0, 0)
}

/// Move generator 1: Basic operations
fn move_gen_basic(state: &WaterJugState) -> Vec<WaterJugState> {
    let (jug1, jug2) = *state;
    let mut children = Vec::new();
    
    // Fill jug1
    if jug1 < JUG1_CAPACITY {
        children.push((JUG1_CAPACITY, jug2));
    }
    
    // Fill jug2
    if jug2 < JUG2_CAPACITY {
        children.push((jug1, JUG2_CAPACITY));
    }
    
    // Empty jug1
    if jug1 > 0 {
        children.push((0, jug2));
    }
    
    // Empty jug2
    if jug2 > 0 {
        children.push((jug1, 0));
    }
    
    // Pour from jug1 to jug2
    if jug1 > 0 && jug2 < JUG2_CAPACITY {
        let pour_amount = std::cmp::min(jug1, JUG2_CAPACITY - jug2);
        children.push((jug1 - pour_amount, jug2 + pour_amount));
    }
    
    // Pour from jug2 to jug1
    if jug2 > 0 && jug1 < JUG1_CAPACITY {
        let pour_amount = std::cmp::min(jug2, JUG1_CAPACITY - jug1);
        children.push((jug1 + pour_amount, jug2 - pour_amount));
    }
    
    children
}

/// Move generator 2: Optimized (skip some obviously redundant states)
fn move_gen_optimized(state: &WaterJugState) -> Vec<WaterJugState> {
    let basic_moves = move_gen_basic(state);
    let (jug1, jug2) = *state;
    
    // Filter out some redundant moves
    basic_moves.into_iter().filter(|&new_state| {
        let (new_jug1, new_jug2) = new_state;
        
        // Don't immediately fill a jug that was just emptied
        if jug1 == 0 && new_jug1 == JUG1_CAPACITY && jug2 == new_jug2 {
            return false;
        }
        if jug2 == 0 && new_jug2 == JUG2_CAPACITY && jug1 == new_jug1 {
            return false;
        }
        
        // Don't immediately empty a jug that was just filled
        if jug1 == JUG1_CAPACITY && new_jug1 == 0 && jug2 == new_jug2 {
            return false;
        }
        if jug2 == JUG2_CAPACITY && new_jug2 == 0 && jug1 == new_jug1 {
            return false;
        }
        
        true
    }).collect()
}

/// Heuristic 1: Difference from target amount
fn difference_from_target_heuristic(state: &WaterJugState) -> i32 {
    let (jug1, jug2) = *state;
    
    // Find the minimum difference from target in either jug
    let diff1 = if jug1 >= TARGET_AMOUNT { jug1 - TARGET_AMOUNT } else { TARGET_AMOUNT - jug1 };
    let diff2 = if jug2 >= TARGET_AMOUNT { jug2 - TARGET_AMOUNT } else { TARGET_AMOUNT - jug2 };
    
    std::cmp::min(diff1, diff2) as i32
}

/// Heuristic 2: Total water heuristic (considers water distribution)
fn total_water_heuristic(state: &WaterJugState) -> i32 {
    let (jug1, jug2) = *state;
    let total_water = jug1 + jug2;
    
    // Prefer states where total water is close to target
    let total_diff = if total_water >= TARGET_AMOUNT { 
        total_water - TARGET_AMOUNT 
    } else { 
        TARGET_AMOUNT - total_water 
    };
    
    // Combine with individual jug differences
    let individual_diff = difference_from_target_heuristic(state);
    
    (total_diff + individual_diff as u32) as i32
}

/// Goal test: either jug contains exactly the target amount
fn goal_test(state: &WaterJugState) -> bool {
    let (jug1, jug2) = *state;
    jug1 == TARGET_AMOUNT || jug2 == TARGET_AMOUNT
}

/// Display the current state
fn display_state(state: &WaterJugState) {
    let (jug1, jug2) = *state;
    println!("Water Jug State:");
    println!("Jug 1 ({} L capacity): {} L", JUG1_CAPACITY, jug1);
    println!("Jug 2 ({} L capacity): {} L", JUG2_CAPACITY, jug2);
    println!("Target: {} L", TARGET_AMOUNT);
    println!("Goal achieved: {}", goal_test(state));
    println!("Heuristic: {}", difference_from_target_heuristic(state));
    println!();
}

/// Get operation name for display
fn get_operation_name(from: &WaterJugState, to: &WaterJugState) -> String {
    let (from_jug1, from_jug2) = *from;
    let (to_jug1, to_jug2) = *to;
    
    if to_jug1 == JUG1_CAPACITY && from_jug1 < JUG1_CAPACITY && to_jug2 == from_jug2 {
        "Fill Jug 1".to_string()
    } else if to_jug2 == JUG2_CAPACITY && from_jug2 < JUG2_CAPACITY && to_jug1 == from_jug1 {
        "Fill Jug 2".to_string()
    } else if to_jug1 == 0 && from_jug1 > 0 && to_jug2 == from_jug2 {
        "Empty Jug 1".to_string()
    } else if to_jug2 == 0 && from_jug2 > 0 && to_jug1 == from_jug1 {
        "Empty Jug 2".to_string()
    } else if to_jug1 > from_jug1 && to_jug2 < from_jug2 {
        "Pour from Jug 2 to Jug 1".to_string()
    } else if to_jug2 > from_jug2 && to_jug1 < from_jug1 {
        "Pour from Jug 1 to Jug 2".to_string()
    } else {
        format!("Unknown operation: {:?} -> {:?}", from, to)
    }
}

/// Main solver function with unified interface
pub fn solve(method: &str, plan: bool) -> Result<String, String> {
    let start_state = initial_state();
    
    let result = match (method, plan) {
        // Configuration methods (return final state only)
        ("bfs", false) => {
            simple_search_bfs(&start_state, move_gen_basic, goal_test, false)
                .map(|state| format!("BFS found solution: {:?}\nJug1: {} L, Jug2: {} L\nTarget achieved: {}", 
                     state, state.0, state.1, goal_test(&state)))
        },
        ("dfs", false) => {
            simple_search_dfs(&start_state, move_gen_basic, goal_test, false)
                .map(|state| format!("DFS found solution: {:?}\nJug1: {} L, Jug2: {} L\nTarget achieved: {}", 
                     state, state.0, state.1, goal_test(&state)))
        },
        ("dfid", false) => {
            simple_search_dfid(&start_state, move_gen_basic, goal_test, false)
                .map(|state| format!("DFID found solution: {:?}\nJug1: {} L, Jug2: {} L\nTarget achieved: {}", 
                     state, state.0, state.1, goal_test(&state)))
        },
        ("hill_climbing", false) => {
            hill_climbing(&start_state, move_gen_basic, goal_test, difference_from_target_heuristic, true, false)
                .map(|state| format!("Hill Climbing found solution: {:?}\nJug1: {} L, Jug2: {} L\nTarget achieved: {}", 
                     state, state.0, state.1, goal_test(&state)))
        },
        ("tabu_search", false) => {
            tabu_search(&start_state, move_gen_basic, goal_test, difference_from_target_heuristic, true, 30, false)
                .map(|state| format!("Tabu Search found solution: {:?}\nJug1: {} L, Jug2: {} L\nTarget achieved: {}", 
                     state, state.0, state.1, goal_test(&state)))
        },
        ("vnd", false) => {
            variable_neighbourhood_descent(&start_state, vec![move_gen_basic, move_gen_optimized], goal_test, difference_from_target_heuristic, true, false)
                .map(|state| format!("VND found solution: {:?}\nJug1: {} L, Jug2: {} L\nTarget achieved: {}", 
                     state, state.0, state.1, goal_test(&state)))
        },
        
        // Planning methods (return solution path)
        ("bfs", true) => {
            planning::simple_search_bfs(&start_state, move_gen_basic, goal_test, false)
                .map(|path| {
                    let mut result = format!("BFS found path with {} steps:\n", path.len() - 1);
                    for i in 0..path.len() - 1 {
                        let operation = get_operation_name(&path[i], &path[i + 1]);
                        result.push_str(&format!("Step {}: {} -> {:?}\n", i + 1, operation, path[i + 1]));
                    }
                    result
                })
        },
        ("dfs", true) => {
            planning::simple_search_dfs(&start_state, move_gen_basic, goal_test, false)
                .map(|path| format!("DFS found path with {} steps", path.len() - 1))
        },
        ("dfid", true) => {
            planning::simple_search_dfid(&start_state, move_gen_basic, goal_test, false)
                .map(|path| format!("DFID found path with {} steps", path.len() - 1))
        },
        ("best_first", true) => {
            planning::best_first_search(&start_state, move_gen_basic, goal_test, difference_from_target_heuristic, false)
                .map(|path| format!("Best-First Search found path with {} steps", path.len() - 1))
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
    println!("=== Water Jug Problem Demo ===");
    let test_state = initial_state();
    display_state(&test_state);
    
    println!("Goal: Get exactly {} liters in one of the jugs", TARGET_AMOUNT);
    println!("Operations available:");
    println!("- Fill either jug");
    println!("- Empty either jug");
    println!("- Pour from one jug to another");
    
    println!("\nAvailable methods:");
    println!("- solve(\"bfs\", false) - BFS for configuration");
    println!("- solve(\"dfid\", false) - Depth-First Iterative Deepening");
    println!("- solve(\"hill_climbing\", false) - Hill Climbing");
    println!("- solve(\"tabu_search\", false) - Tabu Search");
    println!("- solve(\"vnd\", false) - Variable Neighborhood Descent");
    println!("- solve(\"bfs\", true) - BFS with full path");
    println!("- solve(\"best_first\", true) - Best-First Search with path");
}

#[cfg(test)]
mod tests {
    use super::*;
    
    #[test]
    fn test_initial_state() {
        let state = initial_state();
        assert_eq!(state, (0, 0));
        assert!(!goal_test(&state));
    }
    
    #[test]
    fn test_goal_state() {
        let goal_state1 = (TARGET_AMOUNT, 0);
        let goal_state2 = (0, TARGET_AMOUNT);
        assert!(goal_test(&goal_state1));
        assert!(goal_test(&goal_state2));
    }
    
    #[test]
    fn test_move_generation() {
        let state = (0, 0);
        let moves = move_gen_basic(&state);
        assert!(moves.contains(&(JUG1_CAPACITY, 0)));
        assert!(moves.contains(&(0, JUG2_CAPACITY)));
    }
    
    #[test]
    fn test_heuristic() {
        let state = (2, 0);
        assert_eq!(difference_from_target_heuristic(&state), 0);
        
        let state = (4, 0);
        assert_eq!(difference_from_target_heuristic(&state), 2);
    }
}
