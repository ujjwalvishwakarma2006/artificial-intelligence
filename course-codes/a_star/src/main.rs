mod plan_utils;

use plan_utils::planning::a_star;
use std::collections::HashMap;
use std::sync::OnceLock;

// Static variables to hold graph and heuristic values
static GRAPH: OnceLock<HashMap<City, Vec<(City, i32)>>> = OnceLock::new();
static HEURISTIC_VALUES: OnceLock<HashMap<City, i32>> = OnceLock::new();

// -------------------------------------------------------------------------
// Graph Definition: Romanian Map
// -------------------------------------------------------------------------
// Cities in Romania with their connections and distances
// This is a classic AI problem from Russell & Norvig's textbook

#[derive(Debug, Clone, Hash, Eq, PartialEq)]
enum City {
    Arad,
    Bucharest,
    Craiova,
    Dobreta,
    Eforie,
    Fagaras,
    Giurgiu,
    Hirsova,
    Iasi,
    Lugoj,
    Mehadia,
    Neamt,
    Oradea,
    Pitesti,
    RimnicuVilcea,
    Sibiu,
    Timisoara,
    Urziceni,
    Vaslui,
    Zerind,
}

// -------------------------------------------------------------------------
// Move Generator: Returns all neighboring cities
// -------------------------------------------------------------------------
fn move_generator(city: &City) -> Vec<City> {
    GRAPH.get()
        .and_then(|graph| graph.get(city))
        .map(|neighbors| neighbors.iter().map(|(neighbor, _)| neighbor.clone()).collect())
        .unwrap_or_else(Vec::new)
}

// -------------------------------------------------------------------------
// Goal Test: Check if we reached Bucharest
// -------------------------------------------------------------------------
fn goal_test(city: &City) -> bool {
    matches!(city, City::Bucharest)
}

// -------------------------------------------------------------------------
// Heuristic Function: Straight-line distance to Bucharest
// -------------------------------------------------------------------------
fn heuristic(city: &City) -> i32 {
    HEURISTIC_VALUES.get()
        .and_then(|h_values| h_values.get(city))
        .copied()
        .unwrap_or(0)
}

// -------------------------------------------------------------------------
// Cost Function: Edge weight between two cities
// -------------------------------------------------------------------------
fn cost_function(from: City, to: City) -> i32 {
    if let Some(graph) = GRAPH.get() {
        if let Some(neighbors) = graph.get(&from) {
            for (neighbor, cost) in neighbors {
                if *neighbor == to {
                    return *cost;
                }
            }
        }
    }
    i32::MAX // If no edge exists, return maximum cost
}

