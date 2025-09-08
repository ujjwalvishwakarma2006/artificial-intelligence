#![allow(dead_code)]

mod configuration_utils;
mod planning_utils;
mod eight_puzzle;

use configuration_utils::configuration::{
    simple_search_bfs,
    simple_search_dfs,
    depth_bounded_dfs,
    simple_search_dfid
};
fn main() {
    eight_puzzle::main();
}
