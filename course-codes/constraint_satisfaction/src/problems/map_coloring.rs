use crate::utils::csp::backtracking;

pub fn run_map_coloring() {
    println!("--- Solving Map Coloring (Australia) ---");

    // Variables Mapping:
    // 0: WA, 1: NT, 2: SA, 3: Q, 4: NSW, 5: V, 6: T
    let n = 7; 

    // Domains: 0=Red, 1=Green, 2=Blue
    let domains: Vec<Vec<isize>> = vec![vec![0, 1, 2]; n];

    // constraints[i][j] will store valid pairs (val_i, val_j)
    let mut constraints: Vec<Vec<Vec<(isize, isize)>>> = vec![vec![vec![]; n]; n];

    // Helper to generate "Not Equal" valid pairs for 3 colors
    // Valid pairs: (0,1), (0,2), (1,0), (1,2), (2,0), (2,1)
    let not_equal_pairs = vec![
        (0, 1), (0, 2), 
        (1, 0), (1, 2), 
        (2, 0), (2, 1)
    ];

    // --- Hardcoding the Topology of Australia ---
    
    // WA (0) touches NT (1) and SA (2)
    constraints[0][1] = not_equal_pairs.clone();
    constraints[0][2] = not_equal_pairs.clone();

    // NT (1) touches WA(0), SA(2), Q(3)
    constraints[1][0] = not_equal_pairs.clone();
    constraints[1][2] = not_equal_pairs.clone();
    constraints[1][3] = not_equal_pairs.clone();

    // SA (2) touches WA(0), NT(1), Q(3), NSW(4), V(5)
    constraints[2][0] = not_equal_pairs.clone();
    constraints[2][1] = not_equal_pairs.clone();
    constraints[2][3] = not_equal_pairs.clone();
    constraints[2][4] = not_equal_pairs.clone();
    constraints[2][5] = not_equal_pairs.clone();

    // Q (3) touches NT(1), SA(2), NSW(4)
    constraints[3][1] = not_equal_pairs.clone();
    constraints[3][2] = not_equal_pairs.clone();
    constraints[3][4] = not_equal_pairs.clone();

    // NSW (4) touches SA(2), Q(3), V(5)
    constraints[4][2] = not_equal_pairs.clone();
    constraints[4][3] = not_equal_pairs.clone();
    constraints[4][5] = not_equal_pairs.clone();

    // V (5) touches SA(2), NSW(4)
    constraints[5][2] = not_equal_pairs.clone();
    constraints[5][4] = not_equal_pairs.clone();

    // T (6) is an island. It has no constraints with others.
    // We leave constraints[6] empty (implicitly allows anything).

    // Consistency Check
    let is_consistent = |current_assignment: &Vec<isize>, new_val: &isize| -> bool {
        let var_index_j = current_assignment.len();
        let val_j = *new_val;

        for (var_index_i, &val_i) in current_assignment.iter().enumerate() {
            // If there are defined constraints between i and j
            if !constraints[var_index_i][var_index_j].is_empty() {
                // If the specific pair (val_i, val_j) is not in the list, return false
                if !constraints[var_index_i][var_index_j].contains(&(val_i, val_j)) {
                    return false;
                }
            }
        }
        true
    };

    let solution = backtracking(domains, is_consistent);

    match solution {
        Some(sol) => {
            println!("Solution found (Colors 0,1,2):");
            println!("WA: {}, NT: {}, SA: {}, Q: {}, NSW: {}, V: {}, T: {}", 
                sol[0], sol[1], sol[2], sol[3], sol[4], sol[5], sol[6]);
        },
        None => println!("No solution found."),
    }
}