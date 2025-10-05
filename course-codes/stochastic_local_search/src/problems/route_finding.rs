/// Route Finding Problem Solver
/// 
/// Find a path from start to goal position on a grid with obstacles.
/// Classic pathfinding problem.

use crate::configuration_utils::configuration::*;
use crate::planning_utils::planning;

/// State representation: (row, col) position on the grid
type RouteState = (usize, usize);

/// Grid representation: 0 = free, 1 = obstacle
type Grid = Vec<Vec<u8>>;

/// Create a sample grid with obstacles
fn create_sample_grid() -> Grid {
    vec![
        vec![0, 0, 0, 1, 0, 0, 0, 0],
        vec![0, 1, 0, 1, 0, 1, 1, 0],
        vec![0, 1, 0, 0, 0, 0, 1, 0],
        vec![0, 0, 1, 1, 1, 0, 0, 0],
        vec![1, 0, 0, 0, 1, 1, 0, 1],
        vec![0, 0, 1, 0, 0, 0, 0, 0],
        vec![0, 1, 1, 0, 1, 1, 1, 0],
        vec![0, 0, 0, 0, 0, 0, 0, 0],
    ]
}

/// Global grid for efficiency
static mut GRID: Option<Grid> = None;
static mut START_POS: RouteState = (0, 0);
static mut GOAL_POS: RouteState = (7, 7);

/// Initialize the global grid and positions
fn init_grid() {
    unsafe {
        GRID = Some(create_sample_grid());
        START_POS = (0, 0);
        GOAL_POS = (7, 7);
    }
}

/// Get reference to the grid
fn get_grid() -> &'static Grid {
    unsafe {
        GRID.as_ref().unwrap()
    }
}

/// Get start position
fn get_start_pos() -> RouteState {
    unsafe { START_POS }
}

/// Get goal position
fn get_goal_pos() -> RouteState {
    unsafe { GOAL_POS }
}

/// Check if a position is valid (within bounds and not an obstacle)
fn is_valid_position(pos: &RouteState) -> bool {
    let grid = get_grid();
    let (row, col) = *pos;
    
    row < grid.len() && 
    col < grid[0].len() && 
    grid[row][col] == 0
}

/// Move generator 1: 4-directional movement (N, S, E, W)
fn move_gen_4dir(state: &RouteState) -> Vec<RouteState> {
    let (row, col) = *state;
    let directions = [
        (-1, 0),  // North
        (1, 0),   // South
        (0, 1),   // East
        (0, -1),  // West
    ];
    
    let mut children = Vec::new();
    
    for &(dr, dc) in &directions {
        let new_row = row as i32 + dr;
        let new_col = col as i32 + dc;
        
        if new_row >= 0 && new_col >= 0 {
            let new_pos = (new_row as usize, new_col as usize);
            if is_valid_position(&new_pos) {
                children.push(new_pos);
            }
        }
    }
    
    children
}

/// Move generator 2: 8-directional movement (including diagonals)
fn move_gen_8dir(state: &RouteState) -> Vec<RouteState> {
    let (row, col) = *state;
    let directions = [
        (-1, -1), (-1, 0), (-1, 1),  // NW, N, NE
        (0, -1),           (0, 1),   // W,     E
        (1, -1),  (1, 0),  (1, 1),   // SW, S, SE
    ];
    
    let mut children = Vec::new();
    
    for &(dr, dc) in &directions {
        let new_row = row as i32 + dr;
        let new_col = col as i32 + dc;
        
        if new_row >= 0 && new_col >= 0 {
            let new_pos = (new_row as usize, new_col as usize);
            if is_valid_position(&new_pos) {
                children.push(new_pos);
            }
        }
    }
    
    children
}

/// Heuristic 1: Manhattan distance to goal
fn manhattan_distance_heuristic(state: &RouteState) -> i32 {
    let goal = get_goal_pos();
    let (r1, c1) = *state;
    let (r2, c2) = goal;
    
    ((r1 as i32 - r2 as i32).abs() + (c1 as i32 - c2 as i32).abs())
}

