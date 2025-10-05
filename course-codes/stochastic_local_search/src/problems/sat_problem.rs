#![allow(dead_code)]
//! Simple SAT solver using informed search algorithms.
//!
//! - The SAT problem is represented as a 2D matrix of integers.
//! - Each row represents a clause (disjunction of literals).
//! - Each literal is encoded as:
//!   - `1`  → variable (positive literal)
//!   - `-1` → negation (negative literal)
//!   - `0`  → variable not present in the clause

use crate::config_utils::configuration;
use crate::plan_utils::planning;
use rand::Rng;

type SATState = Vec<i32>; // Each variable can be -1 (false) or 1 (true)

/// Static SAT problem definition.
/// Each row is a clause, each column is a variable position.
/// A moderately complex, satisfiable 3-SAT problem instance.
/// 8 variables, 22 clauses.
/// Designed to have a non-obvious solution to test heuristic search algorithms.
static SAT_PROBLEM: [[i32; 8]; 22] = [
    // These clauses create interdependencies between variables
    [1, 1, -1, 0, 0, 0, 0, 0],    // (x1 ∨ x2 ∨ ¬x3)
    [-1, -1, 0, 1, 0, 0, 0, 0],   // (¬x1 ∨ ¬x2 ∨ x4)
    [0, 0, 1, -1, 1, 0, 0, 0],    // (x3 ∨ ¬x4 ∨ x5)
    [0, 0, 0, 1, -1, 1, 0, 0],    // (x4 ∨ ¬x5 ∨ x6)
    [0, 0, 0, 0, 1, -1, 1, 0],    // (x5 ∨ ¬x6 ∨ x7)
    [0, 0, 0, 0, 0, 1, -1, 1],    // (x6 ∨ ¬x7 ∨ x8)
    [1, 0, 0, 0, 0, 0, 0, -1],    // (x1 ∨ ¬x8) - Links the beginning and end

    // Clauses that push away from simple "all true" or "all false" solutions
    [1, 0, 1, 0, 1, 0, 0, 0],    // (x1 ∨ x3 ∨ x5)
    [0, -1, 0, -1, 0, -1, 0, 0],  // (¬x2 ∨ ¬x4 ∨ ¬x6)
    [0, 0, 0, 0, 1, 1, 1, 0],    // (x5 ∨ x6 ∨ x7)
    [0, 0, -1, 0, 0, 0, -1, -1], // (¬x3 ∨ ¬x7 ∨ ¬x8)

    // Additional clauses to create a more rugged landscape
    [-1, 0, 1, 0, 0, -1, 0, 0],   // (¬x1 ∨ x3 ∨ ¬x6)
    [0, 1, 0, -1, 1, 0, 0, 0],    // (x2 ∨ ¬x4 ∨ x5)
    [1, 1, 0, 0, 0, 0, 1, 1],    // (x1 ∨ x2 ∨ x7 ∨ x8)
    [-1, -1, 0, 0, -1, 0, -1, 0], // (¬x1 ∨ ¬x2 ∨ ¬x5 ∨ ¬x7)
    [0, 0, 1, 1, 0, -1, -1, 0],   // (x3 ∨ x4 ∨ ¬x6 ∨ ¬x7)
    [1, 0, 0, -1, 0, 0, 1, 0],    // (x1 ∨ ¬x4 ∨ x7)
    [0, -1, 1, 0, 0, 1, 0, 0],    // (¬x2 ∨ x3 ∨ x6)
    [-1, 1, -1, 1, 0, 0, 0, 0],   // (¬x1 ∨ x2 ∨ ¬x3 ∨ x4)
    [0, 0, 0, 0, -1, 1, -1, 1],   // (¬x5 ∨ x6 ∨ ¬x7 ∨ x8)
    [1, 0, -1, 0, 1, 0, -1, 0],   // (x1 ∨ ¬x3 ∨ x5 ∨ ¬x7)
    [-1, 1, 0, 1, 0, 1, 0, -1],   // (¬x1 ∨ x2 ∨ x4 ∨ x6 ∨ ¬x8)
];


/// Generates all possible children states by flipping each variable.
///
/// For example, if the current state is `[-1, -1, -1]`,
/// then one child could be `[1, -1, -1]` (first variable flipped).
fn move_gen(curr_state: &SATState) -> Vec<SATState> {
    let mut children = Vec::new();

    for i in 0..curr_state.len() {
        let mut new_state = curr_state.clone();
        new_state[i] = -new_state[i]; // flip the variable
        children.push(new_state);
    }

    children
}

/// Tests if the given state satisfies all clauses of the SAT problem.
///
/// - A clause is satisfied if **at least one literal** in it evaluates to true.
/// - A literal evaluates to true if:
///   - `1`  and the corresponding state variable is `1`
///   - `-1` and the corresponding state variable is `-1`
fn goal_test(state: &Vec<i32>) -> bool {
    for clause in SAT_PROBLEM.iter() {
        let mut clause_satisfied = false;

        for (i, &literal) in clause.iter().enumerate() {
            if literal == 1 && state[i] == 1 {
                clause_satisfied = true;
                break;
            } else if literal == -1 && state[i] == -1 {
                clause_satisfied = true;
                break;
            }
        }

        if !clause_satisfied {
            return false; // this clause failed → whole formula unsatisfied
        }
    }

    true // all clauses satisfied
}



// ======================================================================================
// HEURISTICS FUNCTIONS FOR INFORMED SEARCH
// ======================================================================================

