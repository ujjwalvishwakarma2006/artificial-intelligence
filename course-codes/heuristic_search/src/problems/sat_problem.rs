/// SAT (Boolean Satisfiability) Problem Solver
/// 
/// The SAT problem asks whether a Boolean formula can be satisfied,
/// i.e., whether there exists an assignment of true/false values to variables
/// that makes the formula evaluate to true.

use crate::configuration_utils::configuration::*;
use crate::planning_utils::planning;

/// State representation: Vec<bool> where index is variable number
type SATState = Vec<bool>;

/// Clause representation: Vec<i32> where positive numbers are positive literals
/// and negative numbers are negative literals
type Clause = Vec<i32>;

/// SAT instance representation
struct SATInstance {
    num_vars: usize,
    clauses: Vec<Clause>,
}

/// Create a sample 3-SAT instance
/// Example: (x1 ∨ ¬x2 ∨ x3) ∧ (¬x1 ∨ x2 ∨ ¬x3) ∧ (x1 ∨ x2 ∨ x3)
fn sample_sat_instance() -> SATInstance {
    SATInstance {
        num_vars: 3,
        clauses: vec![
            vec![1, -2, 3],   // (x1 ∨ ¬x2 ∨ x3)
            vec![-1, 2, -3],  // (¬x1 ∨ x2 ∨ ¬x3)
            vec![1, 2, 3],    // (x1 ∨ x2 ∨ x3)
            vec![-1, -2],     // (¬x1 ∨ ¬x2)
        ],
    }
}

/// Global SAT instance (for simplicity)
static mut SAT_INSTANCE: Option<SATInstance> = None;

/// Initialize the global SAT instance
fn init_sat_instance() {
    unsafe {
        SAT_INSTANCE = Some(sample_sat_instance());
    }
}

/// Get reference to the global SAT instance
fn get_sat_instance() -> &'static SATInstance {
    unsafe {
        SAT_INSTANCE.as_ref().unwrap()
    }
}

/// Generate initial random assignment
fn initial_state() -> SATState {
    let instance = get_sat_instance();
    (0..instance.num_vars).map(|_| false).collect()
}

/// Move generator 1: Flip single variable
fn move_gen_flip_one(state: &SATState) -> Vec<SATState> {
    let mut children = Vec::new();
    
    for i in 0..state.len() {
        let mut new_state = state.clone();
        new_state[i] = !new_state[i];
        children.push(new_state);
    }
    
    children
}

/// Move generator 2: Flip multiple variables (neighborhood of size 2)
fn move_gen_flip_multiple(state: &SATState) -> Vec<SATState> {
    let mut children = Vec::new();
    
    // Single flips
    for i in 0..state.len() {
        let mut new_state = state.clone();
        new_state[i] = !new_state[i];
        children.push(new_state);
    }
    
    // Double flips
    for i in 0..state.len() {
        for j in (i + 1)..state.len() {
            let mut new_state = state.clone();
            new_state[i] = !new_state[i];
            new_state[j] = !new_state[j];
            children.push(new_state);
        }
    }
    
    children
}

/// Check if a clause is satisfied by the assignment
fn is_clause_satisfied(clause: &Clause, assignment: &SATState) -> bool {
    for &literal in clause {
        let var_index = (literal.abs() - 1) as usize;
        let var_value = assignment[var_index];
        
        // Positive literal is satisfied if variable is true
        // Negative literal is satisfied if variable is false
        if (literal > 0 && var_value) || (literal < 0 && !var_value) {
            return true;
        }
    }
    false
}

/// Heuristic 1: Number of unsatisfied clauses
fn unsatisfied_clauses_heuristic(state: &SATState) -> i32 {
    let instance = get_sat_instance();
    let mut unsatisfied = 0;
    
    for clause in &instance.clauses {
        if !is_clause_satisfied(clause, state) {
            unsatisfied += 1;
        }
    }
    
    unsatisfied
}

/// Heuristic 2: Weighted satisfaction score
fn weighted_satisfaction_heuristic(state: &SATState) -> i32 {
    let instance = get_sat_instance();
    let mut score = 0;
    
    for clause in &instance.clauses {
        if is_clause_satisfied(clause, state) {
            // Satisfied clauses contribute negatively (we want to minimize)
            score -= 10;
        } else {
            // Unsatisfied clauses contribute positively based on clause length
            score += clause.len() as i32;
        }
    }
    
    score
}

