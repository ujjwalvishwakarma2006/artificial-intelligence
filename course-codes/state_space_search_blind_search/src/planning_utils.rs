/// A simple planning module with BFS, DFS, Depth-Limited DFS, and Iterative Deepening DFS.
/// 
/// This implementation is intentionally kept straightforward and educational.
/// Algorithms are not optimized for performance but focus on clarity and correctness.

pub mod planning {
    
    use std::collections::VecDeque;
    use std::collections::HashSet;
    use std::collections::HashMap;
    use std::fmt::Debug;
    use std::hash::Hash;

    /// A marker trait for nodes in search algorithms
    /// Bundles together common trait bounds: `Eq + Hash + Clone + Debug`
    trait SearchNode: Eq + Hash + Clone + Debug {}
    impl<T: Eq + Hash + Clone + Debug> SearchNode for T {}

    // -------------------------------------------------------------------------
    // Helper functions
    // -------------------------------------------------------------------------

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

    /// Reconstruct the path from start to goal using parent links stored in `closed_pairs`.
    fn reconstruct_path<T: SearchNode>(
        node_pair: (T, Option<T>), 
        closed_set: &HashMap<T, Option<T>>
    ) -> Vec<T> 
    {
        let (node, mut parent) = node_pair;
        let mut path = vec![node];

        // Walk backwards through parent links until reaching the root
        while let Some(parent_node) = parent {
            path.push(parent_node.clone());

            parent = closed_set.get(&parent_node).cloned().flatten();
        }

        path.reverse();
        path
    }

    // -------------------------------------------------------------------------
    // Public search algorithms
    // -------------------------------------------------------------------------

    /// Breadth-First Search (BFS).
    ///
    /// - `start`: starting node  
    /// - `move_gen`: function to generate children of a node  
    /// - `goal_test`: function to check if a node is a goal  
    /// - `debug`: if true, prints OPEN and CLOSED lists at each step
    pub fn simple_search_bfs<T: SearchNode>(
        start: &T,
        move_gen: fn(&T) -> Vec<T>, 
        goal_test: fn(&T) -> bool,
        debug: bool,
    ) -> Option<Vec<T>> 
    {
        let mut open = VecDeque::new();
        let mut seen = HashSet::new();
        seen.insert(start.clone());
        open.push_back((start.clone(), None));
        
        let mut closed_map = HashMap::new();

        if debug {
            println!("OPEN:\t{:?}", open);
            println!("CLOSED:\t{:?}", closed_map);
        }

        while let Some((current, parent)) = open.pop_front() {
            if goal_test(&current) {
                return Some(reconstruct_path((current, parent), &closed_map));
            }

            closed_map.insert(current.clone(), parent.clone());

            let children = move_gen(&current);
            let new_nodes = remove_seen(children, &seen);

            for node in new_nodes {
                seen.insert(node.clone());
                open.push_back((node, Some(current.clone())));
            }

            if debug {
                println!("OPEN\t[{}]:\t{:?}", open.len(), open);
                println!("CLOSED\t[{}]:\t{:?}", closed_map.len(), closed_map);
            }
        }
        
        None
    }

    /// Depth-First Search (DFS).
    pub fn simple_search_dfs<T: SearchNode>(
        start: &T,
        move_gen: fn(&T) -> Vec<T>, 
        goal_test: fn(&T) -> bool,
        debug: bool,
    ) -> Option<Vec<T>> 
    {
        let mut open = VecDeque::new();
        let mut seen = HashSet::new();
        seen.insert(start.clone());
        open.push_back((start.clone(), None));

        let mut closed_map = HashMap::new();


        if debug {
            println!("OPEN:\t{:?}", open);
            println!("CLOSED:\t{:?}", closed_map);
        }

        while let Some((current, parent)) = open.pop_back() {
            if goal_test(&current) {
                return Some(reconstruct_path((current, parent), &closed_map));
            }

            closed_map.insert(current.clone(), parent.clone());

            let children = move_gen(&current);
            let new_nodes = remove_seen(children, &seen);

            for node in new_nodes {
                seen.insert(node.clone());
                open.push_back((node, Some(current.clone())));
            }

            if debug {
                println!("OPEN\t[{}]:\t{:?}", open.len(), open);
                println!("CLOSED\t[{}]:\t{:?}", closed_map.len(), closed_map);
            }
        }
        
        None
    }

    /// Depth-Limited DFS (helper for DFID).
    fn depth_bounded_dfs<T: SearchNode>(
        start: &T,
        move_gen: fn(&T) -> Vec<T>,
        goal_test: fn(&T) -> bool,
        depth_bound: i32,
        debug: bool,
    ) -> Option<Vec<T>> 
    {
        let mut open = VecDeque::new();
        let mut seen = HashSet::new();
        seen.insert(start.clone());
        open.push_back((start.clone(), None, 0));

        let mut closed_map = HashMap::new();

        if debug {
            println!("DEPTH BOUND: {}", depth_bound);
            println!("OPEN:\t{:?}", open);
            println!("CLOSED:\t{:?}", closed_map);
        }

        while let Some((current, parent, depth)) = open.pop_back() {
            if goal_test(&current) {
                return Some(reconstruct_path((current, parent), &closed_map));
            }

            closed_map.insert(current.clone(), parent.clone());

            if depth < depth_bound {
                let children = move_gen(&current);
                let new_nodes = remove_seen(children, &seen);

                for node in new_nodes {
                    seen.insert(node.clone());
                    open.push_back((node, Some(current.clone()), depth + 1));
                }
            }

            if debug {
                println!("OPEN\t[{}]:\t{:?}", open.len(), open);
                println!("CLOSED\t[{}]:\t{:?}", closed_map.len(), closed_map);
            }
        }

        None
    }

    /// Iterative Deepening DFS (DFID).
    ///
    /// Repeatedly applies depth-limited DFS with increasing depth bounds
    /// until the goal is found.
    pub fn simple_search_dfid<T: SearchNode>(
        start: &T,
        move_gen: fn(&T) -> Vec<T>,
        goal_test: fn(&T) -> bool,
        debug: bool,
    ) -> Option<Vec<T>> 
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
