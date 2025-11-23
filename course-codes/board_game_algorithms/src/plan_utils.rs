#![allow(dead_code)]

/// A simple planning module for board game algorithms using heuristics.
/// 
/// This implementation is intentionally kept straightforward and educational.
/// Algorithms are not optimized for performance (e.g., no transposition tables) but focus on clarity and correctness.
pub mod planning {
    
    use std::fmt::Debug;
    use std::hash::Hash;

    /// A marker trait for nodes in search algorithms.
    /// 
    /// This trait bundles together common trait bounds required for game states:
    /// - `Eq` and `Hash`: For storing states in sets or maps (if needed).
    /// - `Clone`: To create copies of states during search.
    /// - `Debug`: For printing states during debugging.
    pub trait SearchNode: Eq + Hash + Clone + Debug {}
    impl<T: Eq + Hash + Clone + Debug> SearchNode for T {}


    // -------------------------------------------------------------------------
    // Minimax and Alpha-Beta Pruning Algorithms
    // -------------------------------------------------------------------------

    /// Result of a search algorithm containing the best score and the move that leads to it.
    #[derive(Debug, Clone)]
    pub struct SearchResult<T> {
        /// The heuristic score associated with the best move.
        pub score: i32,
        /// The best move (state) to take from the current position. 
        /// Is `None` if the current node is terminal.
        pub best_move: Option<T>,
    }

    /// MiniMax Algorithm for two-player games.
    /// 
    /// This algorithm performs a complete Depth-First Search (DFS) of the game tree to determine the optimal move.
    /// It assumes that the opponent also plays optimally (Zero-Sum Game).
    /// 
    /// # Parameters
    /// - `node`: The current game state node.
    /// - `is_max_node`: `true` if it's the Maximizing player's turn, `false` for the Minimizing player.
    /// - `successors`: A function that generates all possible next game states from the current one.
    /// - `heuristic`: A function that evaluates a state, returning a score (positive for Max, negative for Min).
    /// - `debug`: If `true`, prints debug information to stdout.
    /// - `print_node`: A helper function to visualize the node during debugging.
    /// 
    /// # Returns
    /// A `SearchResult` containing the best score and the corresponding best move.
    pub fn minimax<T: SearchNode>(
        node: T,
        is_max_node: bool,
        successors: &dyn Fn(&T, bool) -> Vec<T>,
        heuristic: &dyn Fn(&T) -> i32,
        debug: bool,
        print_node: &dyn Fn(&T),
    ) -> SearchResult<T>
    {
        // Generate all possible moves from the current state
        let children = successors(&node, is_max_node);
        
        // Base Case: Terminal node check
        // If there are no children (game over or no moves left), evaluate the current state.
        if children.is_empty() {
            if debug {
                println!("Reached terminal node");
                print_node(&node);
            }
            return SearchResult {
                score: heuristic(&node),
                best_move: None, // No move possible from terminal
            };
        }

        // Initialize best_score with worst possible values
        let mut best_score = if is_max_node { i32::MIN } else { i32::MAX };
        let mut best_move = None;

        if is_max_node {
            // Maximizing Player's Turn
            if debug {
                println!("Evaluating Max node");
                print_node(&node);
            }
            for child in children {
                // Recursively call minimax for the child (next turn is Min's)
                let result = minimax(child.clone(), false, successors, heuristic, debug, print_node);
                
                // Maximize the score
                if result.score > best_score {
                    best_score = result.score;
                    best_move = Some(child);
                }
            }
            if debug {
                println!("\tMax value for the node: {}", best_score);
            }
        } else {
            // Minimizing Player's Turn
            if debug {
                println!("Evaluating Min node");
                print_node(&node);
            }
            for child in children {
                // Recursively call minimax for the child (next turn is Max's)
                let result = minimax(child.clone(), true, successors, heuristic, debug, print_node);
                
                // Minimize the score
                if result.score < best_score {
                    best_score = result.score;
                    best_move = Some(child);
                }
            }
            if debug {
                println!("\tMin value for the node: {}", best_score);
            }
        }

        SearchResult {
            score: best_score,
            best_move,
        }
    }

