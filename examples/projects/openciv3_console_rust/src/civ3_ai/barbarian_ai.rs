use py2rust_service_runtime as rt;

#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash, serde::Serialize)]
pub enum BarbarianAction {
    SLEEP,
    DEFEND,
    ATTACK,
    EXPLORE,
}

#[derive(Clone, PartialEq)]
pub struct BarbarianTurn {
    pub unit: i64,
    pub action: BarbarianAction,
    pub moves: Vec<crate::openciv3::unit_movement::MoveResult>,
}

// Python: civ3_ai/barbarian_ai.py:32
pub(crate) fn should_wake(
    game: &crate::openciv3::game_state::GameState,
    unit: &crate::openciv3::units::Unit,
) -> rt::Result<bool> {
    let mut tile: Option<crate::openciv3::world::Tile> =
        crate::openciv3::world::WorldMap__tile_at(&(game).world, (unit).x, (unit).y)?;
    if (tile).is_none() {
        return Err("Barbarian is outside the map".to_string().into());
    }
    let mut visible: std::collections::BTreeSet<(i64, i64)> = {
        let __call_1317_0 = &(game).world;
        let __call_1317_1 = (&tile).as_ref().ok_or("expected a value")?;
        let __call_1317_2 = &((&(&(game).scenario).rules).terrains.clone());
        let __call_1317_default_2 = false;
        let __call_1317_default_3 = 2i64;
        crate::openciv3::visibility::unit_sight(
            __call_1317_0,
            __call_1317_1,
            __call_1317_default_2,
            __call_1317_default_3,
            __call_1317_2,
        )
    }?;
    Ok((({
        let mut __comprehension_result_1319: Vec<bool> = Vec::new();
        let __comprehension_source_1318 = (&visible);
        for point in __comprehension_source_1318.iter() {
            __comprehension_result_1319.push({
                let __needle = (*point).clone();
                let __container = &(game).ownership;
                __container.contains_key(&__needle)
            });
        }
        __comprehension_result_1319
    })
    .into_iter()
    .any(|__value| __value)
        || ({
            let mut __comprehension_result_1321: Vec<bool> = Vec::new();
            let __comprehension_source_1320 = (&(game).units);
            for other in __comprehension_source_1320.iter() {
                __comprehension_result_1321.push(
                    (((other).owner != (unit).owner) && {
                        let __needle = ((other).x, (other).y);
                        let __container = &visible;
                        __container.contains(&__needle)
                    }),
                );
            }
            __comprehension_result_1321
        })
        .into_iter()
        .any(|__value| __value)))
}

