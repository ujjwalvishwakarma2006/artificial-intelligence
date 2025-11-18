/// River Crossing Puzzle Solver
/// 
/// Classic puzzle where entities must cross a river using a boat,
/// with constraints on which entities can be left alone together.
/// Example: Farmer, Fox, Chicken, and Grain

use crate::configuration_utils::configuration::*;
use crate::planning_utils::planning;

#[derive(Debug, Clone, PartialEq, Eq, Hash)]
enum Entity {
    Farmer,
    Fox,
    Chicken,
    Grain,
}

#[derive(Debug, Clone, PartialEq, Eq, Hash)]
struct RiverState {
    left: Vec<Entity>,
    right: Vec<Entity>,
    boat_left: bool,
}

impl RiverState {
    fn new() -> Self {
        RiverState {
            left: vec![Entity::Farmer, Entity::Fox, Entity::Chicken, Entity::Grain],
            right: vec![],
            boat_left: true,
        }
    }
    
    fn is_valid(&self) -> bool {
        // Check both sides for invalid combinations
        self.is_side_valid(&self.left) && self.is_side_valid(&self.right)
    }
    
    fn is_side_valid(&self, side: &[Entity]) -> bool {
        let has_farmer = side.contains(&Entity::Farmer);
        let has_fox = side.contains(&Entity::Fox);
        let has_chicken = side.contains(&Entity::Chicken);
        let has_grain = side.contains(&Entity::Grain);
        
        // If farmer is present, any combination is okay
        if has_farmer {
            return true;
        }
        
        // If farmer is not present, check for dangerous combinations
        // Fox cannot be alone with chicken
        if has_fox && has_chicken {
            return false;
        }
        
        // Chicken cannot be alone with grain
        if has_chicken && has_grain {
            return false;
        }
        
        true
    }
}

/// Initial state: all entities on the left side
fn initial_state() -> RiverState {
    RiverState::new()
}

/// Goal state: all entities on the right side
fn goal_state() -> RiverState {
    RiverState {
        left: vec![],
        right: vec![Entity::Farmer, Entity::Fox, Entity::Chicken, Entity::Grain],
        boat_left: false,
    }
}

/// Move generator 1: Single entity moves (farmer can go alone or with one other)
fn move_gen_single(state: &RiverState) -> Vec<RiverState> {
    let mut children = Vec::new();
    
    let (current_side, other_side) = if state.boat_left {
        (&state.left, &state.right)
    } else {
        (&state.right, &state.left)
    };
    
    // Farmer must always be the one operating the boat
    if !current_side.contains(&Entity::Farmer) {
        return children; // No moves possible if farmer not on boat side
    }
    
    // Farmer goes alone
    let mut new_state = state.clone();
    if state.boat_left {
        new_state.left.retain(|e| *e != Entity::Farmer);
        new_state.right.push(Entity::Farmer);
    } else {
        new_state.right.retain(|e| *e != Entity::Farmer);
        new_state.left.push(Entity::Farmer);
    }
    new_state.boat_left = !state.boat_left;
    
    if new_state.is_valid() {
        children.push(new_state);
    }
    
    // Farmer goes with one other entity
    for entity in current_side {
        if *entity != Entity::Farmer {
            let mut new_state = state.clone();
            
            if state.boat_left {
                new_state.left.retain(|e| *e != Entity::Farmer && *e != *entity);
                new_state.right.push(Entity::Farmer);
                new_state.right.push(entity.clone());
            } else {
                new_state.right.retain(|e| *e != Entity::Farmer && *e != *entity);
                new_state.left.push(Entity::Farmer);
                new_state.left.push(entity.clone());
            }
            new_state.boat_left = !state.boat_left;
            
            if new_state.is_valid() {
                children.push(new_state);
            }
        }
    }
    
    children
}

/// Move generator 2: Include invalid intermediate states (for more exploration)
fn move_gen_relaxed(state: &RiverState) -> Vec<RiverState> {
    let mut children = move_gen_single(state);
    
    // Add some moves that might lead to invalid states temporarily
    // This can help escape local minima in heuristic search
    let (current_side, _) = if state.boat_left {
        (&state.left, &state.right)
    } else {
        (&state.right, &state.left)
    };
    
    if current_side.contains(&Entity::Farmer) {
        // Try moving farmer with two entities (boat capacity permitting)
        let entities: Vec<_> = current_side.iter().filter(|e| **e != Entity::Farmer).collect();
        
        for i in 0..entities.len() {
            for j in (i + 1)..entities.len() {
                let mut new_state = state.clone();
                
                if state.boat_left {
                    new_state.left.retain(|e| *e != Entity::Farmer && *e != *entities[i] && *e != *entities[j]);
                    new_state.right.push(Entity::Farmer);
                    new_state.right.push(entities[i].clone());
                    new_state.right.push(entities[j].clone());
                } else {
                    new_state.right.retain(|e| *e != Entity::Farmer && *e != *entities[i] && *e != *entities[j]);
                    new_state.left.push(Entity::Farmer);
                    new_state.left.push(entities[i].clone());
                    new_state.left.push(entities[j].clone());
                }
                new_state.boat_left = !state.boat_left;
                
                // Add even if invalid (for exploration)
                children.push(new_state);
            }
        }
    }
    
    children
}

