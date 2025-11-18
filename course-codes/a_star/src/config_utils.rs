#![allow(dead_code)]

/// A simple search module with BFS, DFS, Depth-Limited DFS, and Iterative Deepening DFS
/// along with heuristic capabilities.
/// Guided search can be performed with the help of heuristic functions.
/// A heuristic function, in this context, is a function that estimates the cost or distance
/// to the goal state from a given state.
/// 
/// This implementation is intentionally kept straightforward and educational.
/// Algorithms are not optimized for performance but focus on clarity and correctness.

pub mod configuration {
    
    // use std::collections::VecDeque;
    use std::collections::HashSet;
    // use std::collections::HashMap;
    use std::fmt::Debug;
    use std::hash::Hash;

    /// A marker trait for nodes in search algorithms
    /// Bundles together common trait bounds: `Eq + Hash + Clone + Debug`
    trait SearchNode: Eq + Hash + Clone + Debug {}
    impl<T: Eq + Hash + Clone + Debug> SearchNode for T {}

    /// Remove nodes that are already present in either `open` or `closed`.
    /// This ensures we don't revisit states that are already discovered.
    fn remove_seen<T: SearchNode>(
        node_list: Vec<T>, 
        seen_set: &HashSet<T>
    ) -> Vec<T> 
    {
        node_list
            .into_iter()
            .filter(|node| {
                !seen_set.contains(node)
            })
            .collect()
    }

    /// Hill Climbing
    ///
    /// - `minimize`: if true, looks for lower heuristic values (e.g., distance to goal);
    ///               if false, looks for higher heuristic values (e.g., utility).
    pub fn hill_climbing<T: SearchNode>(
        start: &T,
        move_gen: fn(&T) -> Vec<T>, 
        goal_test: fn(&T) -> bool,
        heuristic: fn(&T) -> i32,
        minimize: bool,
        debug: bool,
    ) -> Option<T> 
    {
        let mut best_node = start.clone();
        if debug {
            println!("Current node: {:?} with heuristic: {}", best_node, heuristic(&best_node));
        }

        loop {
            if goal_test(&best_node) {
                if debug {
                    println!("Goal reached: {:?}", best_node);
                }
                return Some(best_node);
            }

            let children = move_gen(&best_node);

            // Find the child with the best heuristic value
            let next_node = if minimize {
                children.into_iter().min_by_key(|child| heuristic(child))
            } else {
                children.into_iter().max_by_key(|child| heuristic(child))
            };

            match next_node {
                Some(ref node) if minimize && heuristic(&node) < heuristic(&best_node) => {
                    best_node = node.clone();
                },
                Some(ref node) if !minimize && heuristic(&node) > heuristic(&best_node) => {
                    best_node = node.clone();
                },
                _ => {
                    // No better child found, return current best
                    if debug {
                        println!("No better child found. Stopping at: {:?}", best_node);
                    }
                    break;
                }
            }

            if debug {
                println!("Current node: {:?} with heuristic: {}", best_node, heuristic(&best_node));
            }
        }

        Some(best_node)
    }

    /// Variable Neighbourhood Descent (VND)
    /// Tries multiple neighborhood structures to escape local optima.
    /// 
    /// - `move_gen`: a vector of different neighborhood functions to explore.
    pub fn variable_neighbourhood_descent<T: SearchNode>(
        start: &T,
        move_gen: Vec<fn(&T) -> Vec<T>>, 
        goal_test: fn(&T) -> bool,
        heuristic: fn(&T) -> i32,
        minimize: bool,
        debug: bool,
    ) -> Option<T> 
    {
        let mut node = start.clone();
        let n = move_gen.len();

        for i in 0..n {
            println!("using move_gen[{}]", i);
            if debug {
                println!("Current node before Hill Climbing: {:?} with heuristic: {}", node, heuristic(&node));
            }
            if let Some(new_node) = hill_climbing(&node, move_gen[i], goal_test, heuristic, minimize, debug) {
                node = new_node;
            } else {
                // Handle the case where hill climbing doesn't improve
                break;
            }
        }

        Some(node)
    }
    
