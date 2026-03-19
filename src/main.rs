use std::env;
use std::error::Error;
use std::fs::{create_dir_all, read_to_string};

use rand::{SeedableRng, rngs::StdRng};

use the_evolution_of_trust::domain::parser::ast_builder::parse_simulation;
use the_evolution_of_trust::domain::simulation::match_engine::MatchEngine;
use the_evolution_of_trust::domain::simulation::recorder::SimulationRecorder;
use the_evolution_of_trust::domain::simulation::world::World;

fn main() -> Result<(), Box<dyn Error>> {
    let args: Vec<String> = env::args().collect();

    // Init seed & script path
    let simulation_name = args.get(1).map_or("first_simulation", String::as_str);
    let simulation_seed: u64 = args
        .get(2)
        .map(|s| s.parse())
        .transpose()?
        .unwrap_or(123_456_789);

    // Parse simulation from DSL script
    let simulation_script_path = format!("simulation-scripts/{simulation_name}.sim");
    let script_content = read_to_string(&simulation_script_path)?;
    let simulation = parse_simulation(&script_content)?;
    simulation.simulation_params.validate()?;

    // Init simulation objects
    let match_engine = MatchEngine::new(simulation.simulation_params.payoff_matrix.clone());
    let mut world = World::from_simulation(simulation, match_engine)?;
    let mut rng = StdRng::seed_from_u64(simulation_seed);

    // Create simulation result path
    create_dir_all("simulation-results")?;
    let simulation_result_path = format!("simulation-results/{simulation_name}.csv");
    let mut recorder = SimulationRecorder::new(&simulation_result_path)?;

    // Launch simulation
    world.launch_simulation(&mut rng, &mut recorder)?;

    Ok(())
}