/// Heuristic 2: Euclidean distance to goal
fn euclidean_distance_heuristic(state: &RouteState) -> i32 {
    let goal = get_goal_pos();
    let (r1, c1) = *state;
    let (r2, c2) = goal;
    
    let dr = (r1 as f64 - r2 as f64);
    let dc = (c1 as f64 - c2 as f64);
    let distance = (dr * dr + dc * dc).sqrt();
    
    (distance * 10.0) as i32 // Multiply by 10 for better granularity
}

/// Heuristic 3: Diagonal distance (Chebyshev distance)
fn diagonal_distance_heuristic(state: &RouteState) -> i32 {
    let goal = get_goal_pos();
    let (r1, c1) = *state;
    let (r2, c2) = goal;
    
    let dr = (r1 as i32 - r2 as i32).abs();
    let dc = (c1 as i32 - c2 as i32).abs();
    
    std::cmp::max(dr, dc)
}

/// Goal test: reached the goal position
fn goal_test(state: &RouteState) -> bool {
    *state == get_goal_pos()
}

/// Display the grid with current position and path
fn display_grid_with_position(pos: &RouteState) {
    let grid = get_grid();
    let start = get_start_pos();
    let goal = get_goal_pos();
    
    println!("Route Finding Grid:");
    println!("Legend: . = free, # = obstacle, S = start, G = goal, X = current");
    
    for (i, row) in grid.iter().enumerate() {
        for (j, &cell) in row.iter().enumerate() {
            let current_pos = (i, j);
            
            if current_pos == start {
                print!("S ");
            } else if current_pos == goal {
                print!("G ");
            } else if current_pos == *pos {
                print!("X ");
            } else if cell == 1 {
                print!("# ");
            } else {
                print!(". ");
            }
        }
        println!();
    }
    
    println!("Current position: {:?}", pos);
    println!("Start: {:?}, Goal: {:?}", start, goal);
    println!("Manhattan distance to goal: {}", manhattan_distance_heuristic(pos));
    println!("Euclidean distance to goal: {}", euclidean_distance_heuristic(pos));
    println!();
}

/// Display a complete path on the grid
fn display_path(path: &[RouteState]) {
    let grid = get_grid();
    let start = get_start_pos();
    let goal = get_goal_pos();
    
    println!("Route Finding - Complete Path:");
    println!("Legend: . = free, # = obstacle, S = start, G = goal, * = path");
    
    for (i, row) in grid.iter().enumerate() {
        for (j, &cell) in row.iter().enumerate() {
            let current_pos = (i, j);
            
            if current_pos == start {
                print!("S ");
            } else if current_pos == goal {
                print!("G ");
            } else if path.contains(&current_pos) {
                print!("* ");
            } else if cell == 1 {
                print!("# ");
            } else {
                print!(". ");
            }
        }
        println!();
    }
    
    println!("Path length: {} steps", path.len() - 1);
}