    /// Tabu Search
    /// Similar to hill climbing but when there are no better choices, 
    /// instead of terminating as HillClimbing would, 
    /// it gives in to its explorative tendency to continue searching.
    /// 
    /// - `iterations`: number of iterations to perform.
    pub fn tabu_search<T: SearchNode>(
        start: &T,
        move_gen: fn(&T) -> Vec<T>,
        goal_test: fn(&T) -> bool,
        heuristic: fn(&T) -> i32,
        minimize: bool,
        iterations: i32,
        debug: bool,
    ) -> Option<T> 
    {
        let iterations = iterations as usize;
        let mut node = start.clone();
        let mut best_node = start.clone();
        let mut tabu_list = HashSet::new();
        tabu_list.insert(node.clone());

        if debug {
            println!("{:?} heuristic: {}", node, heuristic(&node));
        }

        for _ in 0..iterations {
            if goal_test(&best_node) {
                if debug {
                    println!("Goal reached: {:?}", best_node);
                }
                return Some(best_node);
            }

            let children = move_gen(&node); 
            let allowed_nodes = remove_seen(children, &tabu_list);
            if allowed_nodes.is_empty() {
                break;
            }

            if minimize {
                if let Some(next_node) = allowed_nodes.into_iter().min_by_key(|child| heuristic(child)) {
                    node = next_node;
                }
                if heuristic(&node) < heuristic(&best_node) {
                    best_node = node.clone();
                }
            } else {
                if let Some(next_node) = allowed_nodes.into_iter().max_by_key(|child| heuristic(child)) {
                    node = next_node;
                }
                if heuristic(&node) > heuristic(&best_node) {
                    best_node = node.clone();
                }
            }

            tabu_list.insert(node.clone());
        }

        if debug {
            println!("{:?} heuristic: {}", node, heuristic(&node));
        }

        Some(best_node)
    }

    /// Iterative Hill Climbing
    /// Repeatedly applies hill climbing from different random start states.
    /// 
    /// - `start_nodes`: a vector of different starting nodes to try.
    pub fn iterative_hill_climbing<T: SearchNode>(
        start_nodes: &Vec<T>,
        move_gen: fn(&T) -> Vec<T>,
        goal_test: fn(&T) -> bool,
        heuristic: fn(&T) -> i32,
        minimize: bool,
        debug: bool,
    ) -> Option<T> 
    {
        assert!(!start_nodes.is_empty(), "start_nodes cannot be empty");
        let mut best_node = start_nodes[0].clone();
        let mut best_heuristic = heuristic(&best_node);

        for start in start_nodes {
            if debug {
                println!("Starting new Hill Climbing from: {:?} with heuristic: {}", start, heuristic(start));
            }
            if let Some(current_best) = hill_climbing(start, move_gen, goal_test, heuristic, minimize, debug) {
                let current_best_heuristic = heuristic(&current_best);
                if minimize {
                    if current_best_heuristic < best_heuristic {
                        best_node = current_best;
                        best_heuristic = current_best_heuristic;
                    }
                } else {
                    if current_best_heuristic > best_heuristic {
                        best_node = current_best;
                        best_heuristic = current_best_heuristic;
                    }
                }
            }
        }

        Some(best_node)
    }

    pub fn beam_search<T: SearchNode>(
        start_node: &T,
        move_gen: fn(&T) -> Vec<T>,
        goal_test: fn(&T) -> bool,
        heuristic: fn(&T) -> i32,
        minimize: bool,
        beam_width: usize,
        debug: bool,
    ) -> Option<T> 
    {
        // assert!(start_node.is_some(), "start_node cannot be None");
        // assert!(beam_width > 0, "beam_width must be greater than 0");

        let mut open = vec![start_node.clone()];

        if debug {
            println!("Initial beam (size={}): {:?}", open.len(), open);
        }

        loop {
            let mut all_children = Vec::new();
            for node in &open {
                if goal_test(node) {
                    return Some(node.clone());
                }
                let children = move_gen(node);
                all_children.extend(children);
            }

            if all_children.is_empty() {
                break; // No more nodes to explore
            }

            // Select the best `beam_width` nodes based on the heuristic
            if minimize {
                all_children.sort_by_key(|node| heuristic(node));
            } else {
                all_children.sort_by_key(|node| -heuristic(node));
            }

            open = all_children.into_iter().take(beam_width).collect();

            if debug {
                println!("New beam (size={}): {:?}", open.len(), open);
            }
        }

        None
    }
}