mod plan_utils;
mod config_utils;
pub mod problems {
    pub mod eight_puzzle;
    pub mod travelling_salesman;
    pub mod n_queens;
    pub mod sat_problem;
}

fn main() {
    // eight_puzzle::main();
    problems::travelling_salesman::main();
    // problems::n_queens::main();
    // problems::sat_problem::main();
} 