/// Heuristic 1: Entities on wrong side
fn entities_on_wrong_side_heuristic(state: &RiverState) -> i32 {
    state.left.len() as i32
}

/// Heuristic 2: Constraint violations penalty
fn constraint_violations_heuristic(state: &RiverState) -> i32 {
    let mut penalty = entities_on_wrong_side_heuristic(state);
    
    // Add penalty for invalid states
    if !state.is_valid() {
        penalty += 10;
    }
    
    // Add penalty for boat being on wrong side
    if state.boat_left && !state.left.is_empty() {
        penalty += 1;
    }
    
    // Add penalty for dangerous combinations being close
    let left_has_farmer = state.left.contains(&Entity::Farmer);
    let right_has_farmer = state.right.contains(&Entity::Farmer);
    
    if !left_has_farmer && (state.left.contains(&Entity::Fox) && state.left.contains(&Entity::Chicken)) {
        penalty += 5;
    }
    
    if !left_has_farmer && (state.left.contains(&Entity::Chicken) && state.left.contains(&Entity::Grain)) {
        penalty += 5;
    }
    
    if !right_has_farmer && (state.right.contains(&Entity::Fox) && state.right.contains(&Entity::Chicken)) {
        penalty += 5;
    }
    
    if !right_has_farmer && (state.right.contains(&Entity::Chicken) && state.right.contains(&Entity::Grain)) {
        penalty += 5;
    }
    
    penalty
}

/// Goal test: all entities on right side
fn goal_test(state: &RiverState) -> bool {
    state.left.is_empty() && state.right.len() == 4
}

/// Display the current state
fn display_state(state: &RiverState) {
    println!("River Crossing State:");
    println!("Left side: {:?}", state.left);
    println!("Right side: {:?}", state.right);
    println!("Boat on left: {}", state.boat_left);
    println!("Valid: {}", state.is_valid());
    println!("Heuristic: {}", entities_on_wrong_side_heuristic(state));
    println!();
}

/// Main solver function with unified interface
pub fn solve(method: &str, plan: bool) -> Result<String, String> {
    let start_state = initial_state();
    
    let result = match (method, plan) {
        // Configuration methods (return final state only)
        ("bfs", false) => {
            simple_search_bfs(&start_state, move_gen_single, goal_test, false)
                .map(|state| format!("BFS found solution:\nLeft: {:?}\nRight: {:?}\nValid: {}", 
                     state.left, state.right, state.is_valid()))
        },
        ("dfs", false) => {
            simple_search_dfs(&start_state, move_gen_single, goal_test, false)
                .map(|state| format!("DFS found solution:\nLeft: {:?}\nRight: {:?}\nValid: {}", 
                     state.left, state.right, state.is_valid()))
        },
        ("hill_climbing", false) => {
            hill_climbing(&start_state, move_gen_single, goal_test, entities_on_wrong_side_heuristic, true, false)
                .map(|state| format!("Hill Climbing found solution:\nLeft: {:?}\nRight: {:?}\nValid: {}", 
                     state.left, state.right, state.is_valid()))
        },
        ("tabu_search", false) => {
            tabu_search(&start_state, move_gen_single, goal_test, entities_on_wrong_side_heuristic, true, 50, false)
                .map(|state| format!("Tabu Search found solution:\nLeft: {:?}\nRight: {:?}\nValid: {}", 
                     state.left, state.right, state.is_valid()))
        },
        ("vnd", false) => {
            variable_neighbourhood_descent(&start_state, vec![move_gen_single, move_gen_relaxed], goal_test, entities_on_wrong_side_heuristic, true, false)
                .map(|state| format!("VND found solution:\nLeft: {:?}\nRight: {:?}\nValid: {}", 
                     state.left, state.right, state.is_valid()))
        },
        
        // Planning methods (return solution path)
        ("bfs", true) => {
            planning::simple_search_bfs(&start_state, move_gen_single, goal_test, false)
                .map(|path| format!("BFS found path with {} moves:\nSteps: {}", path.len() - 1, path.len()))
        },
        ("dfs", true) => {
            planning::simple_search_dfs(&start_state, move_gen_single, goal_test, false)
                .map(|path| format!("DFS found path with {} moves:\nSteps: {}", path.len() - 1, path.len()))
        },
        ("best_first", true) => {
            planning::best_first_search(&start_state, move_gen_single, goal_test, entities_on_wrong_side_heuristic, false)
                .map(|path| format!("Best-First Search found path with {} moves:\nSteps: {}", path.len() - 1, path.len()))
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
    println!("=== River Crossing Puzzle Demo ===");
    let test_state = initial_state();
    display_state(&test_state);
    
    println!("Goal: Get all entities to the right side");
    println!("Constraints:");
    println!("- Only farmer can operate the boat");
    println!("- Fox cannot be alone with chicken");
    println!("- Chicken cannot be alone with grain");
    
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
    fn test_initial_state_valid() {
        let state = initial_state();
        assert!(state.is_valid());
    }
    
    #[test]
    fn test_goal_state() {
        let goal = goal_state();
        assert!(goal_test(&goal));
    }
    
    #[test]
    fn test_invalid_state() {
        let invalid_state = RiverState {
            left: vec![Entity::Fox, Entity::Chicken], // Invalid: fox with chicken, no farmer
            right: vec![Entity::Farmer, Entity::Grain],
            boat_left: false,
        };
        assert!(!invalid_state.is_valid());
    }
}