    /// Alpha-Beta Pruning Algorithm for two-player games.
    /// 
    /// An optimized version of Minimax that prunes branches of the search tree that don't need to be explored.
    /// It maintains two values, `alpha` and `beta`, which represent the minimum score that the maximizing player
    /// is assured of and the maximum score that the minimizing player is assured of, respectively.
    /// 
    /// # Parameters
    /// - `node`: The current game state node.
    /// - `is_max_node`: `true` for Maximizer, `false` for Minimizer.
    /// - `alpha`: The best (highest) value found so far for the Maximizer along the path.
    /// - `beta`: The best (lowest) value found so far for the Minimizer along the path.
    /// - `successors`: Function to get list of possible game states.
    /// - `heuristic`: Heuristic evaluation function.
    /// - `debug`: Boolean to enable debug output.
    /// - `print_node`: Function to print the node for debugging.
    /// 
    /// # Returns 
    /// A `SearchResult` containing the best score and the corresponding best move.
    pub fn alpha_beta<T: SearchNode>(
        node: T,
        is_max_node: bool,
        mut alpha: i32,
        mut beta: i32,
        successors: &dyn Fn(&T, bool) -> Vec<T>,
        heuristic: &dyn Fn(&T) -> i32,
        debug: bool,
        print_node: &dyn Fn(&T),
    ) -> SearchResult<T>
    {
        let children = successors(&node, is_max_node);
        
        // Base Case: Terminal node
        if children.is_empty() {
            if debug {
                println!("Reached terminal node");
                print_node(&node);
            }
            return SearchResult {
                score: heuristic(&node),
                best_move: None,
            };
        }

        let mut best_move = None;
        // Initialize best_score
        let mut best_score = if is_max_node { i32::MIN } else { i32::MAX };

        if is_max_node {
            // Maximizing Player
            if debug {
                println!("Evaluating Max node");
                print_node(&node);
            }
            for child in children {
                let result = alpha_beta(child.clone(), false, alpha, beta, successors, heuristic, debug, print_node);
                
                if result.score > best_score {
                    best_score = result.score;
                    best_move = Some(child.clone());
                }
                
                // Update Alpha
                alpha = alpha.max(best_score);
                
                // Beta Cut-off: If alpha >= beta, the minimizer (parent node) will never choose this path
                // because they already have a better option (beta).
                if alpha >= beta {
                    if debug {
                        println!("Pruning at node");
                        print_node(&node);
                        println!("\twith alpha: {}, beta: {}", alpha, beta);
                    }
                    // Return the current best found so far (or beta)
                    return SearchResult { score: best_score, best_move: Some(child) };
                }
            }
            if debug {
                println!("\tMax value for the node: {}", best_score);
            }
            return SearchResult { score: best_score, best_move };
        } else {  
            // Minimizing Player
            if debug {
                println!("Evaluating Min node");
                print_node(&node);
            }          
            for child in children {
                let result = alpha_beta(child.clone(), true, alpha, beta, successors, heuristic, debug, print_node);
                
                if result.score < best_score {
                    best_score = result.score;
                    best_move = Some(child.clone());
                }

                // Update Beta
                beta = beta.min(best_score);
                
                // Alpha Cut-off: If beta <= alpha, the maximizer (parent node) will never choose this path.
                if alpha >= beta {
                    if debug {
                        println!("Pruning at node");
                        print_node(&node);
                        println!("\twith alpha: {}, beta: {}", alpha, beta);
                    }
                    return SearchResult { score: best_score, best_move: Some(child) };
                }
            }
            if debug {
                println!("\tMin value for the node: {}", best_score);
            }
            return SearchResult { score: best_score, best_move };
        }
    }

    /// K-Ply Minimax Algorithm for two-player games.
    /// 
    /// This algorithm performs a Depth-Limited Search (DFS) of the game tree to determine the optimal move.
    /// It searches up to a depth of `k` and then uses the heuristic function to evaluate the leaf nodes.
    /// 
    /// # Parameters
    /// - `node`: The current game state node.
    /// - `is_max_node`: `true` if it's the Maximizing player's turn, `false` for the Minimizing player.
    /// - `depth`: The maximum depth to search (k).
    /// - `successors`: A function that generates all possible next game states from the current one.
    /// - `heuristic`: A function that evaluates a state, returning a score.
    /// - `debug`: If `true`, prints debug information to stdout.
    /// - `print_node`: A helper function to visualize the node during debugging.
    /// 
    /// # Returns
    /// A `SearchResult` containing the best score and the corresponding best move.
    pub fn k_ply_minimax<T: SearchNode>(
        node: T,
        is_max_node: bool,
        depth: i32,
        successors: &dyn Fn(&T, bool) -> Vec<T>,
        heuristic: &dyn Fn(&T) -> i32,
        debug: bool,
        print_node: &dyn Fn(&T),
    ) -> SearchResult<T>
    {
        // Base Case: Depth limit reached
        if depth == 0 {
            if debug {
                println!("Reached depth limit");
                print_node(&node);
            }
            return SearchResult {
                score: heuristic(&node),
                best_move: None,
            };
        }

        // Generate all possible moves from the current state
        let children = successors(&node, is_max_node);
        
        // Base Case: Terminal node check
        if children.is_empty() {
            if debug {
                println!("Reached terminal node");
                print_node(&node);
            }
            return SearchResult {
                score: heuristic(&node),
                best_move: None,
            };
        }

        // Initialize best_score with worst possible values
        let mut best_score = if is_max_node { i32::MIN } else { i32::MAX };
        let mut best_move = None;

        if is_max_node {
            // Maximizing Player's Turn
            if debug {
                println!("Evaluating Max node at depth {}", depth);
                print_node(&node);
            }
            for child in children {
                // Recursively call k_ply_minimax for the child (next turn is Min's) with depth - 1
                let result = k_ply_minimax(child.clone(), false, depth - 1, successors, heuristic, debug, print_node);
                
                // Maximize the score
                if result.score > best_score {
                    best_score = result.score;
                    best_move = Some(child);
                }
            }
            if debug {
                println!("\tMax value for the node: {}", best_score);
            }
        } else {
            // Minimizing Player's Turn
            if debug {
                println!("Evaluating Min node at depth {}", depth);
                print_node(&node);
            }
            for child in children {
                // Recursively call k_ply_minimax for the child (next turn is Max's) with depth - 1
                let result = k_ply_minimax(child.clone(), true, depth - 1, successors, heuristic, debug, print_node);
                
                // Minimize the score
                if result.score < best_score {
                    best_score = result.score;
                    best_move = Some(child);
                }
            }
            if debug {
                println!("\tMin value for the node: {}", best_score);
            }
        }

        SearchResult {
            score: best_score,
            best_move,
        }
    }

