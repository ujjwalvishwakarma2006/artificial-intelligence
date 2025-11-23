#![allow(dead_code)]

pub mod csp {
    use std::fmt::Debug;
    use std::hash::Hash;

    // Marker trait for search nodes
    pub trait SearchNode: Eq + Hash + Clone + Debug {}
    impl<T: Eq + Hash + Clone + Debug> SearchNode for T {}

    /// SelectValue function based on Lecture Pseudocode
    ///
    /// Corresponds to: ai <- SelectValue(D'i, A, C)
    ///
    /// # Arguments
    /// * `working_domain` - A mutable reference to D'i (the remaining values for this variable).
    /// * `assignment` - The current assignment A.
    /// * `consistent` - The consistency check function C.
    ///
    /// # Returns
    /// * `Option<T>` - Some(ai) if consistent value found, None if domain exhausted.
    fn select_value<T, F>(
        working_domain: &mut Vec<T>,
        assignment: &Vec<T>,
        consistent: &F,
    ) -> Option<T>
    where
        T: SearchNode,
        F: Fn(&Vec<T>, &T) -> bool,
    {
        // While D'i is not empty
        while let Some(ai) = working_domain.pop() {
            // Check consistency: Consistent(ai : A)
            // Note: We pass 'ai' and 'A' separately to avoid cloning 'A' repeatedly
            if consistent(assignment, &ai) {
                return Some(ai);
            }
        }
        None
    }

    /// Iterative Backtracking Algorithm
    ///
    /// Matches the pseudocode: Backtracking(X, D, C)
    ///
    /// # Arguments
    /// * `original_domains` - The initial set of domains D.
    /// * `consistent` - The constraint checking function C.
    pub fn backtracking<T, F>(
        original_domains: Vec<Vec<T>>,
        consistent: F,
    ) -> Option<Vec<T>>
    where
        T: SearchNode,
        F: Fn(&Vec<T>, &T) -> bool,
    {
        let n = original_domains.len();
        
        let mut assignment: Vec<T> = Vec::new();
        
        let mut i: usize = 0;

        let mut working_domains: Vec<Vec<T>> = vec![vec![]; n];
        if n > 0 {
            working_domains[0] = original_domains[0].clone();
        }

        // while 1 <= i <= N (In Rust: 0 <= i < n)
        // We use a simplified loop structure that handles the i decrement logic safely
        loop {
            // ai <- SelectValue(D'i, A, C)
            let ai = select_value(&mut working_domains[i], &assignment, &consistent);

            match ai {
                None => {
                    if i == 0 {
                        // If we are at the first variable and have no values left, no solution exists.
                        return None;
                    }

                    i -= 1;
                    
                    assignment.pop();                    
                }
                Some(val) => {
                    assignment.push(val);

                    i += 1;

                    // if i <= N (Check if we found solution or need to proceed)
                    if i == n {
                        return Some(assignment);
                    } else {
                        working_domains[i] = original_domains[i].clone();
                    }
                }
            }
        }
    }
}