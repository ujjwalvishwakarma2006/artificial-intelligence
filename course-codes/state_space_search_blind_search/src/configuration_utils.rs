/// A simple search module with BFS, DFS, Depth-Limited DFS, and Iterative Deepening DFS.
/// 
/// This implementation is intentionally kept straightforward and educational.
/// Algorithms are not optimized for performance but focus on clarity and correctness.

pub mod configuration {
    
    use std::collections::VecDeque;
    use std::collections::HashSet;
    use std::collections::HashMap;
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

        while let Some((current, current_depth)) = open.pop_front() {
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
}