/// Goal test: all clauses are satisfied
fn goal_test(state: &SATState) -> bool {
    unsatisfied_clauses_heuristic(state) == 0
}

/// Display the current assignment and satisfaction status
fn display_assignment(state: &SATState) {
    let instance = get_sat_instance();
    
    println!("SAT Assignment:");
    for (i, &value) in state.iter().enumerate() {
        println!("x{} = {}", i + 1, value);
    }
    
    println!("\nClause satisfaction:");
    for (i, clause) in instance.clauses.iter().enumerate() {
        let satisfied = is_clause_satisfied(clause, state);
        println!("Clause {}: {:?} -> {}", i + 1, clause, if satisfied { "SAT" } else { "UNSAT" });
    }
    
    println!("Unsatisfied clauses: {}", unsatisfied_clauses_heuristic(state));
}

/// Main solver function with unified interface
pub fn solve(method: &str, plan: bool) -> Result<String, String> {
    init_sat_instance();
    let start_state = initial_state();
    
    let result = match (method, plan) {
        // Configuration methods (return final state only)
        ("bfs", false) => {
            simple_search_bfs(&start_state, move_gen_flip_one, goal_test, false)
                .map(|state| format!("BFS found solution: {:?}\nUnsatisfied clauses: {}", state, unsatisfied_clauses_heuristic(&state)))
        },
        ("dfs", false) => {
            simple_search_dfs(&start_state, move_gen_flip_one, goal_test, false)
                .map(|state| format!("DFS found solution: {:?}\nUnsatisfied clauses: {}", state, unsatisfied_clauses_heuristic(&state)))
        },
        ("hill_climbing", false) => {
            hill_climbing(&start_state, move_gen_flip_one, goal_test, unsatisfied_clauses_heuristic, true, false)
                .map(|state| format!("Hill Climbing found solution: {:?}\nUnsatisfied clauses: {}", state, unsatisfied_clauses_heuristic(&state)))
        },
        ("tabu_search", false) => {
            tabu_search(&start_state, move_gen_flip_one, goal_test, unsatisfied_clauses_heuristic, true, 50, false)
                .map(|state| format!("Tabu Search found solution: {:?}\nUnsatisfied clauses: {}", state, unsatisfied_clauses_heuristic(&state)))
        },
        ("vnd", false) => {
            variable_neighbourhood_descent(&start_state, vec![move_gen_flip_one, move_gen_flip_multiple], goal_test, unsatisfied_clauses_heuristic, true, false)
                .map(|state| format!("VND found solution: {:?}\nUnsatisfied clauses: {}", state, unsatisfied_clauses_heuristic(&state)))
        },
        
        // Planning methods (return solution path)
        ("bfs", true) => {
            planning::simple_search_bfs(&start_state, move_gen_flip_one, goal_test, false)
                .map(|path| format!("BFS found path with {} steps:\nStart: {:?}\nEnd: {:?}", path.len() - 1, path.first(), path.last()))
        },
        ("dfs", true) => {
            planning::simple_search_dfs(&start_state, move_gen_flip_one, goal_test, false)
                .map(|path| format!("DFS found path with {} steps:\nStart: {:?}\nEnd: {:?}", path.len() - 1, path.first(), path.last()))
        },
        ("best_first", true) => {
            planning::best_first_search(&start_state, move_gen_flip_one, goal_test, unsatisfied_clauses_heuristic, false)
                .map(|path| format!("Best-First Search found path with {} steps:\nStart: {:?}\nEnd: {:?}", path.len() - 1, path.first(), path.last()))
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
    println!("=== SAT Problem Demo ===");
    init_sat_instance();
    let test_state = vec![true, false, true];
    display_assignment(&test_state);
    
    println!("\nAvailable methods:");
    println!("- solve(\"bfs\", false) - BFS for configuration");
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
    fn test_clause_satisfaction() {
        let assignment = vec![true, false, true];
        let clause = vec![1, -2, 3]; // (x1 ∨ ¬x2 ∨ x3)
        assert!(is_clause_satisfied(&clause, &assignment));
    }
    
    #[test]
    fn test_move_generation() {
        let state = vec![true, false, true];
        let moves = move_gen_flip_one(&state);
        assert_eq!(moves.len(), 3);
    }
}