    /// K-Ply Alpha-Beta Pruning Algorithm for two-player games.
    /// 
    /// This algorithm performs a Depth-Limited Search (DFS) with Alpha-Beta pruning.
    /// It searches up to a depth of `k` and then uses the heuristic function to evaluate the leaf nodes.
    /// 
    /// # Parameters
    /// - `node`: The current game state node.
    /// - `is_max_node`: `true` for Maximizer, `false` for Minimizer.
    /// - `depth`: The maximum depth to search (k).
    /// - `alpha`: The best (highest) value found so far for the Maximizer along the path.
    /// - `beta`: The best (lowest) value found so far for the Minimizer along the path.
    /// - `successors`: Function to get list of possible game states.
    /// - `heuristic`: Heuristic evaluation function.
    /// - `debug`: Boolean to enable debug output.
    /// - `print_node`: Function to print the node for debugging.
    /// 
    /// # Returns 
    /// A `SearchResult` containing the best score and the corresponding best move.
    pub fn k_ply_alpha_beta<T: SearchNode>(
        node: T,
        is_max_node: bool,
        depth: i32,
        mut alpha: i32,
        mut beta: i32,
        successors: &dyn Fn(&T, bool) -> Vec<T>,
        heuristic: &dyn Fn(&T) -> i32,
        debug: bool,
        print_node: &dyn Fn(&T),
    ) -> SearchResult<T>
    {
        // Base Case: Depth limit reached
        if depth == 0 {
            if debug {
                println!("Reached depth limit");
                print_node(&node);
            }
            return SearchResult {
                score: heuristic(&node),
                best_move: None,
            };
        }

        let children = successors(&node, is_max_node);
        
        // Base Case: Terminal node
        if children.is_empty() {
            if debug {
                println!("Reached terminal node");
                print_node(&node);
            }
            return SearchResult {
                score: heuristic(&node),
                best_move: None,
            };
        }

        let mut best_move = None;
        // Initialize best_score
        let mut best_score = if is_max_node { i32::MIN } else { i32::MAX };

        if is_max_node {
            // Maximizing Player
            if debug {
                println!("Evaluating Max node at depth {}", depth);
                print_node(&node);
            }
            for child in children {
                let result = k_ply_alpha_beta(child.clone(), false, depth - 1, alpha, beta, successors, heuristic, debug, print_node);
                
                if result.score > best_score {
                    best_score = result.score;
                    best_move = Some(child.clone());
                }
                
                // Update Alpha
                alpha = alpha.max(best_score);
                
                // Beta Cut-off: If alpha >= beta, the minimizer (parent node) will never choose this path
                // because they already have a better option (beta).
                if alpha >= beta {
                    if debug {
                        println!("Pruning at node");
                        print_node(&node);
                        println!("\twith alpha: {}, beta: {}", alpha, beta);
                    }
                    // Return the current best found so far (or beta)
                    return SearchResult { score: best_score, best_move: Some(child) };
                }
            }
            if debug {
                println!("\tMax value for the node: {}", best_score);
            }
            return SearchResult { score: best_score, best_move };
        } else {  
            // Minimizing Player
            if debug {
                println!("Evaluating Min node at depth {}", depth);
                print_node(&node);
            }          
            for child in children {
                let result = k_ply_alpha_beta(child.clone(), true, depth - 1, alpha, beta, successors, heuristic, debug, print_node);
                
                if result.score < best_score {
                    best_score = result.score;
                    best_move = Some(child.clone());
                }

                // Update Beta
                beta = beta.min(best_score);
                
                // Alpha Cut-off: If beta <= alpha, the maximizer (parent node) will never choose this path.
                if alpha >= beta {
                    if debug {
                        println!("Pruning at node");
                        print_node(&node);
                        println!("\twith alpha: {}, beta: {}", alpha, beta);
                    }
                    return SearchResult { score: best_score, best_move: Some(child) };
                }
            }
            if debug {
                println!("\tMin value for the node: {}", best_score);
            }
            return SearchResult { score: best_score, best_move };
        }
    }
}
