use crate::utils::csp::backtracking;

pub fn run_n_queens() {
    let n = 4;
    
    // 2. D is a set of domains
    // Using simple integers 0..3 for the column positions
    let domains: Vec<Vec<isize>> = vec![
        vec![0, 1, 2, 3], 
        vec![0, 1, 2, 3], 
        vec![0, 1, 2, 3], 
        vec![0, 1, 2, 3], 
    ];

    // 3. C is a set of constraints
    // We hardcode the "Binary Constraints" (R_ij) which represent allowed pairs.
    // constraints[i][j] contains the list of valid (val_i, val_j) tuples.
    let mut constraints: Vec<Vec<Vec<(isize, isize)>>> = vec![vec![vec![]; n]; n];

    // --- Hardcoded Constraints for 4-Queens ---

    // Constraints between Row 0 and Row 1
    constraints[0][1] = vec![
        (0, 2), (0, 3), (1, 3), (2, 0), (3, 0), (3, 1)
    ];

    // Constraints between Row 0 and Row 2
    constraints[0][2] = vec![
        (0, 1), (0, 3), (1, 0), (1, 2), (2, 1), (2, 3), (3, 0), (3, 2)
    ];

    // Constraints between Row 0 and Row 3
    constraints[0][3] = vec![
        (0, 1), (0, 2), (1, 0), (1, 2), (1, 3), (2, 0), (2, 1), (2, 3), (3, 1), (3, 2)
    ];

    // Constraints between Row 1 and Row 2 (Same logic as 0->1)
    constraints[1][2] = vec![
        (0, 2), (0, 3), (1, 3), (2, 0), (3, 0), (3, 1)
    ];

    // Constraints between Row 1 and Row 3 (Same logic as 0->2)
    constraints[1][3] = vec![
        (0, 1), (0, 3), (1, 0), (1, 2), (2, 1), (2, 3), (3, 0), (3, 2)
    ];

    // Constraints between Row 2 and Row 3 (Same logic as 0->1)
    constraints[2][3] = vec![
        (0, 2), (0, 3), (1, 3), (2, 0), (3, 0), (3, 1)
    ];

    // Function to check consistency
    // Matches logic: Consistent(ai : A)
    let is_consistent = |current_assignment: &Vec<isize>, new_val: &isize| -> bool {
        let var_index_j = current_assignment.len(); // This is the variable we are assigning now
        let val_j = *new_val;

        // Check against all previously assigned variables (x_0 to x_{j-1})
        for (var_index_i, &val_i) in current_assignment.iter().enumerate() {
            // Retrieve the allowed pairs from the hardcoded constraints
            let allowed_pairs = &constraints[var_index_i][var_index_j];
            
            // If the pair (val_i, val_j) is NOT in the allowed list, it's a violation
            if !allowed_pairs.contains(&(val_i, val_j)) {
                return false;
            }
        }
        true
    };

    println!("Starting 4-Queens CSP Backtracking...");
    
    let solution = backtracking(domains, is_consistent);
    
    match solution {
        Some(sol) => {
            println!("Solution found: {:?}", sol);
        },
        None => {
            println!("No solution found.");
        }
    }
}