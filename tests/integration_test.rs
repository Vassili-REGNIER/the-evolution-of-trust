use std::fs;

use rand::{SeedableRng, rngs::StdRng};

use the_evolution_of_trust::domain::parser::ast_builder::parse_simulation;
use the_evolution_of_trust::domain::simulation::match_engine::MatchEngine;
use the_evolution_of_trust::domain::simulation::recorder::SimulationRecorder;
use the_evolution_of_trust::domain::simulation::world::World;

#[test]
fn end_to_end_simulation_is_deterministic() {
    let script = r#"
simulation {
    payoff { temptation: 7  reward: 5  punishment: 2  sucker: 0 }
    distribution {
        strategy TFT: 20
        strategy AD: 20
    }
    selection_pressure: 1.0
    mutation_rate: 2
    number_of_generation: 10
    matches_per_generation: 50
    rounds_per_match: 10
}
strategy TFT {
    def react() {
        if round_count == 1 { return cooperate }
        if history.them[1] == defect { return defect }
        return cooperate
    }
}
strategy AD {
    def react() {
        return defect
    }
}
"#;

    let run = |path: &str| -> String {
        let sim = parse_simulation(script).unwrap();
        sim.simulation_params.validate().unwrap();
        let engine = MatchEngine::new(sim.simulation_params.payoff_matrix.clone());
        let mut world = World::from_simulation(sim, engine).unwrap();
        let mut rng = StdRng::seed_from_u64(123456789);
        fs::create_dir_all("simulation-results").unwrap();
        let mut recorder = SimulationRecorder::new(path).unwrap();
        world.launch_simulation(&mut rng, &mut recorder).unwrap();
        fs::read_to_string(path).unwrap()
    };

    let csv1 = run("simulation-results/_test_run1.csv");
    let csv2 = run("simulation-results/_test_run2.csv");

    assert_eq!(
        csv1, csv2,
        "Two runs with the same seed must produce identical output"
    );
    assert!(csv1.contains("TFT"), "Output should mention strategy names");

    fs::remove_file("simulation-results/_test_run1.csv").ok();
    fs::remove_file("simulation-results/_test_run2.csv").ok();
}

#[test]
fn undefined_strategy_in_distribution_is_caught() {
    let script = r#"
simulation {
    payoff { temptation: 7  reward: 5  punishment: 2  sucker: 0 }
    distribution {
        strategy NonExistent: 10
    }
    selection_pressure: 1.0
    mutation_rate: 0
    number_of_generation: 1
    matches_per_generation: 1
    rounds_per_match: 1
}
strategy ActualStrategy {
    def react() { return cooperate }
}
"#;
    let sim = parse_simulation(script).unwrap();
    let engine = MatchEngine::new(sim.simulation_params.payoff_matrix.clone());
    let result = World::from_simulation(sim, engine);
    assert!(result.is_err());
}
