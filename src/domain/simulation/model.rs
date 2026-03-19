use std::collections::BTreeMap;

use crate::domain::simulation::error::SimulationError;

#[derive(Debug, Clone)]
pub struct Simulation {
    pub simulation_params: SimulationParams,
    pub strategies: Vec<StrategyDefinition>,
}

#[derive(Debug, Clone)]
pub struct SimulationParams {
    pub payoff_matrix: PayoffMatrix,

    pub initial_distribution: BTreeMap<String, u32>, // Strategy name -> Number of agents

    pub selection_pressure: f64,
    pub mutation_rate: u8, // Percentage

    pub number_of_generation: u32,
    pub matches_per_generation: u32,
    pub rounds_per_match: u32,
}

impl SimulationParams {
    pub fn validate(&self) -> Result<(), SimulationError> {
        let t = self.payoff_matrix.temptation;
        let r = self.payoff_matrix.reward;
        let p = self.payoff_matrix.punishment;
        let s = self.payoff_matrix.sucker;

        // Payoff matrix logical validation for the simulation to have sense
        if t <= r {
            return Err(SimulationError::InvalidPayoffMatrix(
                "Temptation must be strictly greater than Reward (T > R).".to_string(),
            ));
        }
        if r <= p {
            return Err(SimulationError::InvalidPayoffMatrix(
                "Reward must be strictly greater than Punishment (R > P).".to_string(),
            ));
        }
        if p <= s {
            return Err(SimulationError::InvalidPayoffMatrix(
                "Punishment must be strictly greater than Sucker (P > S).".to_string(),
            ));
        }

        if 2 * r <= t + s {
            return Err(SimulationError::InvalidPayoffMatrix(
                "Reward must be strictly 2 times greater than Temptation plus Sucker (2 * R > T + S).".to_string()
            ));
        }

        if self.mutation_rate > 100 {
            return Err(SimulationError::InvalidParameterValue(
                "'mutation_rate' must be a percentage (from 0 to 100).".to_string(),
            ));
        }

        Ok(())
    }
}

#[derive(Debug, Clone)]
pub struct PayoffMatrix {
    pub reward: u16,
    pub temptation: u16,
    pub punishment: u16,
    pub sucker: u16,
}

impl PayoffMatrix {
    #[must_use]
    pub const fn determine_payoffs(&self, a: Action, b: Action) -> (u16, u16) {
        match (a, b) {
            (Action::Cooperate, Action::Cooperate) => (self.reward, self.reward),

            (Action::Cooperate, Action::Defect) => (self.sucker, self.temptation),

            (Action::Defect, Action::Cooperate) => (self.temptation, self.sucker),

            (Action::Defect, Action::Defect) => (self.punishment, self.punishment),
        }
    }
}

#[derive(Debug, Clone)]
pub struct StrategyDefinition {
    pub name: String,
    pub program: StrategyProgram,
}

#[derive(Debug, Clone)]
pub struct StrategyProgram {
    /// Rules evaluated in order, first matching condition determines the action
    pub rules: Vec<(Condition, Action)>,
    /// Default action when no rules matches
    pub default_action: Action,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CompareOp {
    Eq,
    Ne,
    Gt,
    Ge,
    Lt,
    Le,
}

#[derive(Debug, Clone)]
pub enum Condition {
    Chance(u8),

    /// Compares current round with a value using the given operator
    RoundCompare {
        op: CompareOp,
        value: usize,
    },

    HistoryMatch {
        camp: Camp,
        past_round: usize,
        action: Action,
    },

    And(Box<Self>, Box<Self>),
    Or(Box<Self>, Box<Self>),
    Xor(Box<Self>, Box<Self>),
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Camp {
    Us,
    Them,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Action {
    Cooperate,
    Defect,
}

#[cfg(test)]
mod tests {
    use super::*;

    fn valid_matrix() -> PayoffMatrix {
        PayoffMatrix {
            temptation: 7,
            reward: 5,
            punishment: 2,
            sucker: 0,
        }
    }

    fn valid_params() -> SimulationParams {
        SimulationParams {
            payoff_matrix: valid_matrix(),
            initial_distribution: BTreeMap::new(),
            selection_pressure: 1.0,
            mutation_rate: 5,
            number_of_generation: 10,
            matches_per_generation: 10,
            rounds_per_match: 10,
        }
    }

    #[test]
    fn payoff_cooperate_cooperate() {
        let m = valid_matrix();
        assert_eq!(
            m.determine_payoffs(Action::Cooperate, Action::Cooperate),
            (5, 5)
        );
    }

    #[test]
    fn payoff_cooperate_defect() {
        let m = valid_matrix();
        assert_eq!(
            m.determine_payoffs(Action::Cooperate, Action::Defect),
            (0, 7)
        );
    }

    #[test]
    fn payoff_defect_cooperate() {
        let m = valid_matrix();
        assert_eq!(
            m.determine_payoffs(Action::Defect, Action::Cooperate),
            (7, 0)
        );
    }

    #[test]
    fn payoff_defect_defect() {
        let m = valid_matrix();
        assert_eq!(m.determine_payoffs(Action::Defect, Action::Defect), (2, 2));
    }

    #[test]
    fn valid_params_pass_validation() {
        assert!(valid_params().validate().is_ok());
    }

    #[test]
    fn invalid_payoff_matrix_rejected() {
        let mut params = valid_params();
        params.payoff_matrix.temptation = 1;
        assert!(params.validate().is_err());
    }

    #[test]
    fn mutation_rate_above_100_rejected() {
        let mut params = valid_params();
        params.mutation_rate = 101;
        assert!(params.validate().is_err());
    }
}
