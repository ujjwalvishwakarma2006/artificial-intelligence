use crate::plan_utils::planning::k_ply_alpha_beta;

/// A state in the game of Nim.
/// Represents a set of piles, where each number is the count of objects in that pile.
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub struct NimState {
    pub piles: Vec<i32>,
}

impl NimState {
    pub fn new(piles: Vec<i32>) -> Self {
        NimState { piles }
    }

    /// Checks if the game is over (all piles are empty).
    pub fn is_terminal(&self) -> bool {
        self.piles.iter().all(|&count| count == 0)
    }
}

pub fn demo_nim() {
    println!("--- NIM Game (Alpha-Beta) ---");
    // Initial state: 3 piles with 3, 4, and 5 items
    let start_node = NimState::new(vec![3, 4, 5]);

    // SUCCESSORS FUNCTION
    // Generates all possible moves: select a pile > 0, and remove 1 to N items.
    let successors = |state: &NimState, _is_max: bool| -> Vec<NimState> {
        let mut children = Vec::new();
        for (i, &count) in state.piles.iter().enumerate() {
            // We can remove anywhere from 1 item to 'count' items
            for remove in 1..=count {
                let mut new_piles = state.piles.clone();
                new_piles[i] -= remove;
                // Sort piles to reduce state space (symmetry breaking) - optional but efficient
                new_piles.sort(); 
                children.push(NimState { piles: new_piles });
            }
        }
        children
    };

    // HEURISTIC FUNCTION
    // Simple heuristic: 
    // If it's a terminal state, the PREVIOUS player took the last object.
    // In standard play (Normal Play Convention), the last one to move wins.
    // So if I am evaluating a node and it is empty, I (the current player) have lost.
    let heuristic = |state: &NimState| -> i32 {
        if state.is_terminal() {
            // This node is terminal, meaning previous player cleared the board.
            // Current player has no moves -> Loss.
            return -100; 
        }
        // Very basic heuristic for non-terminal: XOR sum (Nim-Sum).
        // If XOR sum != 0, it's a winning position for the player whose turn it is.
        let nim_sum = state.piles.iter().fold(0, |acc, &x| acc ^ x);
        if nim_sum != 0 { 10 } else { -10 }
    };

    let print_node = |state: &NimState| {
        println!("Piles: {:?}", state.piles);
    };

    let result = k_ply_alpha_beta(
        start_node,
        true, // Max player starts
        5,    // Depth
        i32::MIN,
        i32::MAX,
        &successors,
        &heuristic,
        false, // Debug on
        &print_node,
    );

    println!("Best Move for Nim: {:?}", result.best_move);
    println!("Expected Score: {}", result.score);
}