mod utils;
pub mod problems {
    pub mod n_queens;
    pub mod map_coloring;
    pub mod scheduling;
}

fn main() {
    // problems::n_queens::run_n_queens();
    problems::map_coloring::run_map_coloring();
    problems::scheduling::run_scheduling();
}