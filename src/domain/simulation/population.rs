use rand::{Rng, RngExt};
use std::collections::BTreeMap;

use crate::domain::simulation::agent::{Agent, StrategyId};
use crate::domain::simulation::match_engine::MatchEngine;
use crate::domain::simulation::model::StrategyDefinition;

const INITIAL_ENERGY: u16 = 100;

pub struct Population {
    pub agents: Vec<Agent>,
}

impl Population {
    pub const fn new() -> Self {
        Self { agents: Vec::new() }
    }

    pub fn play_random_match(
        &mut self,
        number_of_rounds: u32,
        strategies: &[StrategyDefinition],
        engine: &MatchEngine,
        rng: &mut impl Rng,
    ) {
        let a = rng.random_range(0..self.agents.len());
        let b = rng.random_range(0..self.agents.len());

        if a != b {
            // Reorder indexes if necessary
            let (i, j) = if a < b { (a, b) } else { (b, a) };

            // Convert population vector into two mutable non-overlapping sub-slices
            let (left, right) = self.agents.split_at_mut(j);
            // Then we can borrow two mutable agent references
            let agent_i = &mut left[i];
            let agent_j = &mut right[0];

            engine.play_match(agent_i, agent_j, number_of_rounds, strategies, rng);
        }
    }

    /// Builds the next generation based on accumulated energies, selection pressure, and mutation
    pub fn reproduce_population(
        &mut self,
        selection_pressure: f64,
        mutation_rate: u8,
        num_strategies: usize,
        rng: &mut impl Rng,
    ) {
        let population_size = self.agents.len();
        if population_size == 0 {
            return;
        }

        let mut energies_by_strategy: BTreeMap<StrategyId, u64> = BTreeMap::new();
        for agent in &self.agents {
            *energies_by_strategy.entry(agent.strategy_id).or_insert(0) += u64::from(agent.energy);
        }

        let total_energy: u64 = energies_by_strategy.values().sum();

        // If every agent starved, then reset energies and return
        if total_energy == 0 {
            for agent in &mut self.agents {
                agent.energy = INITIAL_ENERGY;
            }
            return;
        }

        #[allow(clippy::cast_precision_loss)]
        let strategies_and_weights: Vec<(StrategyId, f64)> = energies_by_strategy
            .into_iter()
            .map(|(id, energy)| (id, (energy as f64).powf(selection_pressure)))
            .collect();

        let total_weight: f64 = strategies_and_weights.iter().map(|(_, w)| w).sum();
        if total_weight <= 0.0 {
            return;
        }

        // Sort by weight descending so rounding favors better strategies
        let mut sorted: Vec<_> = strategies_and_weights;
        sorted.sort_by(|a, b| b.1.partial_cmp(&a.1).unwrap_or(std::cmp::Ordering::Equal));

        let mut new_agents = Vec::with_capacity(population_size);
        let mut allocated = 0;

        for (i, (strategy_id, weight)) in sorted.iter().enumerate() {
            let remaining = population_size.saturating_sub(allocated);
            let count = if i == sorted.len() - 1 {
                remaining
            } else {
                let proportion = weight / total_weight;
                #[allow(
                    clippy::cast_precision_loss,
                    clippy::cast_possible_truncation,
                    clippy::cast_sign_loss
                )]
                {
                    (proportion * population_size as f64)
                        .round()
                        .min(remaining as f64) as usize
                }
            };

            for _ in 0..count {
                new_agents.push(Agent {
                    strategy_id: *strategy_id,
                    energy: INITIAL_ENERGY,
                });
            }
            allocated += count;
        }

        // Apply mutation
        if num_strategies > 1 && mutation_rate > 0 {
            for agent in &mut new_agents {
                let roll: u8 = rng.random_range(0..100);
                if roll < mutation_rate {
                    // Pick a strategy index different from current
                    let other = rng.random_range(0..num_strategies - 1);
                    agent.strategy_id = if other >= agent.strategy_id {
                        other + 1
                    } else {
                        other
                    };
                }
            }
        }

        self.agents = new_agents;
    }
}
