pub type StrategyId = usize;

#[derive(Debug, Clone)]
pub struct Agent {
    pub strategy_id: StrategyId,
    pub energy: u16,
}
