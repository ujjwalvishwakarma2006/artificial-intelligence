// Utility (general purpose) modules
mod configuration_utils;
mod planning_utils;

// Problem-specific modules
mod eight_puzzle;
mod map_colouring;
mod n_queens;
mod river_crossing;
mod route_finding;
// mod sat;
mod tsp;
mod water_jug;

fn main() {
    println!("Hello, world!");

    eight_puzzle::main();
}