// Python: civ3_ai/barbarian_ai.py:41
pub(crate) fn play_barbarian_unit_state(
    mut game: crate::openciv3::game_state::GameState,
    mut unit: crate::openciv3::units::Unit,
    mut rng: rt::Random,
) -> rt::Result<(crate::openciv3::units::Unit, BarbarianTurn)> {
    if (((unit).owner != 0i64)
        || !(({
            let mut __comprehension_result_1323: Vec<bool> = Vec::new();
            let __comprehension_source_1322 = (&(game).units);
            for other in __comprehension_source_1322.iter() {
                __comprehension_result_1323.push(((other).id == (unit).id));
            }
            __comprehension_result_1323
        })
        .into_iter()
        .any(|__value| __value)))
    {
        return Err("Expected a live barbarian unit".to_string().into());
    }
    let mut activity: i64 = (game).barbarian_activity;
    if {
        let __needle = activity;
        let __container = &({
            let __tuple_value = &((
                (1i64).checked_neg().ok_or("integer overflow")?,
                0i64,
                1i64,
                2i64,
                3i64,
            ));
            vec![
                __tuple_value.0.clone(),
                __tuple_value.1.clone(),
                __tuple_value.2.clone(),
                __tuple_value.3.clone(),
                __tuple_value.4.clone(),
            ]
        });
        !__container.contains(&__needle)
    } {
        return Err("Invalid barbarian activity".to_string().into());
    }
    if (activity == (1i64).checked_neg().ok_or("integer overflow")?) {
        return Ok((
            unit.clone(),
            BarbarianTurn {
                unit: (unit).id,
                action: BarbarianAction::SLEEP,
                moves: vec![],
            },
        ));
    }
    if should_wake(&game, &unit)? {
        unit = crate::openciv3::unit_turns::wake_unit_state(unit)?;
    }
    if (unit).fortified {
        return Ok((
            unit.clone(),
            BarbarianTurn {
                unit: (unit).id,
                action: BarbarianAction::SLEEP,
                moves: vec![],
            },
        ));
    }
    let mut tile: Option<crate::openciv3::world::Tile> =
        crate::openciv3::world::WorldMap__tile_at(&(game).world, (unit).x, (unit).y)?;
    if !((tile).is_some()) {
        rt::assertion(false, &("".to_string()))?;
    }
    let mut alone_in_camp: bool =
        ((((*(tile).as_ref().ok_or("expected a value")?).clone()).overlays & 128i64) != 0
            && (({
                let mut __comprehension_result_1325: Vec<bool> = Vec::new();
                let __comprehension_source_1324 = (&(game).units);
                for other in __comprehension_source_1324.iter() {
                    __comprehension_result_1325
                        .push((((other).x, (other).y) == ((unit).x, (unit).y)));
                }
                __comprehension_result_1325
            })
            .into_iter()
            .map(|value| value as i64)
            .sum::<i64>()
                == 1i64));
    (((&(game).visibility)
        .get(&((unit).owner))
        .ok_or("missing dict key")?)
    .exploration_targets
    .clone())
    .remove(&((unit).id));
    if !(alone_in_camp) {
        let mut combat: Option<crate::civ3_ai::combat_ai::CombatPlan> =
            crate::civ3_ai::combat_ai::plan_combat(&game, &unit)?;
        let mut engage: bool = ((combat).is_some()
            && ((activity != 0i64)
                && ((activity == 3i64)
                    || (rt::random_randrange(&rng, 0i64, 100i64)?
                        < (if (activity == 2i64) { 75i64 } else { 50i64 })))));
        if engage {
            let mut moves: Vec<crate::openciv3::unit_movement::MoveResult> = vec![];
            while ((combat).is_some() && ((unit).movement_remaining > 0.0001f64)) {
                let mut point: (i64, i64) = rt::at(
                    &((((*(combat.clone()).as_ref().ok_or("expected a value")?).clone())
                        .path
                        .clone())
                    .steps
                    .clone()),
                    0i64,
                )?;
                let mut step: crate::civ3_ai::combat_ai::CombatStep = {
                    let __call_1326_0 = &game;
                    let __call_1326_1 = unit.clone();
                    let __call_1326_2 = (*(combat).as_ref().ok_or("expected a value")?).clone();
                    let __call_1326_3 = rng.clone();
                    crate::civ3_ai::combat_ai::advance_combat_plan(
                        __call_1326_0,
                        __call_1326_1,
                        __call_1326_2,
                        __call_1326_3,
                    )
                }?;
                combat = (step).plan.clone();
                if (&(step).movement).is_some() {
                    unit = crate::openciv3::unit_movement::apply_move_result(
                        unit,
                        &point,
                        (&(step).movement).as_ref().ok_or("expected a value")?,
                    )?;
                    {
                        moves.push(
                            (*((step).movement.clone())
                                .as_ref()
                                .ok_or("expected a value")?)
                            .clone(),
                        );
                    };
                    if (((*((step).movement.clone())
                        .as_ref()
                        .ok_or("expected a value")?)
                    .clone())
                    .status
                    .clone()
                        == crate::openciv3::unit_movement::MoveStatus::EXHAUSTED)
                    {
                        break;
                    }
                }
            }
            return Ok((
                unit.clone(),
                BarbarianTurn {
                    unit: (unit).id,
                    action: BarbarianAction::ATTACK,
                    moves: (moves).iter().cloned().collect::<Vec<_>>(),
                },
            ));
        }
        let mut explore: bool = ((activity != 0i64)
            && (rt::random_randrange(&rng, 0i64, 100i64)?
                < (if (activity == 3i64) { 50i64 } else { 75i64 })));
        if explore {
            let mut exploration: Option<crate::civ3_ai::explorer_ai::ExplorationPlan> =
                crate::civ3_ai::explorer_ai::plan_exploration(&game, &unit, true)?;
            if (exploration).is_some() {
                let mut moves: Vec<crate::openciv3::unit_movement::MoveResult> = vec![];
                while ((exploration).is_some() && ((unit).movement_remaining > 0.0001f64)) {
                    let mut point: (i64, i64) = rt::at(
                        &((((*(exploration.clone()).as_ref().ok_or("expected a value")?).clone())
                            .path
                            .clone())
                        .steps
                        .clone()),
                        0i64,
                    )?;
                    let mut result: crate::civ3_ai::explorer_ai::ExplorationStep = {
                        let __call_1327_0 = game.clone();
                        let __call_1327_1 = unit.clone();
                        let __call_1327_2 = (&exploration).as_ref().ok_or("expected a value")?;
                        let __call_1327_3 = &(Some(rng.clone()));
                        crate::civ3_ai::explorer_ai::advance_exploration_plan(
                            __call_1327_0,
                            __call_1327_1,
                            __call_1327_2,
                            __call_1327_3,
                        )
                    }?;
                    exploration = (result).plan.clone();
                    if (&(result).movement).is_some() {
                        unit = crate::openciv3::unit_movement::apply_move_result(
                            unit,
                            &point,
                            (&(result).movement).as_ref().ok_or("expected a value")?,
                        )?;
                        {
                            moves.push(
                                (*((result).movement.clone())
                                    .as_ref()
                                    .ok_or("expected a value")?)
                                .clone(),
                            );
                        };
                        if (((*((result).movement.clone())
                            .as_ref()
                            .ok_or("expected a value")?)
                        .clone())
                        .status
                        .clone()
                            == crate::openciv3::unit_movement::MoveStatus::EXHAUSTED)
                        {
                            break;
                        }
                    }
                }
                return Ok((
                    unit.clone(),
                    BarbarianTurn {
                        unit: (unit).id,
                        action: BarbarianAction::EXPLORE,
                        moves: (moves).iter().cloned().collect::<Vec<_>>(),
                    },
                ));
            }
        }
    }
    unit = crate::openciv3::unit_turns::fortify_unit_state(unit)?;
    Ok((
        unit.clone(),
        BarbarianTurn {
            unit: (unit).id,
            action: BarbarianAction::DEFEND,
            moves: vec![],
        },
    ))
}

