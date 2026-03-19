use crate::domain::simulation::agent::Agent;
use crate::domain::simulation::error::SimulationError;
use crate::domain::simulation::match_engine::MatchEngine;
use crate::domain::simulation::model::{Simulation, SimulationParams, StrategyDefinition};
use crate::domain::simulation::population::Population;
use crate::domain::simulation::recorder::SimulationRecorder;
use rand::Rng;

const INITIAL_ENERGY: u16 = 100;

pub struct World {
    params: SimulationParams,
    pub strategies: Vec<StrategyDefinition>,
    match_engine: MatchEngine,
    pub population: Population,
    pub generation_number: u32,
}

impl World {
    pub fn from_simulation(
        simulation: Simulation,
        match_engine: MatchEngine,
    ) -> Result<Self, SimulationError> {
        let mut population = Population::new();

        for (strategy_name, count) in &simulation.simulation_params.initial_distribution {
            // Determine strategy ID
            let strategy_id = simulation
                .strategies
                .iter()
                .position(|s| s.name == *strategy_name)
                .ok_or_else(|| SimulationError::UndefinedStrategy {
                    strategy_name: strategy_name.clone(),
                })?;

            // Generate the correct amount of agent
            let agent = Agent {
                strategy_id,
                energy: INITIAL_ENERGY,
            };
            for _ in 0..*count {
                population.agents.push(agent.clone());
            }
        }

        Ok(Self {
            params: simulation.simulation_params,
            strategies: simulation.strategies,
            match_engine,
            population,
            generation_number: 0,
        })
    }

    pub fn launch_simulation(
        &mut self,
        rng: &mut impl Rng,
        recorder: &mut SimulationRecorder,
    ) -> std::io::Result<()> {
        for _ in 0..self.params.number_of_generation {
            for _ in 0..self.params.matches_per_generation {
                self.population.play_random_match(
                    self.params.rounds_per_match,
                    &self.strategies,
                    &self.match_engine,
                    rng,
                );
            }

            recorder.record_generation(self)?;

            self.population.reproduce_population(
                self.params.selection_pressure,
                self.params.mutation_rate,
                self.strategies.len(),
                rng,
            );
            self.generation_number += 1;
        }

        recorder.finish()
    }
}
