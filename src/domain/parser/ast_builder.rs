use std::collections::BTreeMap;
use std::error::Error;

use pest::{Parser, iterators::Pair};
use pest_derive::Parser;

use crate::domain::simulation::model::{
    Action, Camp, CompareOp, Condition, PayoffMatrix, Simulation, SimulationParams,
    StrategyDefinition, StrategyProgram,
};

#[derive(Parser)]
#[grammar = "src/domain/parser/grammar.pest"]
struct SimulationParser;

pub fn parse_simulation(input: &str) -> Result<Simulation, Box<dyn Error>> {
    let mut parsed = SimulationParser::parse(Rule::main, input)?;
    let Some(main_pair) = parsed.next() else {
        return Err("Failed to parse main rule".into());
    };

    let mut simulation_params: Option<SimulationParams> = None;
    let mut strategies: Vec<StrategyDefinition> = Vec::new();

    for pair in main_pair.into_inner() {
        match pair.as_rule() {
            Rule::simulation_param_block => {
                simulation_params = Some(parse_simulation_params(pair));
            }
            Rule::strategy_definition => {
                strategies.push(parse_strategy_definition(pair));
            }
            Rule::EOI => break,
            _ => unreachable!("Unexpected rule at root level: {:?}", pair.as_rule()),
        }
    }

    Ok(Simulation {
        simulation_params: simulation_params.ok_or("A simulation block is required")?,
        strategies,
    })
}

fn parse_simulation_params(pair: Pair<Rule>) -> SimulationParams {
    // Default simulation params
    let mut payoff_matrix = PayoffMatrix {
        temptation: 7,
        reward: 5,
        punishment: 2,
        sucker: 0,
    };
    let mut initial_distribution: BTreeMap<String, u32> = BTreeMap::new();

    let mut selection_pressure: f64 = 1.0;
    let mut mutation_rate: u8 = 0;

    let mut number_of_generation: u32 = 0;
    let mut matches_per_generation: u32 = 0;
    let mut rounds_per_match: u32 = 0;

    for param_entry in pair.into_inner() {
        let mut inner_tokens = param_entry.into_inner();

        if let Some(key_token) = inner_tokens.next() {
            match key_token.as_rule() {
                Rule::payoff_block => {
                    payoff_matrix = parse_payoff_block(key_token);
                }
                Rule::distribution_block => {
                    initial_distribution = parse_distribution_block(key_token);
                }
                Rule::selection_pressure_key => {
                    selection_pressure = inner_tokens
                        .next()
                        .unwrap()
                        .as_str()
                        .parse::<f64>()
                        .unwrap_or(1.0);
                }
                Rule::mutation_rate_key => {
                    mutation_rate = inner_tokens
                        .next()
                        .unwrap()
                        .as_str()
                        .parse::<u8>()
                        .unwrap_or(0);
                }
                Rule::number_of_generation_key => {
                    number_of_generation = inner_tokens
                        .next()
                        .unwrap()
                        .as_str()
                        .parse::<u32>()
                        .unwrap_or(0);
                }
                Rule::matches_per_generation_key => {
                    matches_per_generation = inner_tokens
                        .next()
                        .unwrap()
                        .as_str()
                        .parse::<u32>()
                        .unwrap_or(0);
                }
                Rule::rounds_per_match_key => {
                    rounds_per_match = inner_tokens
                        .next()
                        .unwrap()
                        .as_str()
                        .parse::<u32>()
                        .unwrap_or(0);
                }
                _ => unreachable!("Parsed an invalid simulation parameter rule"),
            }
        }
    }

    SimulationParams {
        payoff_matrix,
        initial_distribution,
        selection_pressure,
        mutation_rate,
        number_of_generation,
        matches_per_generation,
        rounds_per_match,
    }
}

/// Parses the strategy distribution block into a `BTreeMap`: strategy name -> number of agents
fn parse_distribution_block(pair: Pair<Rule>) -> BTreeMap<String, u32> {
    let mut distribution = BTreeMap::new();

    for entry in pair.into_inner() {
        let mut inner = entry.into_inner();
        let strategy_name = inner.next().unwrap().as_str().to_string();
        let count_pair = inner.next().unwrap();
        let count = count_pair.as_str().parse::<u32>().unwrap_or(0);

        distribution.insert(strategy_name, count);
    }

    distribution
}

/// Parses the payoff matrix configuration
fn parse_payoff_block(pair: Pair<Rule>) -> PayoffMatrix {
    let mut matrix = PayoffMatrix {
        temptation: 0,
        reward: 0,
        punishment: 0,
        sucker: 0,
    };

    for entry in pair.into_inner() {
        let mut inner = entry.into_inner();
        let key_rule = inner.next().unwrap().as_rule();
        let value = inner.next().unwrap().as_str().parse().unwrap_or(0);

        match key_rule {
            Rule::temptation_key => matrix.temptation = value,
            Rule::reward_key => matrix.reward = value,
            Rule::punishment_key => matrix.punishment = value,
            Rule::sucker_key => matrix.sucker = value,
            _ => unreachable!("Invalid payoff key rule parsed"),
        }
    }

    matrix
}

