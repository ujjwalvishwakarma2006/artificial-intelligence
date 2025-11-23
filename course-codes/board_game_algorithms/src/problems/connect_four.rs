use crate::plan_utils::planning::k_ply_alpha_beta;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Player {
    Red,    // Maximizing Player
    Yellow, // Minimizing Player
}

/// A simplified 4x5 Connect Four board.
/// 4 Rows, 5 Columns.
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub struct ConnectState {
    pub grid: Vec<Vec<Option<Player>>>, // grid[row][col]
    pub rows: usize,
    pub cols: usize,
}

impl ConnectState {
    pub fn new() -> Self {
        ConnectState {
            rows: 4,
            cols: 5,
            grid: vec![vec![None; 5]; 4],
        }
    }

    // Helper to visualize board
    pub fn pretty_print(&self) {
        println!("  0 1 2 3 4");
        for r in 0..self.rows {
            print!("| ");
            for c in 0..self.cols {
                match self.grid[r][c] {
                    Some(Player::Red) => print!("R "),
                    Some(Player::Yellow) => print!("Y "),
                    None => print!(". "),
                }
            }
            println!("|");
        }
        println!("  ---------");
    }

    pub fn is_full(&self) -> bool {
        // If top row is full, board is likely full
        (0..self.cols).all(|c| self.grid[0][c].is_some())
    }

    // Check for N in a row
    pub fn check_win(&self, player: Player) -> bool {
        // Horizontal
        for r in 0..self.rows {
            for c in 0..self.cols - 3 {
                if self.grid[r][c] == Some(player) &&
                   self.grid[r][c+1] == Some(player) &&
                   self.grid[r][c+2] == Some(player) &&
                   self.grid[r][c+3] == Some(player) { return true; }
            }
        }
        // Vertical
        for r in 0..self.rows - 3 {
            for c in 0..self.cols {
                if self.grid[r][c] == Some(player) &&
                   self.grid[r+1][c] == Some(player) &&
                   self.grid[r+2][c] == Some(player) &&
                   self.grid[r+3][c] == Some(player) { return true; }
            }
        }
        // Diagonal Down-Right
        for r in 0..self.rows - 3 {
            for c in 0..self.cols - 3 {
                if self.grid[r][c] == Some(player) &&
                   self.grid[r+1][c+1] == Some(player) &&
                   self.grid[r+2][c+2] == Some(player) &&
                   self.grid[r+3][c+3] == Some(player) { return true; }
            }
        }
        // Diagonal Up-Right
        for r in 3..self.rows {
            for c in 0..self.cols - 3 {
                if self.grid[r][c] == Some(player) &&
                   self.grid[r-1][c+1] == Some(player) &&
                   self.grid[r-2][c+2] == Some(player) &&
                   self.grid[r-3][c+3] == Some(player) { return true; }
            }
        }
        false
    }
}

pub fn demo_connect_four() {
    println!("--- Mini-Connect 4 (K-Ply Alpha-Beta) ---");
    let start_node = ConnectState::new();

    // SUCCESSORS FUNCTION
    // Applies Gravity: Finds the lowest empty spot in each column.
    let successors = |state: &ConnectState, is_max: bool| -> Vec<ConnectState> {
        let mut children = Vec::new();
        let player = if is_max { Player::Red } else { Player::Yellow };

        if state.check_win(Player::Red) || state.check_win(Player::Yellow) {
            return children; // Game over, no moves
        }

        for c in 0..state.cols {
            // Find lowest empty row in this column
            // We iterate from bottom (rows-1) up to 0
            for r in (0..state.rows).rev() {
                if state.grid[r][c].is_none() {
                    let mut new_state = state.clone();
                    new_state.grid[r][c] = Some(player);
                    children.push(new_state);
                    break; // Token placed, move to next column
                }
            }
        }
        children
    };

    // HEURISTIC FUNCTION
    // Evaluates the board state.
    // High Score = Good for Red (Max). Low Score = Good for Yellow (Min).
    let heuristic = |state: &ConnectState| -> i32 {
        if state.check_win(Player::Red) {
            return 1000;
        }
        if state.check_win(Player::Yellow) {
            return -1000;
        }
        
        // Simple strategic heuristic: Control center columns
        let mut score = 0;
        let center_col = state.cols / 2;
        for r in 0..state.rows {
            if state.grid[r][center_col] == Some(Player::Red) { score += 5; }
            if state.grid[r][center_col] == Some(Player::Yellow) { score -= 5; }
        }
        score
    };

    let print_node = |state: &ConnectState| {
        state.pretty_print();
    };

    // Search Depth of 4 plies
    let result = k_ply_alpha_beta(
        start_node,
        true, // Red starts
        4,    // Depth
        i32::MIN,
        i32::MAX,
        &successors,
        &heuristic,
        false, // Debug off for cleaner output (turn on if needed)
        &print_node,
    );

    println!("Search Complete.");
    println!("Best Score: {}", result.score);
    if let Some(move_state) = result.best_move {
        println!("Best Move State:");
        move_state.pretty_print();
    } else {
        println!("No move found.");
    }
}