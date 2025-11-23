/// Main entry point for the Board Game Algorithms project.
/// 
/// This project demonstrates various adversarial search algorithms (Minimax, Alpha-Beta Pruning)
/// applied to board games like Tic-Tac-Toe.
/// 
/// # Modules
/// - `plan_utils`: Contains the core search algorithms.
/// - `problems`: Contains specific game implementations (e.g., Tic-Tac-Toe).

mod plan_utils;
pub mod problems {
    pub mod tic_tac_toe;
    pub mod nim;
    pub mod connect_four;
}

fn main() {
    // Run the Tic-Tac-Toe demonstration and benchmark
    // problems::tic_tac_toe::demo();
    // problems::tic_tac_toe::demo_k_ply();
    // problems::nim::demo_nim();
    problems::connect_four::demo_connect_four();
    println!();
} 