/// Parses a single strategy definition block.
fn parse_strategy_definition(pair: Pair<Rule>) -> StrategyDefinition {
    let mut inner = pair.into_inner();

    let name = String::from(inner.next().unwrap().as_str());
    let strategy_program = parse_strategy_program(inner.next().unwrap());

    StrategyDefinition {
        name,
        program: strategy_program,
    }
}

/// Parses the logic of the "react" function
fn parse_strategy_program(pair: Pair<Rule>) -> StrategyProgram {
    let mut inner = pair.into_inner();
    let statement_block = inner.next().unwrap();

    let mut rules = Vec::new();
    let mut default_action = Action::Cooperate;

    for statement in statement_block.into_inner() {
        let actual_statement = statement.into_inner().next().unwrap();
        match actual_statement.as_rule() {
            Rule::if_statement => {
                let mut if_inner = actual_statement.into_inner();
                let condition = parse_condition(if_inner.next().unwrap());
                let ret_stmt = if_inner.next().unwrap();
                let action = parse_action(ret_stmt.into_inner().next().unwrap());
                rules.push((condition, action));
            }
            Rule::return_statement => {
                default_action = parse_action(actual_statement.into_inner().next().unwrap());
            }
            _ => unreachable!("Strategy program must contain if or return statement"),
        }
    }

    StrategyProgram {
        rules,
        default_action,
    }
}

fn parse_math_condition(pair: Pair<Rule>) -> Condition {
    let mut inner = pair.into_inner();
    let left_value = inner.next().unwrap();
    let op_str = inner.next().unwrap().as_str();
    let right_value = inner.next().unwrap();
    let left_inner = left_value.into_inner().next().unwrap();
    let right_inner = right_value.into_inner().next().unwrap();
    let op = match op_str {
        "==" => CompareOp::Eq,
        "!=" => CompareOp::Ne,
        ">" => CompareOp::Gt,
        ">=" => CompareOp::Ge,
        "<" => CompareOp::Lt,
        "<=" => CompareOp::Le,
        _ => unreachable!("Unknown math operator: {op_str}"),
    };
    let (op, num) = match (left_inner.as_rule(), right_inner.as_rule()) {
        (Rule::round_count_var, Rule::number) => (op, right_inner.as_str().parse().unwrap_or(0)),
        (Rule::number, Rule::round_count_var) => {
            let flipped = match op {
                CompareOp::Gt => CompareOp::Lt,
                CompareOp::Lt => CompareOp::Gt,
                CompareOp::Ge => CompareOp::Le,
                CompareOp::Le => CompareOp::Ge,
                other => other,
            };
            (flipped, left_inner.as_str().parse().unwrap_or(0))
        }
        _ => unreachable!("math_condition must involve round_count and a number"),
    };
    Condition::RoundCompare { op, value: num }
}

fn parse_logical_condition(pair: Pair<Rule>) -> Condition {
    let parent_rule = pair.as_rule();
    let mut inner = pair.into_inner();
    let mut current = parse_condition(inner.next().unwrap());

    for op_and_rhs in inner {
        let mut op_inner = op_and_rhs.into_inner();
        let first = op_inner.next();
        let second = op_inner.next();
        let (op_str, rhs) = match (first, second) {
            (Some(a), Some(b)) => (a.as_str(), b),
            (Some(rhs_only), None) => {
                let op_str = match parent_rule {
                    Rule::and_condition => "&&",
                    Rule::or_condition => "||",
                    Rule::xor_condition => "^^",
                    _ => unreachable!("Single-child repetition only in and/or/xor"),
                };
                (op_str, rhs_only)
            }
            (None, _) => unreachable!("Repetition pair must have at least one child"),
        };
        let next = Box::from(parse_condition(rhs));
        current = match op_str {
            "&&" => Condition::And(Box::from(current), next),
            "||" => Condition::Or(Box::from(current), next),
            "^^" => Condition::Xor(Box::from(current), next),
            _ => unreachable!("Unknown logical operator"),
        };
    }
    current
}