/// Heuristic 1: Number of unsatisfied clauses
fn clauses_satisfied(state: &SATState) -> i32 {
    let mut satisfied_count = 0;

    for clause in SAT_PROBLEM.iter() {
        let mut clause_satisfied = false;

        for (i, &literal) in clause.iter().enumerate() {
            if literal == 1 && state[i] == 1 {
                clause_satisfied = true;
                break;
            } else if literal == -1 && state[i] == -1 {
                clause_satisfied = true;
                break;
            }
        }

        if clause_satisfied {
            satisfied_count += 1; // this clause is satisfied
        }
    }

    satisfied_count
}

/// Heuristic 2: Weighted satisfaction score
// fn weighted_satisfaction_heuristic(state: &SATState) -> i32 {
//     let instance = get_sat_instance();
//     let mut score = 0;
    
//     for clause in &instance.clauses {
//         if is_clause_satisfied(clause, state) {
//             // Satisfied clauses contribute negatively (we want to minimize)
//             score -= 10;
//         } else {
//             // Unsatisfied clauses contribute positively based on clause length
//             score += clause.len() as i32;
//         }
//     }
    
//     score
// }

/// Goal test: all clauses are satisfied
// fn goal_test(state: &SATState) -> bool {
//     unsatisfied_clauses_heuristic(state) == 0
// }

/// Display the current assignment and satisfaction status
// fn display_assignment(state: &SATState) {
//     let instance = get_sat_instance();
    
//     println!("SAT Assignment:");
//     for (i, &value) in state.iter().enumerate() {
//         println!("x{} = {}", i + 1, value);
//     }
    
//     println!("\nClause satisfaction:");
//     for (i, clause) in instance.clauses.iter().enumerate() {
//         let satisfied = is_clause_satisfied(clause, state);
//         println!("Clause {}: {:?} -> {}", i + 1, clause, if satisfied { "SAT" } else { "UNSAT" });
//     }
    
//     println!("Unsatisfied clauses: {}", unsatisfied_clauses_heuristic(state));
// }



// ======================================================================================
// GENETIC ALGORITHM CONSTANTS AND FUNCTIONS 
// ======================================================================================

static POPULATION_SIZE: usize = SAT_PROBLEM[0].len() * 10;
static REPLACEMENT_RATE: f64 = 0.2;
static MUTATION_RATE: f64 = 0.1;

fn init_population() -> Vec<SATState> {
    let mut population = Vec::new();
    let variables = SAT_PROBLEM[0].len();

    for _ in 0..POPULATION_SIZE {
        let random_bits: Vec<i32> = (0..variables)
            .map(|_| if rand::rng().random_bool(0.5) { 1 } else { -1 })
            .collect();
        population.push(random_bits);
    }

    population
}

/// Single-point crossover between two parents to produce an offspring.
fn crossover(parent1: &SATState, parent2: &SATState) -> (SATState, SATState) {
    let crossover_point = rand::random_range(0..parent1.len());
    let mut offspring1 = parent1[..crossover_point].to_vec();
    let mut offspring2 = parent2[..crossover_point].to_vec();
    offspring1.extend_from_slice(&parent2[crossover_point..]);
    offspring2.extend_from_slice(&parent1[crossover_point..]);
    (offspring1, offspring2)
}

/// Mutates an individual by flipping each variable with a given mutation rate.
fn mutate(individual: &SATState) -> SATState {
    let mut new_individual = individual.clone();
    for i in 0..new_individual.len() {
        if rand::random::<f64>() < MUTATION_RATE {
            new_individual[i] = -new_individual[i]; // flip the variable
        }
    }
    new_individual
}



// ======================================================================================
// MAIN SOLVER FUNCTION WITH UNIFIED INTERFACE
// ======================================================================================
pub fn solve(method: &str, plan: bool) -> Result<String, String> {
    let start_state = vec![-1; SAT_PROBLEM[0].len()]; // Start with all variables false
    
    let result = match (method, plan) {
        // // Configuration methods (return final state only)
        ("shc", false) => {       // stochastic_hill_climbing
            configuration::stochastic_hill_climbing(
                &start_state, 
                move_gen, 
                clauses_satisfied, 
                false, 
                0.9, 
                2000, 
                true)
                .map(|_| format!("Run Completed!! Total Epochs: {}", 2000))
        },
        ("san", false) => {       // simulated_annealing
            configuration::simulated_annealing(
                &start_state, 
                move_gen, 
                clauses_satisfied,
                false, 
                10.0, 
                10000, 
                true)
                .map(|_| format!("Run Completed!! Total Epochs: {}", 10000))
        },
        ("ga", false) => {
            configuration::genetic_algorithm(
                init_population,
                1000,
                clauses_satisfied,
                false,
                crossover,
                0.2,
                mutate,
                true
            )
            .map(|_| "Genetic Algorithm run completed".to_string())
        },
        
        // // Planning methods (return solution path)
        ("shc", true) => {       // stochastic_hill_climbing
            planning::stochastic_hill_climbing(
                &start_state, 
                move_gen, 
                clauses_satisfied,
                false, 
                10.0, 
                2000, 
                true)
                .map(|path| format!("Stochastic Hill Climbing found path with {} moves", path.len() - 1))
        },
        ("san", true) => {       // simulated_annealing
            planning::simulated_annealing(
                &start_state, 
                move_gen, 
                clauses_satisfied,
                false, 
                10.0, 
                10000, 
                true)
                .map(|path| format!("Simulated Annealing found path with {} moves", path.len() - 1))
        },

        _ => return Err(format!("Unsupported combination: method='{}', plan={} ", method, plan))
    };

    match result {
        Some(node) => Ok(node),
        None => Err(format!("No solution found")),
    }
}

pub fn main() {
    let method = "ga";
    let plan = false;
    
    match solve(method, plan) {
        Ok(solution) => println!("{}", solution),
        Err(err) => println!("Error: {}", err),
    }
}