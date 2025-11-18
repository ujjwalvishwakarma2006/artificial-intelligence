#![allow(dead_code)]

/// A simple planning module for A* algorithm.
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
    
    /// Reconstruct path
    /// Reconstructs the path from start to goal using parent links stored in `closed_pairs`.
    /// 
    /// - `node`: the goal node
    /// - `parent_map`: map of parent links
    fn reconstruct_path<T: SearchNode>(
        node: T, 
        parent_map: &HashMap<T, Option<T>>
    ) -> Vec<T> 
    {
        let mut path = vec![node.clone()];
        let mut parent = parent_map.get(&node).cloned().flatten();

        // Walk backwards through parent links until reaching the root
        while let Some(parent_node) = parent {
            path.push(parent_node.clone());
            parent = parent_map.get(&parent_node).cloned().flatten();
        }

        path.reverse();
        path
    }

    /// Propagate improvements
    /// Updates g and f values for the node and its descendants if a better path is found.
    /// 
    /// - `node`: the node to start propagation from
    /// - `f`: hashmap of f values
    /// - `g`: hashmap of g values
    /// - `h`: heuristic function
    /// - `k`: cost function between nodes
    /// - `parent_map`: map of parent links
    /// - `move_gen`: function to generate children of a node
    /// - `closed`: set of closed nodes
    fn propagate_improvement<T: SearchNode>(
        node: &T,
        f: &mut HashMap<T, i32>,
        g: &mut HashMap<T, i32>,
        h: fn(&T) -> i32,
        k: fn(T, T) -> i32,
        parent_map: &mut HashMap<T, Option<T>>,
        move_gen: fn(&T) -> Vec<T>,
        closed: &HashSet<T>,
        debug: bool,
    ) {
        for child in move_gen(node) {
            let child_g = g.get(&node).cloned().unwrap_or(i32::MAX) + k(node.clone(), child.clone());
            
            // If we found a better path to the child, update its g and f values
            if child_g < *g.get(&child).unwrap_or(&i32::MAX) {
                if debug {
                    println!("Propagating improvement to node: {:?}", child);
                }
                parent_map.insert(child.clone(), Some(node.clone()));
                g.insert(child.clone(), child_g);
                f.insert(child.clone(), child_g + h(&child));
                if closed.contains(&child) {
                    propagate_improvement(&child, f, g, h, k, parent_map, move_gen, closed, debug);
                }
            }
        }
    }
    

    // -------------------------------------------------------------------------
    // A* Search Algorithm
    // -------------------------------------------------------------------------

    /// A* search algorithm 
    /// Uses a mixture of Dijkstra's, Branch-and-Bound, and Greedy Best-First Search strategies.
    /// 
    /// - `start`: starting node  
    /// - `move_gen`: function to generate children of a node
    /// - `goal_test`: function to check if a node is a goal
    /// - `heuristic`: function to estimate cost from a node to the goal
    /// - `debug`: if true, prints OPEN and CLOSED lists at each step
    pub fn a_star<T: SearchNode>(
        start: &T,
        move_gen: fn(&T) -> Vec<T>, 
        goal_test: fn(&T) -> bool,
        h: fn(&T) -> i32,
        k: fn(T, T) -> i32,
        debug: bool,
    ) -> Option<Vec<T>> 
    {
        let mut open = VecDeque::new();         // OPEN list
        let mut seen = HashSet::new();          // Set of seen nodes (OPEN + CLOSED)
        let mut parent_map = HashMap::new();    // Map of parent links
        let mut closed = HashSet::new();        // CLOSED list
        let mut f = HashMap::new();             // f values for nodes
        let mut g = HashMap::new();             // g values for nodes

        seen.insert(start.clone());
        open.push_back(start.clone());
        parent_map.insert(start.clone(), None);
        g.insert(start.clone(), 0);
        f.insert(start.clone(), h(start));

        if debug {
            println!("OPEN:\t{:?}", open);
            println!("CLOSED:\t{:?}", closed);
        }

        while open.len() > 0 {

            // Get node in OPEN with lowest f value
            let node_index = open
                .iter()
                .enumerate()
                .min_by_key(|&(_, node)| f.get(node).cloned().unwrap_or(i32::MAX))
                .map(|(index, _)| index)
                .unwrap();

            let node = open.remove(node_index).unwrap();

            // A node is added to CLOSED when it is expanded, i.e., when all its children are generated
            closed.insert(node.clone());

            if goal_test(&node) {
                return Some(reconstruct_path(node, &parent_map));
            }

            for neighbour in move_gen(&node) {
                let edge_cost = k(node.clone(), neighbour.clone()); // Cost from node to neighbour
                let prev_g = g.get(&node).cloned().unwrap_or(i32::MAX); // g value of current node
                let neighbour_g = prev_g + edge_cost; // Tentative g value for neighbour

                // New node discovered
                if !seen.contains(&neighbour) {
                    seen.insert(neighbour.clone());
                    open.push_back(neighbour.clone());
                    parent_map.insert(neighbour.clone(), Some(node.clone()));
                    g.insert(neighbour.clone(), neighbour_g);
                    f.insert(neighbour.clone(), neighbour_g + h(&neighbour));
                }
                else {
                    // Node has been seen before; check for a better path
                    if neighbour_g < *g.get(&neighbour).unwrap_or(&i32::MAX) {
                        parent_map.insert(neighbour.clone(), Some(node.clone()));
                        g.insert(neighbour.clone(), neighbour_g);
                        f.insert(neighbour.clone(), neighbour_g + h(&neighbour));

                        // If the neighbour is in CLOSED, propagate the improvement
                        if closed.contains(&neighbour) {
                            if debug {
                                println!("Node {:?} in CLOSED improved, propagating...", neighbour);
                            }
                            propagate_improvement(
                                &neighbour, 
                                &mut f, 
                                &mut g, 
                                h, 
                                k, 
                                &mut parent_map, 
                                move_gen, 
                                &closed,
                                debug,
                            );
                        }
                    }
                }
            }

            if debug {
                println!("OPEN:\t{:?}", open);
                println!("CLOSED:\t{:?}", closed);
            }
        }

        None

    }

}
