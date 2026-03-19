use crate::domain::interpreter;
use crate::domain::simulation::agent::Agent;
use crate::domain::simulation::model::{Action, PayoffMatrix, StrategyDefinition};
use rand::Rng;

pub struct MatchEngine {
    pub payoff_matrix: PayoffMatrix,
}

impl MatchEngine {
    #[must_use]
    pub const fn new(payoff_matrix: PayoffMatrix) -> Self {
        Self { payoff_matrix }
    }

    pub fn play_match(
        &self,
        agent_i: &mut Agent,
        agent_j: &mut Agent,
        number_of_rounds: u32,
        strategies: &[StrategyDefinition],
        rng: &mut impl Rng,
    ) {
        let i_strategy = &strategies[agent_i.strategy_id];
        let j_strategy = &strategies[agent_j.strategy_id];

        let capacity = number_of_rounds as usize;
        let mut history_a: Vec<Action> = Vec::with_capacity(capacity);
        let mut history_b: Vec<Action> = Vec::with_capacity(capacity);

        for current_round in 0..number_of_rounds {
            let action_a = interpreter::evaluate_program(
                &i_strategy.program,
                &history_a,
                &history_b,
                current_round,
                rng,
            );
            let action_b = interpreter::evaluate_program(
                &j_strategy.program,
                &history_b,
                &history_a,
                current_round,
                rng,
            );

            let (payoff_a, payoff_b) = self.payoff_matrix.determine_payoffs(action_a, action_b);
            agent_i.energy = agent_i.energy.saturating_add(payoff_a);
            agent_j.energy = agent_j.energy.saturating_add(payoff_b);

            history_a.push(action_a);
            history_b.push(action_b);
        }
    }
}
