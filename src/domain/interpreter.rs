use rand::{Rng, RngExt};

use crate::domain::simulation::model::{Action, Camp, CompareOp, Condition, StrategyProgram};

/// Returns the action to play by evaluating rules in order; first matching condition wins, else `default_action`.
pub fn evaluate_program(
    program: &StrategyProgram,
    player_history: &[Action],
    opponent_history: &[Action],
    current_round: u32,
    rng: &mut impl Rng,
) -> Action {
    for (condition, action) in &program.rules {
        if evaluate_condition(
            condition,
            player_history,
            opponent_history,
            current_round,
            rng,
        ) {
            return *action;
        }
    }
    program.default_action
}

pub fn evaluate_condition(
    condition: &Condition,
    player_history: &[Action],
    opponent_history: &[Action],
    current_round: u32,
    rng: &mut impl Rng,
) -> bool {
    match condition {
        Condition::Chance(p) => rng.random_range(0..100) < *p,

        Condition::RoundCompare { op, value } => {
            let round_1based = (current_round + 1) as usize;
            match op {
                CompareOp::Eq => round_1based == *value,
                CompareOp::Ne => round_1based != *value,
                CompareOp::Gt => round_1based > *value,
                CompareOp::Ge => round_1based >= *value,
                CompareOp::Lt => round_1based < *value,
                CompareOp::Le => round_1based <= *value,
            }
        }

        Condition::HistoryMatch {
            camp,
            past_round,
            action,
        } => {
            let history = match camp {
                Camp::Us => player_history,
                Camp::Them => opponent_history,
            };
            // history.them[n] = n round ago
            if *past_round == 0 || *past_round > history.len() {
                return false;
            }
            history[history.len() - past_round] == *action
        }

        Condition::And(condition_a, condition_b) => {
            evaluate_condition(
                condition_a,
                player_history,
                opponent_history,
                current_round,
                rng,
            ) && evaluate_condition(
                condition_b,
                player_history,
                opponent_history,
                current_round,
                rng,
            )
        }

        Condition::Or(condition_a, condition_b) => {
            evaluate_condition(
                condition_a,
                player_history,
                opponent_history,
                current_round,
                rng,
            ) || evaluate_condition(
                condition_b,
                player_history,
                opponent_history,
                current_round,
                rng,
            )
        }

        Condition::Xor(condition_a, condition_b) => {
            evaluate_condition(
                condition_a,
                player_history,
                opponent_history,
                current_round,
                rng,
            ) ^ evaluate_condition(
                condition_b,
                player_history,
                opponent_history,
                current_round,
                rng,
            )
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use rand::{SeedableRng, rngs::StdRng};

    fn rng() -> StdRng {
        StdRng::seed_from_u64(42)
    }

    fn tit_for_tat() -> StrategyProgram {
        StrategyProgram {
            rules: vec![
                (
                    Condition::RoundCompare {
                        op: CompareOp::Eq,
                        value: 1,
                    },
                    Action::Cooperate,
                ),
                (
                    Condition::HistoryMatch {
                        camp: Camp::Them,
                        past_round: 1,
                        action: Action::Defect,
                    },
                    Action::Defect,
                ),
            ],
            default_action: Action::Cooperate,
        }
    }

    #[test]
    fn tit_for_tat_cooperates_on_round_1() {
        let mut rng = rng();
        let action = evaluate_program(&tit_for_tat(), &[], &[], 0, &mut rng);
        assert_eq!(action, Action::Cooperate);
    }

    #[test]
    fn tit_for_tat_retaliates_after_defection() {
        let mut rng = rng();
        let player = [Action::Cooperate];
        let opponent = [Action::Defect];
        let action = evaluate_program(&tit_for_tat(), &player, &opponent, 1, &mut rng);
        assert_eq!(action, Action::Defect);
    }

    #[test]
    fn tit_for_tat_cooperates_after_cooperation() {
        let mut rng = rng();
        let player = [Action::Cooperate];
        let opponent = [Action::Cooperate];
        let action = evaluate_program(&tit_for_tat(), &player, &opponent, 1, &mut rng);
        assert_eq!(action, Action::Cooperate);
    }

    #[test]
    fn round_compare_ge() {
        let mut rng = rng();
        let cond = Condition::RoundCompare {
            op: CompareOp::Ge,
            value: 3,
        };
        assert!(!evaluate_condition(&cond, &[], &[], 0, &mut rng)); // round 1 < 3
        assert!(!evaluate_condition(&cond, &[], &[], 1, &mut rng)); // round 2 < 3
        assert!(evaluate_condition(&cond, &[], &[], 2, &mut rng)); // round 3 >= 3
        assert!(evaluate_condition(&cond, &[], &[], 9, &mut rng)); // round 10 >= 3
    }

    #[test]
    fn history_match_looks_back_correctly() {
        let mut rng = rng();
        let history = [Action::Cooperate, Action::Defect, Action::Cooperate];
        let cond1 = Condition::HistoryMatch {
            camp: Camp::Them,
            past_round: 1,
            action: Action::Cooperate,
        };
        assert!(evaluate_condition(&cond1, &[], &history, 3, &mut rng));
        let cond2 = Condition::HistoryMatch {
            camp: Camp::Them,
            past_round: 2,
            action: Action::Defect,
        };
        assert!(evaluate_condition(&cond2, &[], &history, 3, &mut rng));
    }

    #[test]
    fn history_match_out_of_bounds_returns_false() {
        let mut rng = rng();
        let cond = Condition::HistoryMatch {
            camp: Camp::Them,
            past_round: 5,
            action: Action::Defect,
        };
        assert!(!evaluate_condition(
            &cond,
            &[],
            &[Action::Cooperate],
            1,
            &mut rng
        ));
    }

    #[test]
    fn and_condition() {
        let mut rng = rng();
        let cond = Condition::And(
            Box::new(Condition::Chance(100)),
            Box::new(Condition::Chance(100)),
        );
        assert!(evaluate_condition(&cond, &[], &[], 0, &mut rng));
    }

    #[test]
    fn always_defect_program() {
        let mut rng = rng();
        let program = StrategyProgram {
            rules: vec![],
            default_action: Action::Defect,
        };
        assert_eq!(
            evaluate_program(&program, &[], &[], 0, &mut rng),
            Action::Defect
        );
    }
}