fn main() {
    println!("A* Algorithm Test - Romanian Map Problem");
    println!("=========================================\n");
    println!("Finding shortest path from Arad to Bucharest\n");

    // Initialize the graph
    let mut graph: HashMap<City, Vec<(City, i32)>> = HashMap::new();

    // Define all edges (bidirectional)
    graph.insert(City::Arad, vec![
        (City::Zerind, 75),
        (City::Sibiu, 140),
        (City::Timisoara, 118),
    ]);

    graph.insert(City::Zerind, vec![
        (City::Arad, 75),
        (City::Oradea, 71),
    ]);

    graph.insert(City::Oradea, vec![
        (City::Zerind, 71),
        (City::Sibiu, 151),
    ]);

    graph.insert(City::Timisoara, vec![
        (City::Arad, 118),
        (City::Lugoj, 111),
    ]);

    graph.insert(City::Lugoj, vec![
        (City::Timisoara, 111),
        (City::Mehadia, 70),
    ]);

    graph.insert(City::Mehadia, vec![
        (City::Lugoj, 70),
        (City::Dobreta, 75),
    ]);

    graph.insert(City::Dobreta, vec![
        (City::Mehadia, 75),
        (City::Craiova, 120),
    ]);

    graph.insert(City::Sibiu, vec![
        (City::Arad, 140),
        (City::Oradea, 151),
        (City::Fagaras, 99),
        (City::RimnicuVilcea, 80),
    ]);

    graph.insert(City::Fagaras, vec![
        (City::Sibiu, 99),
        (City::Bucharest, 211),
    ]);

    graph.insert(City::RimnicuVilcea, vec![
        (City::Sibiu, 80),
        (City::Pitesti, 97),
        (City::Craiova, 146),
    ]);

    graph.insert(City::Pitesti, vec![
        (City::RimnicuVilcea, 97),
        (City::Craiova, 138),
        (City::Bucharest, 101),
    ]);

    graph.insert(City::Craiova, vec![
        (City::Dobreta, 120),
        (City::RimnicuVilcea, 146),
        (City::Pitesti, 138),
    ]);

    graph.insert(City::Bucharest, vec![
        (City::Fagaras, 211),
        (City::Pitesti, 101),
        (City::Giurgiu, 90),
        (City::Urziceni, 85),
    ]);

    graph.insert(City::Giurgiu, vec![
        (City::Bucharest, 90),
    ]);

    graph.insert(City::Urziceni, vec![
        (City::Bucharest, 85),
        (City::Hirsova, 98),
        (City::Vaslui, 142),
    ]);

    graph.insert(City::Hirsova, vec![
        (City::Urziceni, 98),
        (City::Eforie, 86),
    ]);

    graph.insert(City::Eforie, vec![
        (City::Hirsova, 86),
    ]);

    graph.insert(City::Vaslui, vec![
        (City::Urziceni, 142),
        (City::Iasi, 92),
    ]);

    graph.insert(City::Iasi, vec![
        (City::Vaslui, 92),
        (City::Neamt, 87),
    ]);

    graph.insert(City::Neamt, vec![
        (City::Iasi, 87),
    ]);

    // -------------------------------------------------------------------------
    // Heuristic values: Straight-line distance to Bucharest
    // -------------------------------------------------------------------------
    // These are the actual straight-line distances (as the crow flies) to Bucharest
    let heuristic_values: HashMap<City, i32> = [
        (City::Arad, 366),
        (City::Bucharest, 0),
        (City::Craiova, 160),
        (City::Dobreta, 242),
        (City::Eforie, 161),
        (City::Fagaras, 176),
        (City::Giurgiu, 77),
        (City::Hirsova, 151),
        (City::Iasi, 226),
        (City::Lugoj, 244),
        (City::Mehadia, 241),
        (City::Neamt, 234),
        (City::Oradea, 380),
        (City::Pitesti, 100),
        (City::RimnicuVilcea, 193),
        (City::Sibiu, 253),
        (City::Timisoara, 329),
        (City::Urziceni, 80),
        (City::Vaslui, 199),
        (City::Zerind, 374),
    ].iter().cloned().collect();

    // Store graph and heuristic values in static variables
    GRAPH.set(graph).unwrap();
    HEURISTIC_VALUES.set(heuristic_values).unwrap();

    // -------------------------------------------------------------------------
    // Run A* Algorithm
    // -------------------------------------------------------------------------
    let start = City::Arad;

    println!("Starting search from {:?} to Bucharest...\n", start);
    
    match a_star(&start, move_generator, goal_test, heuristic, cost_function, true) {
        Some(path) => {
            println!("\n✓ Path found!");
            println!("Path: ");
            let mut total_cost = 0;
            for i in 0..path.len() {
                print!("{:?}", path[i]);
                if i < path.len() - 1 {
                    let edge_cost = cost_function(path[i].clone(), path[i + 1].clone());
                    total_cost += edge_cost;
                    print!(" --({})-> ", edge_cost);
                } else {
                    println!();
                }
            }
            println!("\nTotal path cost: {}", total_cost);
        }
        None => {
            println!("\n✗ No path found!");
        }
    }
}