fn parse_condition(pair: Pair<Rule>) -> Condition {
    match pair.as_rule() {
        Rule::chance_condition => {
            let mut inner = pair.into_inner();
            inner.next();
            let percentage_pair = inner.next().unwrap();
            let number = percentage_pair
                .into_inner()
                .next()
                .unwrap()
                .as_str()
                .parse()
                .unwrap_or(0);
            Condition::Chance(number)
        }
        Rule::history_condition => {
            let mut inner = pair.into_inner();
            let history_var = inner.next().unwrap();
            let mut var_inner = history_var.into_inner();
            let camp = parse_camp(var_inner.next().unwrap());
            let past_round = var_inner.next().unwrap().as_str().parse().unwrap_or(0);
            let action = parse_action(inner.next().unwrap());
            Condition::HistoryMatch {
                camp,
                past_round,
                action,
            }
        }
        Rule::math_condition => parse_math_condition(pair),
        Rule::primary_condition => {
            let mut inner = pair.into_inner();
            let first = inner.next().unwrap();
            if let Some(middle) = inner.next() {
                drop(first);
                drop(inner.next());
                parse_condition(middle)
            } else {
                parse_condition(first)
            }
        }
        Rule::condition
        | Rule::or_condition
        | Rule::xor_condition
        | Rule::and_condition
        | Rule::single_condition => parse_logical_condition(pair),
        _ => unreachable!("Condition type not implemented: {:?}", pair.as_rule()),
    }
}

fn parse_action(pair: Pair<Rule>) -> Action {
    match pair.as_rule() {
        Rule::cooperate_key => Action::Cooperate,
        Rule::defect_key => Action::Defect,
        Rule::action => parse_action(pair.into_inner().next().unwrap()),
        _ => unreachable!("Invalid action rule parsed: {:?}", pair.as_rule()),
    }
}

fn parse_camp(pair: Pair<Rule>) -> Camp {
    match pair.as_rule() {
        Rule::us_key => Camp::Us,
        Rule::them_key => Camp::Them,
        Rule::camp => parse_camp(pair.into_inner().next().unwrap()),
        _ => unreachable!("Invalid camp rule parsed: {:?}", pair.as_rule()),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const MINIMAL_SCRIPT: &str = r#"
simulation {
    payoff {
        temptation: 7
        reward: 5
        punishment: 2
        sucker: 0
    }
    distribution {
        strategy AlwaysCooperate: 10
    }
    selection_pressure: 1.0
    mutation_rate: 0
    number_of_generation: 10
    matches_per_generation: 10
    rounds_per_match: 5
}

strategy AlwaysCooperate {
    def react() {
        return cooperate
    }
}
"#;

    #[test]
    fn parse_minimal_script() {
        let sim = parse_simulation(MINIMAL_SCRIPT).unwrap();
        assert_eq!(sim.strategies.len(), 1);
        assert_eq!(sim.strategies[0].name, "AlwaysCooperate");
        assert_eq!(sim.simulation_params.rounds_per_match, 5);
        assert_eq!(
            *sim.simulation_params
                .initial_distribution
                .get("AlwaysCooperate")
                .unwrap(),
            10
        );
    }

    #[test]
    fn parse_tit_for_tat_rules() {
        let script = r#"
simulation {
    payoff { temptation: 7  reward: 5  punishment: 2  sucker: 0 }
    distribution { strategy TFT: 5 }
    selection_pressure: 1.0
    mutation_rate: 0
    number_of_generation: 1
    matches_per_generation: 1
    rounds_per_match: 1
}
strategy TFT {
    def react() {
        if round_count == 1 { return cooperate }
        if history.them[1] == defect { return defect }
        return cooperate
    }
}
"#;
        let sim = parse_simulation(script).unwrap();
        assert_eq!(sim.strategies[0].program.rules.len(), 2);
        assert_eq!(sim.strategies[0].program.default_action, Action::Cooperate);
    }

    #[test]
    fn parse_and_condition() {
        let script = r#"
simulation {
    payoff { temptation: 7  reward: 5  punishment: 2  sucker: 0 }
    distribution { strategy S: 1 }
    selection_pressure: 1.0
    mutation_rate: 0
    number_of_generation: 1
    matches_per_generation: 1
    rounds_per_match: 1
}
strategy S {
    def react() {
        if history.them[1] == defect && history.them[2] == defect { return defect }
        return cooperate
    }
}
"#;
        let sim = parse_simulation(script).unwrap();
        assert_eq!(sim.strategies[0].program.rules.len(), 1);
    }

    #[test]
    fn parse_comparison_operators() {
        let script = r#"
simulation {
    payoff { temptation: 7  reward: 5  punishment: 2  sucker: 0 }
    distribution { strategy S: 1 }
    selection_pressure: 1.0
    mutation_rate: 0
    number_of_generation: 1
    matches_per_generation: 1
    rounds_per_match: 1
}
strategy S {
    def react() {
        if round_count >= 3 { return defect }
        return cooperate
    }
}
"#;
        let sim = parse_simulation(script).unwrap();
        assert_eq!(sim.strategies[0].program.rules.len(), 1);
    }

    #[test]
    fn invalid_script_returns_error() {
        let result = parse_simulation("this is not valid");
        assert!(result.is_err());
    }
}
