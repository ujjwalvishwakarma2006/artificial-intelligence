use crate::utils::csp::backtracking;

pub fn run_scheduling() {
    println!("--- Solving Job Scheduling ---");
    
    // Variables: 0=TaskA, 1=TaskB, 2=TaskC, 3=TaskD
    let n = 4;
    
    // Domains: Time slots 1, 2, 3, 4
    let domains: Vec<Vec<isize>> = vec![vec![1, 2, 3, 4]; n];

    // constraints[i][j] holds allowed pairs
    let mut constraints: Vec<Vec<Vec<(isize, isize)>>> = vec![vec![vec![]; n]; n];

    // --- Hardcoding Constraints ---

    // 1. Task A (0) BEFORE Task B (1) -> (A < B)
    // Valid pairs: (1,2), (1,3), (1,4), (2,3), (2,4), (3,4)
    let a_before_b = vec![
        (1, 2), (1, 3), (1, 4),
        (2, 3), (2, 4),
        (3, 4)
    ];
    constraints[0][1] = a_before_b;

    // 2. Task B (1) AFTER Task C (2) -> (C < B)
    // Note: Since backtracker assigns 0, 1, then 2, we must define constraints 
    // from earlier variables to later variables (or bidirectionally).
    // Let's define C relative to B, but since B comes before C in index, 
    // we define allowed pairs for (B, C) such that B > C.
    // Valid pairs (B, C): (2,1), (3,1), (3,2), (4,1), (4,2), (4,3)
    let b_after_c = vec![
        (2, 1), 
        (3, 1), (3, 2), 
        (4, 1), (4, 2), (4, 3)
    ];
    constraints[1][2] = b_after_c;

    // 3. Task D (3) SAME AS Task A (0) -> (A = D)
    // Valid pairs (A, D): (1,1), (2,2), (3,3), (4,4)
    let d_equals_a = vec![
        (1, 1), (2, 2), (3, 3), (4, 4)
    ];
    constraints[0][3] = d_equals_a;

    // Consistency Check (Standard Logic)
    let is_consistent = |current_assignment: &Vec<isize>, new_val: &isize| -> bool {
        let var_index_j = current_assignment.len();
        let val_j = *new_val;

        for (var_index_i, &val_i) in current_assignment.iter().enumerate() {
            // Check if constraint exists between previously assigned 'i' and current 'j'
            if !constraints[var_index_i][var_index_j].is_empty() {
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
            println!("Solution found (Time Slots):");
            println!("Task A: {}h, Task B: {}h, Task C: {}h, Task D: {}h", 
                sol[0], sol[1], sol[2], sol[3]);
        },
        None => println!("No schedule possible."),
    }
}