/// Main solver function with unified interface
pub fn solve(method: &str, plan: bool) -> Result<String, String> {
    init_grid();
    let start_state = get_start_pos();
    
    let result = match (method, plan) {
        // Configuration methods (return final state only)
        ("bfs", false) => {
            simple_search_bfs(&start_state, move_gen_4dir, goal_test, false)
                .map(|state| format!("BFS found goal position: {:?}\nManhattan distance: {}", 
                     state, manhattan_distance_heuristic(&state)))
        },
        ("dfs", false) => {
            simple_search_dfs(&start_state, move_gen_4dir, goal_test, false)
                .map(|state| format!("DFS found goal position: {:?}\nManhattan distance: {}", 
                     state, manhattan_distance_heuristic(&state)))
        },
        ("dfid", false) => {
            simple_search_dfid(&start_state, move_gen_4dir, goal_test, false)
                .map(|state| format!("DFID found goal position: {:?}\nManhattan distance: {}", 
                     state, manhattan_distance_heuristic(&state)))
        },
        ("hill_climbing", false) => {
            hill_climbing(&start_state, move_gen_4dir, goal_test, manhattan_distance_heuristic, true, false)
                .map(|state| format!("Hill Climbing found goal position: {:?}\nManhattan distance: {}", 
                     state, manhattan_distance_heuristic(&state)))
        },
        ("tabu_search", false) => {
            tabu_search(&start_state, move_gen_4dir, goal_test, manhattan_distance_heuristic, true, 50, false)
                .map(|state| format!("Tabu Search found goal position: {:?}\nManhattan distance: {}", 
                     state, manhattan_distance_heuristic(&state)))
        },
        ("vnd", false) => {
            variable_neighbourhood_descent(&start_state, vec![move_gen_4dir, move_gen_8dir], goal_test, manhattan_distance_heuristic, true, false)
                .map(|state| format!("VND found goal position: {:?}\nManhattan distance: {}", 
                     state, manhattan_distance_heuristic(&state)))
        },
        
        // Planning methods (return solution path)
        ("bfs", true) => {
            planning::simple_search_bfs(&start_state, move_gen_4dir, goal_test, false)
                .map(|path| format!("BFS found path with {} steps\nPath: {:?}", path.len() - 1, path))
        },
        ("dfs", true) => {
            planning::simple_search_dfs(&start_state, move_gen_4dir, goal_test, false)
                .map(|path| format!("DFS found path with {} steps\nPath: {:?}", path.len() - 1, path))
        },
        ("dfid", true) => {
            planning::simple_search_dfid(&start_state, move_gen_4dir, goal_test, false)
                .map(|path| format!("DFID found path with {} steps\nPath: {:?}", path.len() - 1, path))
        },
        ("best_first", true) => {
            planning::best_first_search(&start_state, move_gen_4dir, goal_test, manhattan_distance_heuristic, false)
                .map(|path| format!("Best-First Search found path with {} steps\nPath: {:?}", path.len() - 1, path))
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
    println!("=== Route Finding Problem Demo ===");
    init_grid();
    let test_state = get_start_pos();
    display_grid_with_position(&test_state);
    
    println!("Goal: Find path from start (S) to goal (G) avoiding obstacles (#)");
    
    println!("\nAvailable methods:");
    println!("- solve(\"bfs\", false) - BFS for configuration");
    println!("- solve(\"dfs\", false) - DFS for configuration");
    println!("- solve(\"dfid\", false) - Depth-First Iterative Deepening");
    println!("- solve(\"hill_climbing\", false) - Hill Climbing");
    println!("- solve(\"tabu_search\", false) - Tabu Search");
    println!("- solve(\"vnd\", false) - Variable Neighborhood Descent");
    println!("- solve(\"bfs\", true) - BFS with full path");
    println!("- solve(\"best_first\", true) - Best-First Search (A* style) with path");
}

#[cfg(test)]
mod tests {
    use super::*;
    
    #[test]
    fn test_grid_initialization() {
        init_grid();
        let grid = get_grid();
        assert_eq!(grid.len(), 8);
        assert_eq!(grid[0].len(), 8);
    }
    
    #[test]
    fn test_valid_position() {
        init_grid();
        assert!(is_valid_position(&(0, 0))); // Should be free
        assert!(!is_valid_position(&(0, 3))); // Should be obstacle
    }
    
    #[test]
    fn test_goal_test() {
        init_grid();
        let goal = get_goal_pos();
        assert!(goal_test(&goal));
        assert!(!goal_test(&(0, 0)));
    }
    
    #[test]
    fn test_heuristics() {
        init_grid();
        let start = get_start_pos();
        let goal = get_goal_pos();
        
        assert!(manhattan_distance_heuristic(&start) > 0);
        assert_eq!(manhattan_distance_heuristic(&goal), 0);
    }
}
