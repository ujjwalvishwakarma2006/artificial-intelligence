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
    
    use std::collections::VecDeque;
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

    /// Breadth-First Search (BFS)
    /// 
    /// - Expands the shallowest unexplored node first.
    /// - Uses a queue (`pop_front`) for expansion order.
    /// - Returns the first goal node found, or `None` if not found.
    pub fn simple_search_bfs<T: SearchNode>(
        start: &T,
        move_gen: fn(&T) -> Vec<T>,
        goal_test: fn(&T) -> bool,
        debug: bool,
    ) -> Option<T>
    {
        let mut open = VecDeque::new();
        let mut seen = HashSet::new();
        seen.insert(start.clone());
        open.push_back(start.clone());

        let mut closed = VecDeque::new();

        if debug {
            println!("\tOPEN:\t{:?}", open);
            println!("\tCLOSED:\t{:?}", closed);
        }

        while let Some(current) = open.pop_front() {
            if goal_test(&current) {
                return Some(current);
            }
            closed.push_back(current.clone());

            let children = move_gen(&current);
            let new_nodes = remove_seen(children, &seen );

            // BFS → push at the back, children reversed for consistent order
            for node in new_nodes.into_iter().rev() {
                seen.insert(node.clone());
                open.push_back(node);
            }

            if debug {
                println!("\tOPEN:\t{:?}", open);
                println!("\tCLOSED:\t{:?}", closed);
            }
        }

        None
    }

    /// Depth-First Search (DFS)
    /// 
    /// - Expands the deepest unexplored node first.
    /// - Uses a stack (`pop_back`) for expansion order.
    /// - Returns the first goal node found, or `None` if not found.
    pub fn simple_search_dfs<T: SearchNode>(
        start: &T,
        move_gen: fn(&T) -> Vec<T>,
        goal_test: fn(&T) -> bool,
        debug: bool,
    ) -> Option<T>
    {
        let mut open = VecDeque::new();
        let mut seen = HashSet::new();
        seen.insert(start.clone());
        open.push_back(start.clone());

        // However, we don't require to keep the track of explored nodes
        // in this complete search module, but it is still here :-)
        let mut closed = VecDeque::new();

        if debug {
            println!("\tOPEN:\t{:?}", open);
            println!("\tCLOSED:\t{:?}", closed);
        }

        while let Some(current) = open.pop_back() {
            if goal_test(&current) {
                return Some(current);
            }
            closed.push_back(current.clone());

            let children = move_gen(&current);
            let new_nodes = remove_seen(children, &seen );

            // DFS → push at the back, children reversed for consistent order
            for node in new_nodes.into_iter().rev() {
                seen.insert(node.clone());
                open.push_back(node);
            }

            if debug {
                println!("\tOPEN:\t{:?}", open);
                println!("\tCLOSED:\t{:?}", closed);
            }
        }

        None
    }

    /// Depth-Bounded DFS
    /// 
    /// - Like DFS, but restricts search depth.
    /// - Expands nodes only if their depth is `< depthbound`.
    /// - Used inside DFID (iterative deepening).
    pub fn depth_bounded_dfs<T: SearchNode>(
        start: &T,
        move_gen: fn(&T) -> Vec<T>,
        goal_test: fn(&T) -> bool,
        depthbound: i32,
        debug: bool,
    ) -> Option<T>
    {
        let mut open = VecDeque::new();
        let mut seen = HashSet::new();
        seen.insert(start.clone());
        open.push_back((start.clone(), 0));

        let mut closed = VecDeque::new();

        if debug {
            println!("DEPTHBOUND: {}", depthbound);
            println!("\tOPEN:\t{:?}", open);
            println!("\tCLOSED:\t{:?}", closed);
        }

        while let Some((current, current_depth)) = open.pop_back() {
            if goal_test(&current) {
                return Some(current);
            }
            closed.push_back((current.clone(), current_depth));

            if current_depth < depthbound {
                let children = move_gen(&current);
                let new_nodes = remove_seen(children, &seen);

                // attach depth to each child
                let children_pairs: Vec<_> =
                    new_nodes.into_iter().map(|child| (child, current_depth)).collect();

                for (node, depth) in children_pairs.into_iter().rev() {
                    seen.insert(node.clone());
                    open.push_back((node, depth + 1));
                }
            }

            if debug {
                println!("\tOPEN:\t{:?}", open);
                println!("\tCLOSED:\t{:?}", closed);
            }
        }

        None
    }

    /// Depth-First Iterative Deepening (DFID)
    /// 
    /// - Repeatedly runs depth-bounded DFS with increasing depth limits.
    /// - Combines space-efficiency of DFS with completeness of BFS.
    pub fn simple_search_dfid<T: SearchNode>(
        start: &T,
        move_gen: fn(&T) -> Vec<T>,
        goal_test: fn(&T) -> bool,
        debug: bool,
    ) -> Option<T>
    {
        let mut depth = 0;

        loop {
            if debug {
                println!("Current depth: {}", depth);
            }

            if let Some(result) = depth_bounded_dfs(start, move_gen, goal_test, depth, debug) {
                return Some(result);
            }

            depth += 1;
        }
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