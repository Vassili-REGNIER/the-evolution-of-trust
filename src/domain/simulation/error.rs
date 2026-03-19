use thiserror::Error;

#[derive(Error, Debug)]
pub enum SimulationError {
    #[error("The defined payoff matrix is logically invalid.")]
    InvalidPayoffMatrix(String),

    #[error("Invalid value: {0}")]
    InvalidParameterValue(String),

    #[error("Strategy '{strategy_name}' is not defined.")]
    UndefinedStrategy { strategy_name: String },
}