// Python: civ3_ai/barbarian_ai.py:92
pub(crate) fn play_barbarian_unit(
    game: &crate::openciv3::game_state::GameState,
    unit: &crate::openciv3::units::Unit,
    mut rng: rt::Random,
) -> rt::Result<BarbarianTurn> {
    let (_, mut report): (crate::openciv3::units::Unit, BarbarianTurn) = {
        let __call_1328_0 = (*game).clone();
        let __call_1328_1 = (*unit).clone();
        let __call_1328_2 = rng.clone();
        play_barbarian_unit_state(__call_1328_0, __call_1328_1, __call_1328_2)
    }?;
    Ok(report)
}

// Python: civ3_ai/barbarian_ai.py:97
pub(crate) fn play_barbarian_turn(
    mut game: crate::openciv3::game_state::GameState,
    mut rng: rt::Random,
) -> rt::Result<Vec<BarbarianTurn>> {
    let (mut game, mut reports): (crate::openciv3::game_state::GameState, Vec<BarbarianTurn>) = {
        let __call_1329_0 = game;
        let __call_1329_1 = rng.clone();
        play_barbarian_turn_state(__call_1329_0, __call_1329_1)
    }?;
    Ok(reports)
}

/// Play the barbarian movement phase once; the initial skipped phase stays skipped.
// Python: civ3_ai/barbarian_ai.py:102
pub(crate) fn play_barbarian_turn_state(
    mut game: crate::openciv3::game_state::GameState,
    mut rng: rt::Random,
) -> rt::Result<(crate::openciv3::game_state::GameState, Vec<BarbarianTurn>)> {
    if ({
        let __source = &(game).players;
        let __key = 0i64;
        &__source[rt::index(__source.len(), __key)?]
    })
    .has_played_current_turn
    {
        return Err("Barbarian movement phase already ended".to_string().into());
    }
    let mut reports: Vec<BarbarianTurn> = vec![];
    for mut unit in (&(game).units).iter().cloned().collect::<Vec<_>>() {
        if (((unit).owner != 0i64)
            || !(({
                let mut __comprehension_result_1331: Vec<bool> = Vec::new();
                let __comprehension_source_1330 = (&(game).units);
                for other in __comprehension_source_1330.iter() {
                    __comprehension_result_1331.push(((other).id == (unit).id));
                }
                __comprehension_result_1331
            })
            .into_iter()
            .any(|__value| __value)))
        {
            continue;
        }
        let (mut unit, mut report): (crate::openciv3::units::Unit, BarbarianTurn) = {
            let __call_1332_0 = game.clone();
            let __call_1332_1 = unit.clone();
            let __call_1332_2 = rng.clone();
            play_barbarian_unit_state(__call_1332_0, __call_1332_1, __call_1332_2)
        }?;
        {
            reports.push(report.clone());
        };
        let mut unit_index: Option<i64> = {
            let __find_source_1333 = ((game).units.clone())
                .into_iter()
                .enumerate()
                .map(|(__index, __value)| (__index as i64 + 0i64, __value))
                .collect::<Vec<_>>();
            let mut __find_result_1333: Option<i64> = None;
            for (index, candidate) in __find_source_1333.into_iter() {
                if ((candidate).id == (unit).id) {
                    __find_result_1333 = Some(index);
                    break;
                }
            }
            __find_result_1333
        };
        if (unit_index).is_some() {
            {
                let __index = rt::index(
                    game.units.len(),
                    (*(unit_index).as_ref().ok_or("expected a value")?).clone(),
                )?;
                game.units[__index] = unit;
            }
        }
    }
    if (((reports).len() as i64) != 0i64) {
        game.visibility = {
            let __call_1334_0 = &(game).world;
            let __call_1334_1 = &(game).cities;
            let __call_1334_2 = &(game).units;
            let __call_1334_3 = &(&(game).scenario).rules;
            let __call_1334_4 = &(game).ownership;
            let __call_1334_5 = (game).visibility.clone();
            let __call_1334_6 = &(Some(0i64));
            let __call_1334_default_6 = None;
            crate::openciv3::visibility::update_visibility(
                __call_1334_0,
                __call_1334_1,
                __call_1334_2,
                __call_1334_3,
                __call_1334_4,
                __call_1334_5,
                __call_1334_default_6,
                __call_1334_6,
            )
        }?;
    }
    let (mut game, mut movement_end): (
        crate::openciv3::game_state::GameState,
        crate::openciv3::turn_phases::MovementEnd,
    ) = {
        let __call_1335_0 = game.clone();
        let __call_1335_1 = 0i64;
        let __call_1335_2 = rng.clone();
        crate::openciv3::turn_phases::end_player_movement_state(
            __call_1335_0,
            __call_1335_1,
            __call_1335_2,
        )
    }?;
    Ok((game, (reports).iter().cloned().collect::<Vec<_>>()))
}
