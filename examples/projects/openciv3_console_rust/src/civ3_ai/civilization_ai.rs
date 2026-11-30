use py2rust_service_runtime as rt;

#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash, serde::Serialize)]
pub enum MissionTask {
    SETTLER,
    ESCORT,
}

#[derive(Clone, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct AITradePause {
    pub offer: crate::openciv3::trading::TradeDeal,
}

#[derive(Clone, PartialEq)]
pub struct AIUnitTurn {
    pub unit: i64,
    pub moves: Vec<crate::openciv3::unit_movement::MoveResult>,
    pub bombing: Option<crate::openciv3::bombardment::BombardResult>,
    pub rebase: Option<crate::openciv3::air_missions::AirBase>,
}

#[derive(Clone, PartialEq)]
pub struct _TradeSession {
    pub game: crate::openciv3::game_state::GameState,
    pub owner: i64,
    pub turn: i64,
    pub rng: rt::Random,
    pub next_recipient: i64,
    pub pending: Option<AITradePause>,
    pub automated_human: bool,
}

pub struct CivilizationAI {
    pub plans: indexmap::IndexMap<i64, Box<dyn std::any::Any>>,
    pub strategy_updates: indexmap::IndexMap<i64, crate::civ3_ai::strategic_ai::StrategyUpdate>,
    pub _trade_session: Option<_TradeSession>,
    pub last_game: Option<crate::openciv3::game_state::GameState>,
    pub last_step: String,
    pub last_unit: Option<crate::openciv3::units::Unit>,
}

impl Clone for CivilizationAI {
    fn clone(&self) -> Self {
        Self {
            plans: (self.plans)
                .iter()
                .map(|(__key, __value)| {
                    (__key.clone(), {
                        let __union_source = &(__value);
                        if let Some(__value) =
                            __union_source.downcast_ref::<crate::civ3_ai::combat_ai::CombatPlan>()
                        {
                            Box::new(__value.clone()) as Box<dyn std::any::Any>
                        } else {
                            if let Some(__value) = __union_source
                                .downcast_ref::<crate::civ3_ai::defender_ai::DefensePlan>(
                            ) {
                                Box::new(__value.clone()) as Box<dyn std::any::Any>
                            } else {
                                if let Some(__value) = __union_source
                                    .downcast_ref::<crate::civ3_ai::explorer_ai::ExplorationPlan>(
                                ) {
                                    Box::new(__value.clone()) as Box<dyn std::any::Any>
                                } else {
                                    if let Some(__value) = __union_source
                                        .downcast_ref::<crate::civ3_ai::worker_ai::WorkerPlan>(
                                    ) {
                                        Box::new(__value.clone()) as Box<dyn std::any::Any>
                                    } else {
                                        if let Some(__value) =
                                            __union_source.downcast_ref::<MissionTask>()
                                        {
                                            Box::new(__value.clone()) as Box<dyn std::any::Any>
                                        } else {
                                            panic!("unsupported union value")
                                        }
                                    }
                                }
                            }
                        }
                    })
                })
                .collect::<indexmap::IndexMap<_, _>>(),
            strategy_updates: (self.strategy_updates).clone(),
            _trade_session: (self._trade_session).clone(),
            last_game: (self.last_game).clone(),
            last_step: (self.last_step).clone(),
            last_unit: (self.last_unit).clone(),
        }
    }
}

impl PartialEq for CivilizationAI {
    fn eq(&self, other: &Self) -> bool {
        (self.plans).len() == (other.plans).len() && (self.plans).iter().all(|(__key, __left)| {
            (other.plans)
                .get(__key)
                .map(|__right| {
                    if let Some(__left) =
                        (__left).downcast_ref::<crate::civ3_ai::combat_ai::CombatPlan>()
                    {
                        (__right).downcast_ref::<crate::civ3_ai::combat_ai::CombatPlan>()
                            == Some(__left)
                    } else {
                        if let Some(__left) =
                            (__left).downcast_ref::<crate::civ3_ai::defender_ai::DefensePlan>()
                        {
                            (__right).downcast_ref::<crate::civ3_ai::defender_ai::DefensePlan>()
                                == Some(__left)
                        } else {
                            if let Some(__left) = (__left)
                                .downcast_ref::<crate::civ3_ai::explorer_ai::ExplorationPlan>(
                            ) {
                                (__right)
                                    .downcast_ref::<crate::civ3_ai::explorer_ai::ExplorationPlan>()
                                    == Some(__left)
                            } else {
                                if let Some(__left) =
                                    (__left).downcast_ref::<crate::civ3_ai::worker_ai::WorkerPlan>()
                                {
                                    (__right)
                                        .downcast_ref::<crate::civ3_ai::worker_ai::WorkerPlan>()
                                        == Some(__left)
                                } else {
                                    if let Some(__left) = (__left).downcast_ref::<MissionTask>() {
                                        (__right).downcast_ref::<MissionTask>() == Some(__left)
                                    } else {
                                        false
                                    }
                                }
                            }
                        }
                    }
                })
                .unwrap_or(false)
        }) && (self.strategy_updates) == (other.strategy_updates)
            && (self._trade_session) == (other._trade_session)
            && (self.last_game) == (other.last_game)
            && (self.last_step) == (other.last_step)
            && (self.last_unit) == (other.last_unit)
    }
}

// Python: civ3_ai/civilization_ai.py:48
pub(crate) fn _store_unit(
    mut game: crate::openciv3::game_state::GameState,
    unit: &crate::openciv3::units::Unit,
) -> rt::Result<crate::openciv3::game_state::GameState> {
    let mut index: Option<i64> = {
        let __find_source_6 = ((game).units.clone())
            .into_iter()
            .enumerate()
            .map(|(__index, __value)| (__index as i64 + 0i64, __value))
            .collect::<Vec<_>>();
        let mut __find_result_6: Option<i64> = None;
        for (index, candidate) in __find_source_6.into_iter() {
            if ((candidate).id == (unit).id) {
                __find_result_6 = Some(index);
                break;
            }
        }
        __find_result_6
    };
    if (index).is_some() {
        {
            let __index = rt::index(
                game.units.len(),
                (*(index).as_ref().ok_or("expected a value")?).clone(),
            )?;
            game.units[__index] = (*unit).clone();
        }
    }
    Ok(game)
}

// Python: civ3_ai/civilization_ai.py:79
pub(crate) fn _play_aircraft(
    game: &crate::openciv3::game_state::GameState,
    unit: &crate::openciv3::units::Unit,
    mut rng: rt::Random,
) -> rt::Result<AIUnitTurn> {
    let mut prototype: crate::openciv3::unit_rules::UnitPrototype =
        rt::at(&(&(&(game).scenario).rules).units, (unit).prototype)?;
    let mut origin: Option<crate::openciv3::world::Tile> =
        crate::openciv3::world::WorldMap__tile_at(&(game).world, (unit).x, (unit).y)?;
    if !((origin).is_some()) {
        rt::assertion(false, &("".to_string()))?;
    }
    if (((prototype).orders & 274877906944i64) != 0
        && crate::openciv3::bombardment::can_bombard(game, unit)?)
    {
        let mut opponents: std::collections::BTreeSet<i64> = {
            let mut __comprehension_result_8: std::collections::BTreeSet<i64> =
                std::collections::BTreeSet::new();
            let __comprehension_source_7 = ((game).players.clone());
            for player in __comprehension_source_7.into_iter() {
                if crate::openciv3::diplomacy::Diplomacy__at_war(
                    &(game).diplomacy,
                    (unit).owner,
                    (player).civilization,
                )? {
                    __comprehension_result_8.insert((player).civilization);
                }
            }
            __comprehension_result_8
        };
        let mut points: std::collections::BTreeSet<(i64, i64)> = {
            let mut __comprehension_result_10: std::collections::BTreeSet<(i64, i64)> =
                std::collections::BTreeSet::new();
            let __comprehension_source_9 = (&(game).cities);
            for city in __comprehension_source_9.iter() {
                if {
                    let __needle = (city).owner;
                    let __container = &opponents;
                    __container.contains(&__needle)
                } {
                    __comprehension_result_10.insert(((city).x, (city).y));
                }
            }
            __comprehension_result_10
        };
        (points).extend({
            let mut __comprehension_result_12: Vec<(i64, i64)> = Vec::new();
            let __comprehension_source_11 = (&(game).units);
            for enemy in __comprehension_source_11.iter() {
                if ({
                    let __needle = (enemy).owner;
                    let __container = &opponents;
                    __container.contains(&__needle)
                } && (&(enemy).transported_by).is_none())
                {
                    __comprehension_result_12.push(((enemy).x, (enemy).y));
                }
            }
            __comprehension_result_12
        });
        let mut visible: std::collections::BTreeSet<(i64, i64)> = ((&(game).visibility)
            .get(&((unit).owner))
            .ok_or("missing dict key")?)
        .visible
        .clone();
        let mut targets: Vec<crate::openciv3::world::Tile> = {
            let mut __comprehension_result_15: Vec<crate::openciv3::world::Tile> = Vec::new();
            let mut tile: Option<crate::openciv3::world::Tile>;
            let __comprehension_source_13 = ({
                let __set_left = points.clone();
                let __set_right = visible.clone();
                let mut __result = std::collections::BTreeSet::new();
                for __item in __set_left.intersection(&__set_right) {
                    __result.insert(__item.clone());
                }
                __result
            });
            for point in __comprehension_source_13.into_iter() {
                if ({
                    tile = {
                        let __star_args_14: Vec<i64> = {
                            let __tuple_value = &(point.clone());
                            vec![__tuple_value.0.clone(), __tuple_value.1.clone()]
                        };
                        if !(2..=2).contains(&__star_args_14.len()) {
                            return Err("wrong function argument count".into());
                        }
                        crate::openciv3::world::WorldMap__tile_at(
                            &(game).world,
                            rt::at(&__star_args_14, 0 as i64)?,
                            rt::at(&__star_args_14, 1 as i64)?,
                        )?
                    };
                    tile.clone()
                })
                .is_some()
                {
                    __comprehension_result_15
                        .push((*(tile.clone()).as_ref().ok_or("expected a value")?).clone());
                }
            }
            __comprehension_result_15
        };
        let mut candidates: Vec<((bool, i64, i64, i64), crate::openciv3::world::Tile)> = vec![];
        for mut tile in (targets).iter() {
            let mut target: Option<crate::openciv3::bombardment::BombardTarget> = {
                let __call_16_0 = game;
                let __call_16_1 = unit;
                let __call_16_2 = tile;
                let __call_16_3 = true;
                crate::openciv3::bombardment::bombard_target(
                    __call_16_0,
                    __call_16_1,
                    __call_16_2,
                    __call_16_3,
                )
            }?;
            if (target).is_some() {
                let mut priority: (bool, i64, i64, i64) = (
                    (((*(target).as_ref().ok_or("expected a value")?).clone())
                        .kind
                        .clone()
                        != crate::openciv3::bombardment::BombardKind::UNIT),
                    crate::strategy::grid::distance(
                        &({
                            let __structural_value = &(game).world;
                            crate::strategy::grid::DistanceMap {
                                width: (__structural_value).width,
                                height: (__structural_value).height,
                                wrap_x: (__structural_value).wrap_x,
                                wrap_y: (__structural_value).wrap_y,
                            }
                        }),
                        &({
                            let __structural_optional = &origin;
                            {
                                let __structural_value =
                                    (__structural_optional).as_ref().ok_or("expected a value")?;
                                crate::strategy::grid::GridPoint {
                                    x: (__structural_value).x,
                                    y: (__structural_value).y,
                                }
                            }
                        }),
                        &({
                            let __structural_value = tile;
                            crate::strategy::grid::GridPoint {
                                x: (__structural_value).x,
                                y: (__structural_value).y,
                            }
                        }),
                    )?,
                    (tile).y,
                    (tile).x,
                );
                {
                    candidates.push((priority, (*tile).clone()));
                };
            }
        }
        if (((candidates).len() as i64) != 0i64) {
            let (_, mut tile): ((bool, i64, i64, i64), crate::openciv3::world::Tile) = {
                let __values = &candidates;
                let mut __items = __values.iter();
                let mut __best = __items.next().ok_or("min() arg is an empty sequence")?;
                let mut __best_key = {
                    let candidate = (*__best).clone();
                    (candidate).0.clone()
                };
                for __candidate in __items {
                    let __key = {
                        let candidate = (*__candidate).clone();
                        (candidate).0.clone()
                    };
                    if __key < __best_key {
                        __best = __candidate;
                        __best_key = __key;
                    }
                }
                (*__best).clone()
            };
            let mut result: crate::openciv3::bombardment::BombardResult = {
                let __call_17_0 = game;
                let __call_17_1 = unit;
                let __call_17_2 = &tile;
                let __call_17_3 = rng.clone();
                let __call_17_4 = true;
                crate::openciv3::bombardment::fire_bombardment(
                    __call_17_0,
                    __call_17_1,
                    __call_17_2,
                    __call_17_3,
                    __call_17_4,
                )
            }?;
            return Ok(AIUnitTurn {
                unit: (unit).id,
                moves: vec![],
                bombing: Some(result),
                rebase: None,
            });
        }
        if (!(targets.clone()).is_empty() && crate::openciv3::air_missions::can_rebase(game, unit)?)
        {
            let mut base: Option<crate::openciv3::world::Tile> = _forward_airbase(
                game,
                unit,
                (&origin).as_ref().ok_or("expected a value")?,
                &targets,
            )?;
            if (base).is_some() {
                return Ok(AIUnitTurn {
                    unit: (unit).id,
                    moves: vec![],
                    rebase: Some(crate::openciv3::air_missions::rebase_aircraft(
                        (*game).clone(),
                        (*unit).clone(),
                        (&base).as_ref().ok_or("expected a value")?,
                    )?),
                    bombing: None,
                });
            }
        }
    }
    crate::openciv3::unit_turns::skip_unit_turn(game, (*unit).clone())?;
    Ok(AIUnitTurn {
        unit: (unit).id,
        moves: vec![],
        bombing: None,
        rebase: None,
    })
}

// Python: civ3_ai/civilization_ai.py:109
pub(crate) fn _forward_airbase(
    game: &crate::openciv3::game_state::GameState,
    unit: &crate::openciv3::units::Unit,
    origin: &crate::openciv3::world::Tile,
    targets: &[crate::openciv3::world::Tile],
) -> rt::Result<Option<crate::openciv3::world::Tile>> {
    let mut radius: i64 = crate::openciv3::unit_rules::UnitPrototype__bombardment_range({
        let __source = &(&(&(game).scenario).rules).units;
        let __key = (unit).prototype;
        &__source[rt::index(__source.len(), __key)?]
    })?;

    let mut current: (i64, i64) = _forward_airbase__airbase_score(targets, game, radius, origin)?;
    let mut bases: Vec<crate::openciv3::world::Tile> = {
        let mut __comprehension_result_19: Vec<crate::openciv3::world::Tile> = Vec::new();
        let mut tile: Option<crate::openciv3::world::Tile>;
        let __comprehension_source_18 = ((game).cities.clone());
        for city in __comprehension_source_18.into_iter() {
            if (((city).owner == (unit).owner)
                && (({
                    tile = crate::openciv3::world::WorldMap__tile_at(
                        &(game).world,
                        (city).x,
                        (city).y,
                    )?;
                    tile.clone()
                })
                .is_some()
                    && (crate::openciv3::air_missions::rebase_destination(
                        game,
                        unit,
                        (&tile).as_ref().ok_or("expected a value")?,
                    )?)
                    .is_some()))
            {
                __comprehension_result_19
                    .push((*(tile.clone()).as_ref().ok_or("expected a value")?).clone());
            }
        }
        __comprehension_result_19
    };
    let mut best: Option<crate::openciv3::world::Tile> = '__extreme: {
        let __values = &bases;
        let mut __items = __values.iter();
        let Some(mut __best) = __items.next() else {
            break '__extreme None;
        };
        let mut __best_key = {
            let base = (*__best).clone();
            (
                _forward_airbase__airbase_score(targets, game, radius, &base)?,
                (crate::strategy::grid::distance(
                    &({
                        let __structural_value = &(game).world;
                        crate::strategy::grid::DistanceMap {
                            width: (__structural_value).width,
                            height: (__structural_value).height,
                            wrap_x: (__structural_value).wrap_x,
                            wrap_y: (__structural_value).wrap_y,
                        }
                    }),
                    &({
                        let __structural_value = origin;
                        crate::strategy::grid::GridPoint {
                            x: (__structural_value).x,
                            y: (__structural_value).y,
                        }
                    }),
                    &({
                        let __structural_value = &base;
                        crate::strategy::grid::GridPoint {
                            x: (__structural_value).x,
                            y: (__structural_value).y,
                        }
                    }),
                )?)
                .checked_neg()
                .ok_or("integer overflow")?,
                ((base).y).checked_neg().ok_or("integer overflow")?,
                ((base).x).checked_neg().ok_or("integer overflow")?,
            )
        };
        for __candidate in __items {
            let __key = {
                let base = (*__candidate).clone();
                (
                    _forward_airbase__airbase_score(targets, game, radius, &base)?,
                    (crate::strategy::grid::distance(
                        &({
                            let __structural_value = &(game).world;
                            crate::strategy::grid::DistanceMap {
                                width: (__structural_value).width,
                                height: (__structural_value).height,
                                wrap_x: (__structural_value).wrap_x,
                                wrap_y: (__structural_value).wrap_y,
                            }
                        }),
                        &({
                            let __structural_value = origin;
                            crate::strategy::grid::GridPoint {
                                x: (__structural_value).x,
                                y: (__structural_value).y,
                            }
                        }),
                        &({
                            let __structural_value = &base;
                            crate::strategy::grid::GridPoint {
                                x: (__structural_value).x,
                                y: (__structural_value).y,
                            }
                        }),
                    )?)
                    .checked_neg()
                    .ok_or("integer overflow")?,
                    ((base).y).checked_neg().ok_or("integer overflow")?,
                    ((base).x).checked_neg().ok_or("integer overflow")?,
                )
            };
            if __key > __best_key {
                __best = __candidate;
                __best_key = __key;
            }
        }
        Some((*__best).clone())
    };
    Ok((if ((best).is_some()
        && (_forward_airbase__airbase_score(
            targets,
            game,
            radius,
            (&best).as_ref().ok_or("expected a value")?,
        )? > current))
    {
        best.clone()
    } else {
        None
    }))
}

// Python: civ3_ai/civilization_ai.py:135
pub(crate) fn CivilizationAI__pending_trade(
    self_: &CivilizationAI,
) -> rt::Result<Option<AITradePause>> {
    Ok((if (&(self_)._trade_session).is_some() {
        ((*((self_)._trade_session.clone())
            .as_ref()
            .ok_or("expected a value")?)
        .clone())
        .pending
        .clone()
    } else {
        None
    }))
}

/// Run a turn, returning a human offer when diplomacy needs a response.
// Python: civ3_ai/civilization_ai.py:138
pub(crate) fn CivilizationAI__play_turn(
    mut self_: &mut CivilizationAI,
    mut game: crate::openciv3::game_state::GameState,
    mut owner: i64,
    mut rng: rt::Random,
    mut automated_human: bool,
) -> rt::Result<Box<dyn std::any::Any>> {
    self_.last_game = None;
    if (&(self_)._trade_session).is_some() {
        return Err(
            "Respond to the pending trade before starting another AI turn"
                .to_string()
                .into(),
        );
    }
    let mut player: crate::openciv3::players::Player = rt::at(&(game).players, owner)?;
    if (((player).human && !(automated_human))
        || (crate::openciv3::players::Player__barbarian(&player)?
            || (!((player).included) || ((player).defeated || (player).has_played_current_turn))))
    {
        return Err(
            "AI turn requires an active civilization with an unfinished phase"
                .to_string()
                .into(),
        );
    }
    let (mut player, mut update): (
        crate::openciv3::players::Player,
        Option<crate::civ3_ai::strategic_ai::StrategyUpdate>,
    ) = {
        let __call_20_0 = &game;
        let __call_20_1 = player.clone();
        let __call_20_2 = rng.clone();
        let __call_20_3 = automated_human;
        crate::civ3_ai::strategic_ai::reevaluate_priorities_state(
            __call_20_0,
            __call_20_1,
            __call_20_2,
            __call_20_3,
        )
    }?;
    if (update).is_some() {
        self_.strategy_updates.insert(
            owner,
            (*(update).as_ref().ok_or("expected a value")?).clone(),
        );
    }
    player = {
        let __call_21_0 = &game;
        let __call_21_1 = player;
        let __call_21_2 = automated_human;
        crate::openciv3::research::pick_ai_research_state(__call_21_0, __call_21_1, __call_21_2)
    }?;
    {
        let __index = rt::index(game.players.len(), owner)?;
        game.players[__index] = player;
    }
    if (rt::random_randrange(&rng, 0i64, 100i64)? < 25i64) {
        self_._trade_session = Some(_TradeSession {
            game: game.clone(),
            owner: owner,
            turn: (game).turn,
            rng: rng.clone(),
            automated_human: automated_human,
            next_recipient: 0i64,
            pending: None,
        });
        return CivilizationAI___continue_trading(&mut self_);
    }
    Ok(Box::new({
        let __call_22_0 = &mut self_;
        let __call_22_1 = &game;
        let __call_22_2 = owner;
        let __call_22_3 = rng.clone();
        let __call_22_4 = automated_human;
        CivilizationAI___finish_turn(
            __call_22_0,
            __call_22_1,
            __call_22_2,
            __call_22_3,
            __call_22_4,
        )
    }?) as Box<dyn std::any::Any>)
}

// Python: civ3_ai/civilization_ai.py:158
pub(crate) fn CivilizationAI___finish_turn(
    mut self_: &mut CivilizationAI,
    game: &crate::openciv3::game_state::GameState,
    mut owner: i64,
    mut rng: rt::Random,
    mut automated_human: bool,
) -> rt::Result<Vec<AIUnitTurn>> {
    let mut reports: Vec<AIUnitTurn> = {
        let __call_23_0 = &mut self_;
        let __call_23_1 = (*game).clone();
        let __call_23_2 = owner;
        let __call_23_3 = rng.clone();
        let __call_23_4 = automated_human;
        CivilizationAI__play_movement(
            __call_23_0,
            __call_23_1,
            __call_23_2,
            __call_23_3,
            __call_23_4,
        )
    }?;
    {
        let __call_24_0 = game;
        let __call_24_1 = rt::at(&(game).players, owner)?;
        let __call_24_2 = automated_human;
        crate::civ3_ai::economic_ai::adjust_sliders(__call_24_0, __call_24_1, __call_24_2)
    }?;
    Ok(reports)
}

// Python: civ3_ai/civilization_ai.py:164
pub(crate) fn CivilizationAI___continue_trading(
    mut self_: &mut CivilizationAI,
) -> rt::Result<Box<dyn std::any::Any>> {
    let mut session: Option<_TradeSession> = (self_)._trade_session.clone();
    if !((session).is_some()) {
        rt::assertion(false, &("".to_string()))?;
    }
    while (((*(session.clone()).as_ref().ok_or("expected a value")?).clone()).next_recipient
        < (((((*(session.clone()).as_ref().ok_or("expected a value")?).clone())
            .game
            .clone())
        .players
        .clone())
        .len() as i64))
    {
        let mut other: i64 =
            ((*(session.clone()).as_ref().ok_or("expected a value")?).clone()).next_recipient;
        session.as_mut().ok_or("expected a value")?.next_recipient =
            (((*(session.clone()).as_ref().ok_or("expected a value")?).clone()).next_recipient)
                .checked_add(1i64)
                .ok_or("integer overflow")?;
        let mut offer: Option<crate::openciv3::trading::TradeDeal> =
            crate::openciv3::trading::propose_technology_trade(
                &(((*(session.clone()).as_ref().ok_or("expected a value")?).clone())
                    .game
                    .clone()),
                ((*(session.clone()).as_ref().ok_or("expected a value")?).clone()).owner,
                other,
            )?;
        if (offer).is_none() {
            offer = crate::openciv3::trading::propose_resource_trade(
                &(((*(session.clone()).as_ref().ok_or("expected a value")?).clone())
                    .game
                    .clone()),
                ((*(session.clone()).as_ref().ok_or("expected a value")?).clone()).owner,
                other,
            )?;
        }
        if (offer).is_none() {
            continue;
        }
        if ((rt::at(
            &((((*(session.clone()).as_ref().ok_or("expected a value")?).clone())
                .game
                .clone())
            .players
            .clone()),
            other,
        )?)
        .human
            && (other != ((*(session.clone()).as_ref().ok_or("expected a value")?).clone()).owner))
        {
            session.as_mut().ok_or("expected a value")?.pending = Some(AITradePause {
                offer: (*(offer).as_ref().ok_or("expected a value")?).clone(),
            });
            self_._trade_session = session.clone();
            return Ok(
                match (((*(session.clone()).as_ref().ok_or("expected a value")?).clone())
                    .pending
                    .clone())
                .as_ref()
                {
                    Some(__value) => Box::new(__value.clone()) as Box<dyn std::any::Any>,
                    None => return Err("expected a union value".into()),
                },
            );
        }
        session.as_mut().ok_or("expected a value")?.game =
            crate::openciv3::trading::execute_deal_state(
                ((*(session.clone()).as_ref().ok_or("expected a value")?).clone())
                    .game
                    .clone(),
                (&offer).as_ref().ok_or("expected a value")?,
            )?;
    }
    self_._trade_session = None;
    Ok(Box::new({
        let __call_25_0 = &mut self_;
        let __call_25_1 = &(((*(session.clone()).as_ref().ok_or("expected a value")?).clone())
            .game
            .clone());
        let __call_25_2 = ((*(session.clone()).as_ref().ok_or("expected a value")?).clone()).owner;
        let __call_25_3 = ((*(session.clone()).as_ref().ok_or("expected a value")?).clone())
            .rng
            .clone();
        let __call_25_4 =
            ((*(session.clone()).as_ref().ok_or("expected a value")?).clone()).automated_human;
        CivilizationAI___finish_turn(
            __call_25_0,
            __call_25_1,
            __call_25_2,
            __call_25_3,
            __call_25_4,
        )
    }?) as Box<dyn std::any::Any>)
}

// Python: civ3_ai/civilization_ai.py:184
pub(crate) fn CivilizationAI__respond_to_trade(
    mut self_: &mut CivilizationAI,
    mut game: crate::openciv3::game_state::GameState,
    mut accept: bool,
) -> rt::Result<Box<dyn std::any::Any>> {
    let mut session: Option<_TradeSession> = (self_)._trade_session.clone();
    if ((session).is_none()
        || (((*(session.clone()).as_ref().ok_or("expected a value")?).clone())
            .pending
            .clone())
        .is_none())
    {
        return Err("No human trade offer is pending in the AI trade session"
            .to_string()
            .into());
    }
    if ((((*(session.clone()).as_ref().ok_or("expected a value")?).clone())
        .game
        .clone())
    .seed
        != (game).seed)
    {
        return Err(
            "Trade response belongs to a different game or turn (seed mismatch)"
                .to_string()
                .into(),
        );
    }
    if (((*(session.clone()).as_ref().ok_or("expected a value")?).clone()).turn != (game).turn) {
        return Err("Trade response belongs to a different game or turn"
            .to_string()
            .into());
    }
    if ({
        let __source = &(game).players;
        let __key = ((*(session.clone()).as_ref().ok_or("expected a value")?).clone()).owner;
        &__source[rt::index(__source.len(), __key)?]
    })
    .has_played_current_turn
    {
        return Err(
            "Trade response belongs to a different game or turn (completed civilization phase)"
                .to_string()
                .into(),
        );
    }
    if accept {
        game = crate::openciv3::trading::execute_deal_state(
            game,
            &(((*(((*(session.clone()).as_ref().ok_or("expected a value")?).clone())
                .pending
                .clone())
            .as_ref()
            .ok_or("expected a value")?)
            .clone())
            .offer
            .clone()),
        )?;
        session.as_mut().ok_or("expected a value")?.game = game;
    }
    session.as_mut().ok_or("expected a value")?.pending = None;
    self_._trade_session = session.clone();
    CivilizationAI___continue_trading(&mut self_)
}

// Python: civ3_ai/civilization_ai.py:201
pub(crate) fn CivilizationAI___clear(
    mut self_: &mut CivilizationAI,
    mut game: crate::openciv3::game_state::GameState,
    mut unit: crate::openciv3::units::Unit,
) -> rt::Result<()> {
    ((self_).plans).remove(&((unit).id));
    unit.defender_destination = None;
    (((&(game).visibility)
        .get(&((unit).owner))
        .ok_or("missing dict key")?)
    .exploration_targets
    .clone())
    .remove(&((unit).id));
    Ok(())
}

// Python: civ3_ai/civilization_ai.py:206
pub(crate) fn CivilizationAI__choose_plan(
    mut self_: &mut CivilizationAI,
    mut game: crate::openciv3::game_state::GameState,
    mut unit: crate::openciv3::units::Unit,
) -> rt::Result<Box<dyn std::any::Any>> {
    let mut kind: crate::openciv3::unit_rules::UnitPrototype =
        rt::at(&(&(&(game).scenario).rules).units, (unit).prototype)?;
    if ({
        let __boolean_26 = ((&(&(game).scenario).options).victory_flags
            & (rt::int_lshift(1i64, 11i64)? | rt::int_lshift(1i64, 12i64)?));
        if (__boolean_26) != 0 {
            ((kind).abilities & 536870912i64)
        } else {
            __boolean_26
        }
    }) != 0
    {
        let mut defense: Option<crate::civ3_ai::defender_ai::DefensePlan> =
            crate::civ3_ai::defender_ai::plan_city_defense(
                &game,
                unit.clone(),
                ({
                    let __exponent = 31i64;
                    if __exponent < 0 {
                        return Err("negative integer exponent".into());
                    }
                    (2i64)
                        .checked_pow(__exponent as u32)
                        .ok_or("integer power overflow")?
                })
                .checked_sub(1i64)
                .ok_or("integer overflow")?,
            )?;
        return Ok((if (defense).is_some() {
            match (defense.clone()).as_ref() {
                Some(__value) => Box::new(__value.clone()) as Box<dyn std::any::Any>,
                None => return Err("expected a union value".into()),
            }
        } else {
            Box::new(crate::civ3_ai::defender_ai::defend_in_place(unit)?) as Box<dyn std::any::Any>
        }));
    }
    if (((kind).orders & 4194304i64) != 0i64) {
        if (&(unit).settler_mission).is_none() {
            unit.settler_mission = Some(crate::openciv3::unit_missions::plan_settler(
                &game,
                unit.clone(),
            )?);
        }
        return Ok(Box::new(MissionTask::SETTLER) as Box<dyn std::any::Any>);
    }
    if crate::openciv3::worker_rules::is_worker_prototype(&kind)? {
        let mut worker: Option<crate::civ3_ai::worker_ai::WorkerPlan> =
            crate::civ3_ai::worker_ai::plan_worker(&game, &unit)?;
        return Ok((if (worker).is_some() {
            match (worker.clone()).as_ref() {
                Some(__value) => Box::new(__value.clone()) as Box<dyn std::any::Any>,
                None => return Err("expected a union value".into()),
            }
        } else {
            Box::new(crate::civ3_ai::defender_ai::defend_in_place(unit)?) as Box<dyn std::any::Any>
        }));
    }
    if ((&(unit).escorting).is_none()
        && (({
            let mut __comprehension_result_28: Vec<bool> = Vec::new();
            let __comprehension_source_27 = (&(game).cities);
            for city in __comprehension_source_27.iter() {
                __comprehension_result_28.push((((city).x, (city).y) == ((unit).x, (unit).y)));
            }
            __comprehension_result_28
        })
        .into_iter()
        .any(|__value| __value)
            && (crate::openciv3::unit_entry::can_defend_on_land(&game, &unit)?
                && !(({
                    let mut __comprehension_result_30: Vec<bool> = Vec::new();
                    let __comprehension_source_29 = ((game).units.clone());
                    for other in __comprehension_source_29.into_iter() {
                        __comprehension_result_30.push(
                            (((other).id != (unit).id)
                                && (((other).owner == (unit).owner)
                                    && ((((other).x, (other).y) == ((unit).x, (unit).y))
                                        && crate::openciv3::unit_entry::can_defend_on_land(
                                            &game, &other,
                                        )?))),
                        );
                    }
                    __comprehension_result_30
                })
                .into_iter()
                .any(|__value| __value)))))
    {
        return Ok(
            Box::new(crate::civ3_ai::defender_ai::defend_in_place(unit)?) as Box<dyn std::any::Any>,
        );
    }
    let mut camp_attack: Option<crate::civ3_ai::combat_ai::CombatPlan> =
        crate::civ3_ai::combat_ai::plan_camp_attack(&game, &unit)?;
    if (camp_attack).is_some() {
        return Ok(match (camp_attack).as_ref() {
            Some(__value) => Box::new(__value.clone()) as Box<dyn std::any::Any>,
            None => return Err("expected a union value".into()),
        });
    }
    if (AsRef::<str>::as_ref(&(kind).name) == "Catapult") {
        return Ok(
            Box::new(crate::civ3_ai::defender_ai::defend_in_place(unit)?) as Box<dyn std::any::Any>,
        );
    }
    let mut recruited: Option<crate::openciv3::units::Unit> =
        crate::civ3_ai::settler_ai::recruit_escort(&game, &unit)?;
    if (recruited).is_some() {
        game = _store_unit(game, (&recruited).as_ref().ok_or("expected a value")?)?;
    }
    if ((&(unit).escorting).is_some() || (recruited).is_some()) {
        return Ok(Box::new(MissionTask::ESCORT) as Box<dyn std::any::Any>);
    }
    let mut war: bool = ({
        let mut __comprehension_result_32: Vec<bool> = Vec::new();
        let __comprehension_source_31 = ((game).players.clone());
        for player in __comprehension_source_31.into_iter() {
            __comprehension_result_32.push(
                ((player).included
                    && (!(crate::openciv3::players::Player__barbarian(&player)?)
                        && (!((player).defeated)
                            && crate::openciv3::diplomacy::Diplomacy__at_war(
                                &(game).diplomacy,
                                (unit).owner,
                                (player).civilization,
                            )?))),
            );
        }
        __comprehension_result_32
    })
    .into_iter()
    .any(|__value| __value);
    if war {
        let mut defense: Option<crate::civ3_ai::defender_ai::DefensePlan> =
            crate::civ3_ai::defender_ai::plan_city_defense(
                &game,
                unit.clone(),
                (if ((kind).attack >= (kind).defense) {
                    3i64
                } else {
                    ({
                        let __exponent = 31i64;
                        if __exponent < 0 {
                            return Err("negative integer exponent".into());
                        }
                        (2i64)
                            .checked_pow(__exponent as u32)
                            .ok_or("integer power overflow")?
                    })
                    .checked_sub(1i64)
                    .ok_or("integer overflow")?
                }),
            )?;
        if (defense).is_some() {
            return Ok(match (defense).as_ref() {
                Some(__value) => Box::new(__value.clone()) as Box<dyn std::any::Any>,
                None => return Err("expected a union value".into()),
            });
        }
        let mut combat: Option<crate::civ3_ai::combat_ai::CombatPlan> =
            crate::civ3_ai::combat_ai::plan_combat(&game, &unit)?;
        if (combat).is_some() {
            return Ok(match (combat).as_ref() {
                Some(__value) => Box::new(__value.clone()) as Box<dyn std::any::Any>,
                None => return Err("expected a union value".into()),
            });
        }
    } else {
        let mut land: bool = ((kind).domain == 0i64);
        let mut explorers: i64 = ({
            let mut __comprehension_result_34: Vec<bool> = Vec::new();
            let __comprehension_source_33 = ((game).units.clone());
            for other in __comprehension_source_33.into_iter() {
                if ((other).owner == (unit).owner) {
                    __comprehension_result_34.push(
                        (false
                            && ((({
                                let __source = &(&(&(game).scenario).rules).units;
                                let __key = (other).prototype;
                                &__source[rt::index(__source.len(), __key)?]
                            })
                            .domain
                                == 0i64)
                                == land)),
                    );
                }
            }
            __comprehension_result_34
        })
        .into_iter()
        .map(|value| value as i64)
        .sum::<i64>();
        if (explorers < (if land { 10i64 } else { 4i64 })) {
            let mut exploration: Option<crate::civ3_ai::explorer_ai::ExplorationPlan> =
                crate::civ3_ai::explorer_ai::plan_exploration(&game, &unit, true)?;
            if (exploration).is_some() {
                return Ok(match (exploration).as_ref() {
                    Some(__value) => Box::new(__value.clone()) as Box<dyn std::any::Any>,
                    None => return Err("expected a union value".into()),
                });
            }
        }
    }
    Ok(Box::new(
        match (crate::civ3_ai::defender_ai::plan_city_defense(
            &game,
            unit.clone(),
            ({
                let __exponent = 31i64;
                if __exponent < 0 {
                    return Err("negative integer exponent".into());
                }
                (2i64)
                    .checked_pow(__exponent as u32)
                    .ok_or("integer power overflow")?
            })
            .checked_sub(1i64)
            .ok_or("integer overflow")?,
        )?) {
            Some(__value) => __value,
            None => crate::civ3_ai::defender_ai::defend_in_place(unit.clone())?,
        },
    ) as Box<dyn std::any::Any>)
}

// Python: civ3_ai/civilization_ai.py:252
pub(crate) fn CivilizationAI___step(
    mut self_: &mut CivilizationAI,
    mut game: crate::openciv3::game_state::GameState,
    unit: &crate::openciv3::units::Unit,
    plan: &Box<dyn std::any::Any>,
    mut rng: rt::Random,
) -> rt::Result<(
    crate::openciv3::game_state::GameState,
    Option<Box<dyn std::any::Any>>,
    Vec<crate::openciv3::unit_movement::MoveResult>,
)> {
    let (mut game, mut next_plan, mut moves): (
        crate::openciv3::game_state::GameState,
        Option<Box<dyn std::any::Any>>,
        Vec<crate::openciv3::unit_movement::MoveResult>,
    ) = CivilizationAI___step_without_contacts(
        &mut self_,
        game.clone(),
        (*unit).clone(),
        plan,
        rng.clone(),
    )?;
    for mut movement in (moves).iter() {
        for mut contact in (&(movement).contacts).iter().copied() {
            game = crate::openciv3::diplomacy_actions::establish_contact_state(
                game,
                (unit).owner,
                contact,
            )?;
        }
    }
    Ok((game, next_plan, moves))
}

// Python: civ3_ai/civilization_ai.py:259
pub(crate) fn CivilizationAI___step_without_contacts(
    mut self_: &mut CivilizationAI,
    mut game: crate::openciv3::game_state::GameState,
    mut unit: crate::openciv3::units::Unit,
    plan: &Box<dyn std::any::Any>,
    mut rng: rt::Random,
) -> rt::Result<(
    crate::openciv3::game_state::GameState,
    Option<Box<dyn std::any::Any>>,
    Vec<crate::openciv3::unit_movement::MoveResult>,
)> {
    self_.last_unit = None;
    if (&({
        let __union_source = &(plan);
        if let Some(__value) =
            __union_source.downcast_ref::<crate::civ3_ai::combat_ai::CombatPlan>()
        {
            Box::new(__value.clone()) as Box<dyn std::any::Any>
        } else {
            if let Some(__value) =
                __union_source.downcast_ref::<crate::civ3_ai::defender_ai::DefensePlan>()
            {
                Box::new(__value.clone()) as Box<dyn std::any::Any>
            } else {
                if let Some(__value) =
                    __union_source.downcast_ref::<crate::civ3_ai::explorer_ai::ExplorationPlan>()
                {
                    Box::new(__value.clone()) as Box<dyn std::any::Any>
                } else {
                    if let Some(__value) =
                        __union_source.downcast_ref::<crate::civ3_ai::worker_ai::WorkerPlan>()
                    {
                        Box::new(__value.clone()) as Box<dyn std::any::Any>
                    } else {
                        if let Some(__value) = __union_source.downcast_ref::<MissionTask>() {
                            Box::new(__value.clone()) as Box<dyn std::any::Any>
                        } else {
                            panic!("unsupported union value")
                        }
                    }
                }
            }
        }
    }))
        .is::<crate::civ3_ai::combat_ai::CombatPlan>()
    {
        let mut combat: crate::civ3_ai::combat_ai::CombatStep = {
            let __call_35_0 = &game;
            let __call_35_1 = unit;
            let __call_35_2 = (*(&({
                let __union_source = &(plan);
                if let Some(__value) =
                    __union_source.downcast_ref::<crate::civ3_ai::combat_ai::CombatPlan>()
                {
                    Box::new(__value.clone()) as Box<dyn std::any::Any>
                } else {
                    if let Some(__value) =
                        __union_source.downcast_ref::<crate::civ3_ai::defender_ai::DefensePlan>()
                    {
                        Box::new(__value.clone()) as Box<dyn std::any::Any>
                    } else {
                        if let Some(__value) = __union_source
                            .downcast_ref::<crate::civ3_ai::explorer_ai::ExplorationPlan>(
                        ) {
                            Box::new(__value.clone()) as Box<dyn std::any::Any>
                        } else {
                            if let Some(__value) = __union_source
                                .downcast_ref::<crate::civ3_ai::worker_ai::WorkerPlan>(
                            ) {
                                Box::new(__value.clone()) as Box<dyn std::any::Any>
                            } else {
                                if let Some(__value) = __union_source.downcast_ref::<MissionTask>()
                                {
                                    Box::new(__value.clone()) as Box<dyn std::any::Any>
                                } else {
                                    panic!("unsupported union value")
                                }
                            }
                        }
                    }
                }
            }))
                .downcast_ref::<crate::civ3_ai::combat_ai::CombatPlan>()
                .ok_or("union type mismatch")?)
            .clone();
            let __call_35_3 = rng.clone();
            crate::civ3_ai::combat_ai::advance_combat_plan(
                __call_35_0,
                __call_35_1,
                __call_35_2,
                __call_35_3,
            )
        }?;
        self_.last_unit = (combat).unit.clone();
        return Ok((
            game,
            match ((combat).plan.clone()).as_ref() {
                Some(__value) => Some(Box::new(__value.clone()) as Box<dyn std::any::Any>),
                None => None,
            },
            (if (&(combat).movement).is_none() {
                vec![]
            } else {
                vec![(*((combat).movement.clone())
                    .as_ref()
                    .ok_or("expected a value")?)
                .clone()]
            }),
        ));
    }
    if (&({
        let __union_source = &(plan);
        if let Some(__value) =
            __union_source.downcast_ref::<crate::civ3_ai::combat_ai::CombatPlan>()
        {
            Box::new(__value.clone()) as Box<dyn std::any::Any>
        } else {
            if let Some(__value) =
                __union_source.downcast_ref::<crate::civ3_ai::defender_ai::DefensePlan>()
            {
                Box::new(__value.clone()) as Box<dyn std::any::Any>
            } else {
                if let Some(__value) =
                    __union_source.downcast_ref::<crate::civ3_ai::explorer_ai::ExplorationPlan>()
                {
                    Box::new(__value.clone()) as Box<dyn std::any::Any>
                } else {
                    if let Some(__value) =
                        __union_source.downcast_ref::<crate::civ3_ai::worker_ai::WorkerPlan>()
                    {
                        Box::new(__value.clone()) as Box<dyn std::any::Any>
                    } else {
                        if let Some(__value) = __union_source.downcast_ref::<MissionTask>() {
                            Box::new(__value.clone()) as Box<dyn std::any::Any>
                        } else {
                            panic!("unsupported union value")
                        }
                    }
                }
            }
        }
    }))
        .is::<crate::civ3_ai::defender_ai::DefensePlan>()
    {
        let mut defense: crate::civ3_ai::defender_ai::DefenseStep = {
            let __call_36_0 = &game;
            let __call_36_1 = unit;
            let __call_36_2 = &((*(&({
                let __union_source = &(plan);
                if let Some(__value) =
                    __union_source.downcast_ref::<crate::civ3_ai::combat_ai::CombatPlan>()
                {
                    Box::new(__value.clone()) as Box<dyn std::any::Any>
                } else {
                    if let Some(__value) =
                        __union_source.downcast_ref::<crate::civ3_ai::defender_ai::DefensePlan>()
                    {
                        Box::new(__value.clone()) as Box<dyn std::any::Any>
                    } else {
                        if let Some(__value) = __union_source
                            .downcast_ref::<crate::civ3_ai::explorer_ai::ExplorationPlan>(
                        ) {
                            Box::new(__value.clone()) as Box<dyn std::any::Any>
                        } else {
                            if let Some(__value) = __union_source
                                .downcast_ref::<crate::civ3_ai::worker_ai::WorkerPlan>(
                            ) {
                                Box::new(__value.clone()) as Box<dyn std::any::Any>
                            } else {
                                if let Some(__value) = __union_source.downcast_ref::<MissionTask>()
                                {
                                    Box::new(__value.clone()) as Box<dyn std::any::Any>
                                } else {
                                    panic!("unsupported union value")
                                }
                            }
                        }
                    }
                }
            }))
                .downcast_ref::<crate::civ3_ai::defender_ai::DefensePlan>()
                .ok_or("union type mismatch")?)
            .clone());
            let __call_36_3 = rng.clone();
            crate::civ3_ai::defender_ai::advance_defense_plan(
                __call_36_0,
                __call_36_1,
                __call_36_2,
                __call_36_3,
            )
        }?;
        self_.last_unit = (defense).unit.clone();
        return Ok((
            game,
            match ((defense).plan.clone()).as_ref() {
                Some(__value) => Some(Box::new(__value.clone()) as Box<dyn std::any::Any>),
                None => None,
            },
            (if (&(defense).movement).is_none() {
                vec![]
            } else {
                vec![(*((defense).movement.clone())
                    .as_ref()
                    .ok_or("expected a value")?)
                .clone()]
            }),
        ));
    }
    if (&({
        let __union_source = &(plan);
        if let Some(__value) =
            __union_source.downcast_ref::<crate::civ3_ai::combat_ai::CombatPlan>()
        {
            Box::new(__value.clone()) as Box<dyn std::any::Any>
        } else {
            if let Some(__value) =
                __union_source.downcast_ref::<crate::civ3_ai::defender_ai::DefensePlan>()
            {
                Box::new(__value.clone()) as Box<dyn std::any::Any>
            } else {
                if let Some(__value) =
                    __union_source.downcast_ref::<crate::civ3_ai::explorer_ai::ExplorationPlan>()
                {
                    Box::new(__value.clone()) as Box<dyn std::any::Any>
                } else {
                    if let Some(__value) =
                        __union_source.downcast_ref::<crate::civ3_ai::worker_ai::WorkerPlan>()
                    {
                        Box::new(__value.clone()) as Box<dyn std::any::Any>
                    } else {
                        if let Some(__value) = __union_source.downcast_ref::<MissionTask>() {
                            Box::new(__value.clone()) as Box<dyn std::any::Any>
                        } else {
                            panic!("unsupported union value")
                        }
                    }
                }
            }
        }
    }))
        .is::<crate::civ3_ai::explorer_ai::ExplorationPlan>()
    {
        let mut exploration: crate::civ3_ai::explorer_ai::ExplorationStep = {
            let __call_37_0 = game.clone();
            let __call_37_1 = unit;
            let __call_37_2 = &((*(&({
                let __union_source = &(plan);
                if let Some(__value) =
                    __union_source.downcast_ref::<crate::civ3_ai::combat_ai::CombatPlan>()
                {
                    Box::new(__value.clone()) as Box<dyn std::any::Any>
                } else {
                    if let Some(__value) =
                        __union_source.downcast_ref::<crate::civ3_ai::defender_ai::DefensePlan>()
                    {
                        Box::new(__value.clone()) as Box<dyn std::any::Any>
                    } else {
                        if let Some(__value) = __union_source
                            .downcast_ref::<crate::civ3_ai::explorer_ai::ExplorationPlan>(
                        ) {
                            Box::new(__value.clone()) as Box<dyn std::any::Any>
                        } else {
                            if let Some(__value) = __union_source
                                .downcast_ref::<crate::civ3_ai::worker_ai::WorkerPlan>(
                            ) {
                                Box::new(__value.clone()) as Box<dyn std::any::Any>
                            } else {
                                if let Some(__value) = __union_source.downcast_ref::<MissionTask>()
                                {
                                    Box::new(__value.clone()) as Box<dyn std::any::Any>
                                } else {
                                    panic!("unsupported union value")
                                }
                            }
                        }
                    }
                }
            }))
                .downcast_ref::<crate::civ3_ai::explorer_ai::ExplorationPlan>()
                .ok_or("union type mismatch")?)
            .clone());
            let __call_37_3 = &(Some(rng.clone()));
            crate::civ3_ai::explorer_ai::advance_exploration_plan(
                __call_37_0,
                __call_37_1,
                __call_37_2,
                __call_37_3,
            )
        }?;
        self_.last_unit = (exploration).unit.clone();
        if (&(exploration).game).is_some() {
            game = (*((exploration).game.clone())
                .as_ref()
                .ok_or("expected a value")?)
            .clone();
        }
        return Ok((
            game,
            match ((exploration).plan.clone()).as_ref() {
                Some(__value) => Some(Box::new(__value.clone()) as Box<dyn std::any::Any>),
                None => None,
            },
            (if (&(exploration).movement).is_none() {
                vec![]
            } else {
                vec![(*((exploration).movement.clone())
                    .as_ref()
                    .ok_or("expected a value")?)
                .clone()]
            }),
        ));
    }
    if (&({
        let __union_source = &(plan);
        if let Some(__value) =
            __union_source.downcast_ref::<crate::civ3_ai::combat_ai::CombatPlan>()
        {
            Box::new(__value.clone()) as Box<dyn std::any::Any>
        } else {
            if let Some(__value) =
                __union_source.downcast_ref::<crate::civ3_ai::defender_ai::DefensePlan>()
            {
                Box::new(__value.clone()) as Box<dyn std::any::Any>
            } else {
                if let Some(__value) =
                    __union_source.downcast_ref::<crate::civ3_ai::explorer_ai::ExplorationPlan>()
                {
                    Box::new(__value.clone()) as Box<dyn std::any::Any>
                } else {
                    if let Some(__value) =
                        __union_source.downcast_ref::<crate::civ3_ai::worker_ai::WorkerPlan>()
                    {
                        Box::new(__value.clone()) as Box<dyn std::any::Any>
                    } else {
                        if let Some(__value) = __union_source.downcast_ref::<MissionTask>() {
                            Box::new(__value.clone()) as Box<dyn std::any::Any>
                        } else {
                            panic!("unsupported union value")
                        }
                    }
                }
            }
        }
    }))
        .is::<crate::civ3_ai::worker_ai::WorkerPlan>()
    {
        let mut worker: crate::civ3_ai::worker_ai::WorkerStep = {
            let __call_38_0 = game.clone();
            let __call_38_1 = unit;
            let __call_38_2 = &((*(&({
                let __union_source = &(plan);
                if let Some(__value) =
                    __union_source.downcast_ref::<crate::civ3_ai::combat_ai::CombatPlan>()
                {
                    Box::new(__value.clone()) as Box<dyn std::any::Any>
                } else {
                    if let Some(__value) =
                        __union_source.downcast_ref::<crate::civ3_ai::defender_ai::DefensePlan>()
                    {
                        Box::new(__value.clone()) as Box<dyn std::any::Any>
                    } else {
                        if let Some(__value) = __union_source
                            .downcast_ref::<crate::civ3_ai::explorer_ai::ExplorationPlan>(
                        ) {
                            Box::new(__value.clone()) as Box<dyn std::any::Any>
                        } else {
                            if let Some(__value) = __union_source
                                .downcast_ref::<crate::civ3_ai::worker_ai::WorkerPlan>(
                            ) {
                                Box::new(__value.clone()) as Box<dyn std::any::Any>
                            } else {
                                if let Some(__value) = __union_source.downcast_ref::<MissionTask>()
                                {
                                    Box::new(__value.clone()) as Box<dyn std::any::Any>
                                } else {
                                    panic!("unsupported union value")
                                }
                            }
                        }
                    }
                }
            }))
                .downcast_ref::<crate::civ3_ai::worker_ai::WorkerPlan>()
                .ok_or("union type mismatch")?)
            .clone());
            let __call_38_3 = &(Some(rng.clone()));
            let __call_38_default_4 = true;
            crate::civ3_ai::worker_ai::advance_worker_plan(
                __call_38_0,
                __call_38_1,
                __call_38_2,
                __call_38_3,
                __call_38_default_4,
            )
        }?;
        self_.last_unit = (worker).unit.clone();
        if (&(worker).game).is_some() {
            game = (*((worker).game.clone()).as_ref().ok_or("expected a value")?).clone();
        }
        return Ok((
            game,
            match ((worker).plan.clone()).as_ref() {
                Some(__value) => Some(Box::new(__value.clone()) as Box<dyn std::any::Any>),
                None => None,
            },
            (if (&(worker).movement).is_none() {
                vec![]
            } else {
                vec![(*((worker).movement.clone())
                    .as_ref()
                    .ok_or("expected a value")?)
                .clone()]
            }),
        ));
    }
    if ((*(&({
        let __union_source = &(plan);
        if let Some(__value) =
            __union_source.downcast_ref::<crate::civ3_ai::combat_ai::CombatPlan>()
        {
            Box::new(__value.clone()) as Box<dyn std::any::Any>
        } else {
            if let Some(__value) =
                __union_source.downcast_ref::<crate::civ3_ai::defender_ai::DefensePlan>()
            {
                Box::new(__value.clone()) as Box<dyn std::any::Any>
            } else {
                if let Some(__value) =
                    __union_source.downcast_ref::<crate::civ3_ai::explorer_ai::ExplorationPlan>()
                {
                    Box::new(__value.clone()) as Box<dyn std::any::Any>
                } else {
                    if let Some(__value) =
                        __union_source.downcast_ref::<crate::civ3_ai::worker_ai::WorkerPlan>()
                    {
                        Box::new(__value.clone()) as Box<dyn std::any::Any>
                    } else {
                        if let Some(__value) = __union_source.downcast_ref::<MissionTask>() {
                            Box::new(__value.clone()) as Box<dyn std::any::Any>
                        } else {
                            panic!("unsupported union value")
                        }
                    }
                }
            }
        }
    }))
        .downcast_ref::<MissionTask>()
        .ok_or("union type mismatch")?)
    .clone()
        == MissionTask::SETTLER)
    {
        let mut settler: crate::civ3_ai::settler_ai::SettlerStep = {
            let __call_39_0 = game.clone();
            let __call_39_1 = unit;
            let __call_39_2 = rng.clone();
            crate::civ3_ai::settler_ai::advance_settler(__call_39_0, __call_39_1, __call_39_2)
        }?;
        self_.last_step = match (settler).status.clone() {
            crate::civ3_ai::settler_ai::SettlerStatus::MOVED => "MOVED".to_string(),
            crate::civ3_ai::settler_ai::SettlerStatus::WAITING => "WAITING".to_string(),
            crate::civ3_ai::settler_ai::SettlerStatus::RETARGETED => "RETARGETED".to_string(),
            crate::civ3_ai::settler_ai::SettlerStatus::REPLAN => "REPLAN".to_string(),
            crate::civ3_ai::settler_ai::SettlerStatus::FOUNDED => "FOUNDED".to_string(),
            crate::civ3_ai::settler_ai::SettlerStatus::REMOVED => "REMOVED".to_string(),
        };
        self_.last_unit = (settler).settler.clone();
        if (&(settler).game).is_some() {
            game = (*((settler).game.clone())
                .as_ref()
                .ok_or("expected a value")?)
            .clone();
        }
        let mut done: bool = {
            let __needle = (settler).status.clone();
            let __container = &({
                let __tuple_value = &((
                    crate::civ3_ai::settler_ai::SettlerStatus::REPLAN,
                    crate::civ3_ai::settler_ai::SettlerStatus::FOUNDED,
                    crate::civ3_ai::settler_ai::SettlerStatus::REMOVED,
                ));
                vec![
                    __tuple_value.0.clone(),
                    __tuple_value.1.clone(),
                    __tuple_value.2.clone(),
                ]
            });
            __container.contains(&__needle)
        };
        return Ok((
            game,
            (if done {
                None
            } else {
                Some({
                    let __union_source = &(plan);
                    if let Some(__value) =
                        __union_source.downcast_ref::<crate::civ3_ai::combat_ai::CombatPlan>()
                    {
                        Box::new(__value.clone()) as Box<dyn std::any::Any>
                    } else {
                        if let Some(__value) = __union_source
                            .downcast_ref::<crate::civ3_ai::defender_ai::DefensePlan>(
                        ) {
                            Box::new(__value.clone()) as Box<dyn std::any::Any>
                        } else {
                            if let Some(__value) = __union_source
                                .downcast_ref::<crate::civ3_ai::explorer_ai::ExplorationPlan>(
                            ) {
                                Box::new(__value.clone()) as Box<dyn std::any::Any>
                            } else {
                                if let Some(__value) = __union_source
                                    .downcast_ref::<crate::civ3_ai::worker_ai::WorkerPlan>(
                                ) {
                                    Box::new(__value.clone()) as Box<dyn std::any::Any>
                                } else {
                                    if let Some(__value) =
                                        __union_source.downcast_ref::<MissionTask>()
                                    {
                                        Box::new(__value.clone()) as Box<dyn std::any::Any>
                                    } else {
                                        panic!("unsupported union value")
                                    }
                                }
                            }
                        }
                    }
                })
            }),
            (if (&(settler).movement).is_none() {
                vec![]
            } else {
                vec![(*((settler).movement.clone())
                    .as_ref()
                    .ok_or("expected a value")?)
                .clone()]
            }),
        ));
    }
    let (mut game, mut unit, mut escort_settler, mut moves): (
        crate::openciv3::game_state::GameState,
        crate::openciv3::units::Unit,
        crate::openciv3::units::Unit,
        Vec<crate::openciv3::unit_movement::MoveResult>,
    ) = {
        let __call_40_0 = game.clone();
        let __call_40_1 = unit.clone();
        let __call_40_2 = rng.clone();
        crate::civ3_ai::settler_ai::play_escort_state(__call_40_0, __call_40_1, __call_40_2)
    }?;
    game = _store_unit(game, &escort_settler)?;
    self_.last_unit = Some(unit.clone());
    Ok((
        game,
        (if (&(unit).escorting).is_some() {
            Some({
                let __union_source = &(plan);
                if let Some(__value) =
                    __union_source.downcast_ref::<crate::civ3_ai::combat_ai::CombatPlan>()
                {
                    Box::new(__value.clone()) as Box<dyn std::any::Any>
                } else {
                    if let Some(__value) =
                        __union_source.downcast_ref::<crate::civ3_ai::defender_ai::DefensePlan>()
                    {
                        Box::new(__value.clone()) as Box<dyn std::any::Any>
                    } else {
                        if let Some(__value) = __union_source
                            .downcast_ref::<crate::civ3_ai::explorer_ai::ExplorationPlan>(
                        ) {
                            Box::new(__value.clone()) as Box<dyn std::any::Any>
                        } else {
                            if let Some(__value) = __union_source
                                .downcast_ref::<crate::civ3_ai::worker_ai::WorkerPlan>(
                            ) {
                                Box::new(__value.clone()) as Box<dyn std::any::Any>
                            } else {
                                if let Some(__value) = __union_source.downcast_ref::<MissionTask>()
                                {
                                    Box::new(__value.clone()) as Box<dyn std::any::Any>
                                } else {
                                    panic!("unsupported union value")
                                }
                            }
                        }
                    }
                }
            })
        } else {
            None
        }),
        moves,
    ))
}

// Python: civ3_ai/civilization_ai.py:295
pub(crate) fn CivilizationAI__play_movement(
    mut self_: &mut CivilizationAI,
    mut game: crate::openciv3::game_state::GameState,
    mut owner: i64,
    mut rng: rt::Random,
    mut automated_human: bool,
) -> rt::Result<Vec<AIUnitTurn>> {
    if (&(self_)._trade_session).is_some() {
        return Err("Respond to the pending trade before movement"
            .to_string()
            .into());
    }
    let mut player: crate::openciv3::players::Player = rt::at(&(game).players, owner)?;
    if (((player).human && !(automated_human))
        || (crate::openciv3::players::Player__barbarian(&player)?
            || (!((player).included) || (player).defeated)))
    {
        return Err(
            "Civilization movement requires an active nonhuman civilization"
                .to_string()
                .into(),
        );
    }
    if (player).has_played_current_turn {
        return Err("Civilization movement phase already ended"
            .to_string()
            .into());
    }
    let mut live: std::collections::BTreeSet<i64> = {
        let mut __comprehension_result_42: std::collections::BTreeSet<i64> =
            std::collections::BTreeSet::new();
        let __comprehension_source_41 = (&(game).units);
        for unit in __comprehension_source_41.iter() {
            if (&(unit).transported_by).is_none() {
                __comprehension_result_42.insert((unit).id);
            }
        }
        __comprehension_result_42
    };
    self_.plans = {
        let mut __comprehension_result_44: indexmap::IndexMap<i64, Box<dyn std::any::Any>> =
            indexmap::IndexMap::new();
        let __comprehension_source_43 = ((((self_).plans)
            .iter()
            .map(|(__key, __value)| {
                (__key.clone(), {
                    let __union_source = &(__value);
                    if let Some(__value) =
                        __union_source.downcast_ref::<crate::civ3_ai::combat_ai::CombatPlan>()
                    {
                        Box::new(__value.clone()) as Box<dyn std::any::Any>
                    } else {
                        if let Some(__value) = __union_source
                            .downcast_ref::<crate::civ3_ai::defender_ai::DefensePlan>(
                        ) {
                            Box::new(__value.clone()) as Box<dyn std::any::Any>
                        } else {
                            if let Some(__value) = __union_source
                                .downcast_ref::<crate::civ3_ai::explorer_ai::ExplorationPlan>(
                            ) {
                                Box::new(__value.clone()) as Box<dyn std::any::Any>
                            } else {
                                if let Some(__value) = __union_source
                                    .downcast_ref::<crate::civ3_ai::worker_ai::WorkerPlan>(
                                ) {
                                    Box::new(__value.clone()) as Box<dyn std::any::Any>
                                } else {
                                    if let Some(__value) =
                                        __union_source.downcast_ref::<MissionTask>()
                                    {
                                        Box::new(__value.clone()) as Box<dyn std::any::Any>
                                    } else {
                                        panic!("unsupported union value")
                                    }
                                }
                            }
                        }
                    }
                })
            })
            .collect::<indexmap::IndexMap<_, _>>())
        .iter()
        .map(|(__key, __value)| {
            (__key.clone(), {
                let __union_source = &(__value);
                if let Some(__value) =
                    __union_source.downcast_ref::<crate::civ3_ai::combat_ai::CombatPlan>()
                {
                    Box::new(__value.clone()) as Box<dyn std::any::Any>
                } else {
                    if let Some(__value) =
                        __union_source.downcast_ref::<crate::civ3_ai::defender_ai::DefensePlan>()
                    {
                        Box::new(__value.clone()) as Box<dyn std::any::Any>
                    } else {
                        if let Some(__value) = __union_source
                            .downcast_ref::<crate::civ3_ai::explorer_ai::ExplorationPlan>(
                        ) {
                            Box::new(__value.clone()) as Box<dyn std::any::Any>
                        } else {
                            if let Some(__value) = __union_source
                                .downcast_ref::<crate::civ3_ai::worker_ai::WorkerPlan>(
                            ) {
                                Box::new(__value.clone()) as Box<dyn std::any::Any>
                            } else {
                                if let Some(__value) = __union_source.downcast_ref::<MissionTask>()
                                {
                                    Box::new(__value.clone()) as Box<dyn std::any::Any>
                                } else {
                                    panic!("unsupported union value")
                                }
                            }
                        }
                    }
                }
            })
        })
        .collect::<Vec<_>>());
        for (index, plan) in __comprehension_source_43.into_iter() {
            if {
                let __needle = index;
                let __container = &live;
                __container.contains(&__needle)
            } {
                {
                    let (__key, __value) = (index, {
                        let __union_source = &(plan);
                        if let Some(__value) =
                            __union_source.downcast_ref::<crate::civ3_ai::combat_ai::CombatPlan>()
                        {
                            Box::new(__value.clone()) as Box<dyn std::any::Any>
                        } else {
                            if let Some(__value) = __union_source
                                .downcast_ref::<crate::civ3_ai::defender_ai::DefensePlan>(
                            ) {
                                Box::new(__value.clone()) as Box<dyn std::any::Any>
                            } else {
                                if let Some(__value) = __union_source
                                    .downcast_ref::<crate::civ3_ai::explorer_ai::ExplorationPlan>(
                                ) {
                                    Box::new(__value.clone()) as Box<dyn std::any::Any>
                                } else {
                                    if let Some(__value) = __union_source
                                        .downcast_ref::<crate::civ3_ai::worker_ai::WorkerPlan>(
                                    ) {
                                        Box::new(__value.clone()) as Box<dyn std::any::Any>
                                    } else {
                                        if let Some(__value) =
                                            __union_source.downcast_ref::<MissionTask>()
                                        {
                                            Box::new(__value.clone()) as Box<dyn std::any::Any>
                                        } else {
                                            panic!("unsupported union value")
                                        }
                                    }
                                }
                            }
                        }
                    });
                    __comprehension_result_44.insert(__key, __value);
                }
            }
        }
        __comprehension_result_44
    };
    let mut units: Vec<crate::openciv3::units::Unit> = {
        let mut __comprehension_result_46: Vec<crate::openciv3::units::Unit> = Vec::new();
        let __comprehension_source_45 = (&(game).units);
        for unit in __comprehension_source_45.iter() {
            if (((unit).owner == owner)
                && ((&(unit).transported_by).is_none()
                    || (({
                        let __source = &(&(&(game).scenario).rules).units;
                        let __key = (unit).prototype;
                        &__source[rt::index(__source.len(), __key)?]
                    })
                    .domain
                        == 2i64)))
            {
                __comprehension_result_46.push((*unit).clone());
            }
        }
        __comprehension_result_46
    };
    for mut for_target_310_8 in (units.clone())
        .into_iter()
        .enumerate()
        .map(|(__index, __value)| (__index as i64 + 0i64, __value))
        .collect::<Vec<_>>()
    {
        let (mut index, mut unit): (i64, crate::openciv3::units::Unit) = for_target_310_8;
        if ((&(unit).transported_by).is_none()
            && ((&(unit).settler_mission).is_none()
                && (({
                    let __source = &(&(&(game).scenario).rules).units;
                    let __key = (unit).prototype;
                    &__source[rt::index(__source.len(), __key)?]
                })
                .orders
                    & 4194304i64)
                    != 0))
        {
            unit.settler_mission = Some(crate::openciv3::unit_missions::plan_settler(
                &game,
                unit.clone(),
            )?);
            {
                let __value = unit.clone();
                let __key = index;
                let __index = rt::index(units.len(), __key)?;
                units[__index] = __value;
            }
            game = _store_unit(game, &unit)?;
        }
    }
    let mut waiting: std::collections::BTreeSet<(i64, i64)> = {
        let mut __comprehension_result_48: std::collections::BTreeSet<(i64, i64)> =
            std::collections::BTreeSet::new();
        let __comprehension_source_47 = (&units);
        for unit in __comprehension_source_47.iter() {
            if ((&(unit).settler_mission).is_some()
                && (((((*((unit).settler_mission.clone())
                    .as_ref()
                    .ok_or("expected a value")?)
                .clone())
                .goal
                .clone())
                .as_str()
                    == "build_city")
                    && (((*((unit).settler_mission.clone())
                        .as_ref()
                        .ok_or("expected a value")?)
                    .clone())
                    .escort
                    .clone())
                    .is_none()))
            {
                __comprehension_result_48.insert(((unit).x, (unit).y));
            }
        }
        __comprehension_result_48
    };
    for mut settler in units.clone() {
        if ({
            let __needle = ((settler).x, (settler).y);
            let __container = &waiting;
            !__container.contains(&__needle)
        } || (&(settler).settler_mission).is_none())
        {
            continue;
        }
        if (((*((settler).settler_mission.clone())
            .as_ref()
            .ok_or("expected a value")?)
        .clone())
        .escort
        .clone())
        .is_some()
        {
            continue;
        }
        let mut escort: Option<crate::openciv3::units::Unit> = {
            let __find_source_49 = units.clone();
            let mut __find_result_49: Option<crate::openciv3::units::Unit> = None;
            for unit in __find_source_49.into_iter() {
                if (((unit).id != (settler).id)
                    && ((((unit).x, (unit).y) == ((settler).x, (settler).y))
                        && ((&(unit).escorting).is_none()
                            && crate::openciv3::unit_entry::can_defend_on_land(&game, &unit)?)))
                {
                    __find_result_49 = Some(unit.clone());
                    break;
                }
            }
            __find_result_49
        };
        if (escort).is_some() {
            let mut escort_unit: crate::openciv3::units::Unit =
                (*(escort).as_ref().ok_or("expected a value")?).clone();
            let mut assignment: (crate::openciv3::units::Unit, crate::openciv3::units::Unit) =
                crate::openciv3::unit_missions::assign_escort_state(&game, settler, escort_unit)?;
            settler = (assignment).0.clone();
            escort_unit = (assignment).1.clone();
            units = {
                let mut __comprehension_result_51: Vec<crate::openciv3::units::Unit> = Vec::new();
                let __comprehension_source_50 = (&units);
                for unit in __comprehension_source_50.iter() {
                    __comprehension_result_51.push(
                        (if ((unit).id == (settler).id) {
                            settler.clone()
                        } else {
                            (if ((unit).id == (escort_unit).id) {
                                escort_unit.clone()
                            } else {
                                (*unit).clone()
                            })
                        }),
                    );
                }
                __comprehension_result_51
            };
            game = _store_unit(game, &settler)?;
            game = _store_unit(game, &escort_unit)?;
        }
    }
    for mut for_target_335_8 in (units.clone())
        .into_iter()
        .enumerate()
        .map(|(__index, __value)| (__index as i64 + 0i64, __value))
        .collect::<Vec<_>>()
    {
        let (mut index, mut unit): (i64, crate::openciv3::units::Unit) = for_target_335_8;
        if ((&(unit).transported_by).is_none() && {
            let __needle = ((unit).x, (unit).y);
            let __container = &waiting;
            __container.contains(&__needle)
        }) {
            unit.fortified = false;
            CivilizationAI___clear(&mut self_, game.clone(), unit.clone())?;
            {
                let __value = unit.clone();
                let __key = index;
                let __index = rt::index(units.len(), __key)?;
                units[__index] = __value;
            }
            game = _store_unit(game, &unit)?;
        }
    }

    let mut reports: Vec<AIUnitTurn> = vec![];
    for mut unit in {
        let __values = units;
        let __reverse = false;
        rt::sorted_by_key(
            __values,
            |__item| CivilizationAI__play_movement__order(game.clone(), __item),
            __reverse,
        )?
    } {
        if !(({
            let mut __comprehension_result_53: Vec<bool> = Vec::new();
            let __comprehension_source_52 = (&(game).units);
            for other in __comprehension_source_52.iter() {
                __comprehension_result_53.push(((other).id == (unit).id));
            }
            __comprehension_result_53
        })
        .into_iter()
        .any(|__value| __value))
        {
            continue;
        }
        if (({
            let __source = &(&(&(game).scenario).rules).units;
            let __key = (unit).prototype;
            &__source[rt::index(__source.len(), __key)?]
        })
        .domain
            == 2i64)
        {
            CivilizationAI___clear(&mut self_, game.clone(), unit.clone())?;
            if ((unit).movement_remaining > 0.0001f64) {
                {
                    reports.push(_play_aircraft(&game, &unit, rng.clone())?);
                };
            }
            continue;
        }
        if ((unit).fortified || (&(unit).transported_by).is_some()) {
            continue;
        }
        let mut moves: Vec<crate::openciv3::unit_movement::MoveResult> = vec![];
        for _ in 0i64..2i64 {
            let mut plan: Box<dyn std::any::Any> = match ((((self_).plans)
                .iter()
                .map(|(__key, __value)| {
                    (__key.clone(), {
                        let __union_source = &(__value);
                        if let Some(__value) =
                            __union_source.downcast_ref::<crate::civ3_ai::combat_ai::CombatPlan>()
                        {
                            Box::new(__value.clone()) as Box<dyn std::any::Any>
                        } else {
                            if let Some(__value) = __union_source
                                .downcast_ref::<crate::civ3_ai::defender_ai::DefensePlan>(
                            ) {
                                Box::new(__value.clone()) as Box<dyn std::any::Any>
                            } else {
                                if let Some(__value) = __union_source
                                    .downcast_ref::<crate::civ3_ai::explorer_ai::ExplorationPlan>(
                                ) {
                                    Box::new(__value.clone()) as Box<dyn std::any::Any>
                                } else {
                                    if let Some(__value) = __union_source
                                        .downcast_ref::<crate::civ3_ai::worker_ai::WorkerPlan>(
                                    ) {
                                        Box::new(__value.clone()) as Box<dyn std::any::Any>
                                    } else {
                                        if let Some(__value) =
                                            __union_source.downcast_ref::<MissionTask>()
                                        {
                                            Box::new(__value.clone()) as Box<dyn std::any::Any>
                                        } else {
                                            panic!("unsupported union value")
                                        }
                                    }
                                }
                            }
                        }
                    })
                })
                .collect::<indexmap::IndexMap<_, _>>())
            .get(&((unit).id))
            .map(|__value| {
                let __union_source = &(__value);
                if let Some(__value) =
                    __union_source.downcast_ref::<crate::civ3_ai::combat_ai::CombatPlan>()
                {
                    Box::new(__value.clone()) as Box<dyn std::any::Any>
                } else {
                    if let Some(__value) =
                        __union_source.downcast_ref::<crate::civ3_ai::defender_ai::DefensePlan>()
                    {
                        Box::new(__value.clone()) as Box<dyn std::any::Any>
                    } else {
                        if let Some(__value) = __union_source
                            .downcast_ref::<crate::civ3_ai::explorer_ai::ExplorationPlan>(
                        ) {
                            Box::new(__value.clone()) as Box<dyn std::any::Any>
                        } else {
                            if let Some(__value) = __union_source
                                .downcast_ref::<crate::civ3_ai::worker_ai::WorkerPlan>(
                            ) {
                                Box::new(__value.clone()) as Box<dyn std::any::Any>
                            } else {
                                if let Some(__value) = __union_source.downcast_ref::<MissionTask>()
                                {
                                    Box::new(__value.clone()) as Box<dyn std::any::Any>
                                } else {
                                    panic!("unsupported union value")
                                }
                            }
                        }
                    }
                }
            })) {
                Some(__value) => __value,
                None => CivilizationAI__choose_plan(&mut self_, game.clone(), unit.clone())?,
            };
            self_.plans.insert((unit).id, {
                let __union_source = &(plan);
                if let Some(__value) =
                    __union_source.downcast_ref::<crate::civ3_ai::combat_ai::CombatPlan>()
                {
                    Box::new(__value.clone()) as Box<dyn std::any::Any>
                } else {
                    if let Some(__value) =
                        __union_source.downcast_ref::<crate::civ3_ai::defender_ai::DefensePlan>()
                    {
                        Box::new(__value.clone()) as Box<dyn std::any::Any>
                    } else {
                        if let Some(__value) = __union_source
                            .downcast_ref::<crate::civ3_ai::explorer_ai::ExplorationPlan>(
                        ) {
                            Box::new(__value.clone()) as Box<dyn std::any::Any>
                        } else {
                            if let Some(__value) = __union_source
                                .downcast_ref::<crate::civ3_ai::worker_ai::WorkerPlan>(
                            ) {
                                Box::new(__value.clone()) as Box<dyn std::any::Any>
                            } else {
                                if let Some(__value) = __union_source.downcast_ref::<MissionTask>()
                                {
                                    Box::new(__value.clone()) as Box<dyn std::any::Any>
                                } else {
                                    panic!("unsupported union value")
                                }
                            }
                        }
                    }
                }
            });
            while (((unit).movement_remaining > 0.0001f64)
                && (!((unit).fortified) && (&(unit).transported_by).is_none()))
            {
                let mut before: (i64, i64, f64, Option<i64>, bool) = (
                    (unit).x,
                    (unit).y,
                    (unit).movement_remaining,
                    (unit).worker_job.clone(),
                    (unit).fortified,
                );
                let (mut step_game, mut remaining, mut step_moves): (
                    crate::openciv3::game_state::GameState,
                    Option<Box<dyn std::any::Any>>,
                    Vec<crate::openciv3::unit_movement::MoveResult>,
                ) = CivilizationAI___step(&mut self_, game, &unit, &plan, rng.clone())?;
                game = step_game.clone();
                if (&(self_).last_unit).is_some() {
                    unit = (*((self_).last_unit.clone())
                        .as_ref()
                        .ok_or("expected a value")?)
                    .clone();
                }
                game = _store_unit(game, &unit)?;
                {
                    let __values = step_moves.clone();
                    moves.extend(__values);
                };
                if ((remaining).is_none() || (&(unit).transported_by).is_some()) {
                    CivilizationAI___clear(&mut self_, game.clone(), unit.clone())?;
                    break;
                }
                plan = match ((remaining).as_ref().map(|__value| {
                    let __union_source = &(__value);
                    if let Some(__value) =
                        __union_source.downcast_ref::<crate::civ3_ai::combat_ai::CombatPlan>()
                    {
                        Box::new(__value.clone()) as Box<dyn std::any::Any>
                    } else {
                        if let Some(__value) = __union_source
                            .downcast_ref::<crate::civ3_ai::defender_ai::DefensePlan>(
                        ) {
                            Box::new(__value.clone()) as Box<dyn std::any::Any>
                        } else {
                            if let Some(__value) = __union_source
                                .downcast_ref::<crate::civ3_ai::explorer_ai::ExplorationPlan>(
                            ) {
                                Box::new(__value.clone()) as Box<dyn std::any::Any>
                            } else {
                                if let Some(__value) = __union_source
                                    .downcast_ref::<crate::civ3_ai::worker_ai::WorkerPlan>(
                                ) {
                                    Box::new(__value.clone()) as Box<dyn std::any::Any>
                                } else {
                                    if let Some(__value) =
                                        __union_source.downcast_ref::<MissionTask>()
                                    {
                                        Box::new(__value.clone()) as Box<dyn std::any::Any>
                                    } else {
                                        panic!("unsupported union value")
                                    }
                                }
                            }
                        }
                    }
                }))
                .as_ref()
                {
                    Some(__value) => {
                        let __union_source = __value;
                        if let Some(__value) =
                            __union_source.downcast_ref::<crate::civ3_ai::combat_ai::CombatPlan>()
                        {
                            Box::new(__value.clone()) as Box<dyn std::any::Any>
                        } else {
                            if let Some(__value) = __union_source
                                .downcast_ref::<crate::civ3_ai::defender_ai::DefensePlan>(
                            ) {
                                Box::new(__value.clone()) as Box<dyn std::any::Any>
                            } else {
                                if let Some(__value) = __union_source
                                    .downcast_ref::<crate::civ3_ai::explorer_ai::ExplorationPlan>(
                                ) {
                                    Box::new(__value.clone()) as Box<dyn std::any::Any>
                                } else {
                                    if let Some(__value) = __union_source
                                        .downcast_ref::<crate::civ3_ai::worker_ai::WorkerPlan>(
                                    ) {
                                        Box::new(__value.clone()) as Box<dyn std::any::Any>
                                    } else {
                                        if let Some(__value) =
                                            __union_source.downcast_ref::<MissionTask>()
                                        {
                                            Box::new(__value.clone()) as Box<dyn std::any::Any>
                                        } else {
                                            return Err("unsupported union value".into());
                                        }
                                    }
                                }
                            }
                        }
                    }
                    None => return Err("expected a union value".into()),
                };
                self_.plans.insert((unit).id, {
                    let __union_source = &(plan);
                    if let Some(__value) =
                        __union_source.downcast_ref::<crate::civ3_ai::combat_ai::CombatPlan>()
                    {
                        Box::new(__value.clone()) as Box<dyn std::any::Any>
                    } else {
                        if let Some(__value) = __union_source
                            .downcast_ref::<crate::civ3_ai::defender_ai::DefensePlan>(
                        ) {
                            Box::new(__value.clone()) as Box<dyn std::any::Any>
                        } else {
                            if let Some(__value) = __union_source
                                .downcast_ref::<crate::civ3_ai::explorer_ai::ExplorationPlan>(
                            ) {
                                Box::new(__value.clone()) as Box<dyn std::any::Any>
                            } else {
                                if let Some(__value) = __union_source
                                    .downcast_ref::<crate::civ3_ai::worker_ai::WorkerPlan>(
                                ) {
                                    Box::new(__value.clone()) as Box<dyn std::any::Any>
                                } else {
                                    if let Some(__value) =
                                        __union_source.downcast_ref::<MissionTask>()
                                    {
                                        Box::new(__value.clone()) as Box<dyn std::any::Any>
                                    } else {
                                        panic!("unsupported union value")
                                    }
                                }
                            }
                        }
                    }
                });
                if (before
                    == (
                        (unit).x,
                        (unit).y,
                        (unit).movement_remaining,
                        (unit).worker_job.clone(),
                        (unit).fortified,
                    ))
                {
                    CivilizationAI___clear(&mut self_, game.clone(), unit.clone())?;
                    break;
                }
            }
            if (!(({
                let mut __comprehension_result_55: Vec<bool> = Vec::new();
                let __comprehension_source_54 = (&(game).units);
                for other in __comprehension_source_54.iter() {
                    __comprehension_result_55.push(((other).id == (unit).id));
                }
                __comprehension_result_55
            })
            .into_iter()
            .any(|__value| __value))
                || ((unit).fortified || {
                    let __needle = (unit).id;
                    let __container = &(self_).plans;
                    __container.contains_key(&__needle)
                }))
            {
                break;
            }
        }
        {
            reports.push(AIUnitTurn {
                unit: (unit).id,
                moves: (moves).iter().cloned().collect::<Vec<_>>(),
                bombing: None,
                rebase: None,
            });
        };
    }
    let (mut game, mut movement_end): (
        crate::openciv3::game_state::GameState,
        crate::openciv3::turn_phases::MovementEnd,
    ) = {
        let __call_56_0 = game.clone();
        let __call_56_1 = owner;
        let __call_56_2 = rng.clone();
        crate::openciv3::turn_phases::end_player_movement_state(
            __call_56_0,
            __call_56_1,
            __call_56_2,
        )
    }?;
    self_.last_game = Some(game);
    Ok((reports).iter().cloned().collect::<Vec<_>>())
}

// Python: civ3_ai/civilization_ai.py:112
pub(crate) fn _forward_airbase__airbase_score(
    targets: &[crate::openciv3::world::Tile],
    game: &crate::openciv3::game_state::GameState,
    mut radius: i64,
    base: &crate::openciv3::world::Tile,
) -> rt::Result<(i64, i64)> {
    let mut distances: Vec<i64> = {
        let mut __comprehension_result_58: Vec<i64> = Vec::new();
        let __comprehension_source_57 = (targets);
        for target in __comprehension_source_57.iter() {
            __comprehension_result_58.push(crate::strategy::grid::distance(
                &({
                    let __structural_value = &(game).world;
                    crate::strategy::grid::DistanceMap {
                        width: (__structural_value).width,
                        height: (__structural_value).height,
                        wrap_x: (__structural_value).wrap_x,
                        wrap_y: (__structural_value).wrap_y,
                    }
                }),
                &({
                    let __structural_value = base;
                    crate::strategy::grid::GridPoint {
                        x: (__structural_value).x,
                        y: (__structural_value).y,
                    }
                }),
                &({
                    let __structural_value = target;
                    crate::strategy::grid::GridPoint {
                        x: (__structural_value).x,
                        y: (__structural_value).y,
                    }
                }),
            )?);
        }
        __comprehension_result_58
    };
    Ok((
        ({
            let mut __comprehension_result_60: Vec<bool> = Vec::new();
            let __comprehension_source_59 = (&distances);
            for gap in __comprehension_source_59.iter().copied() {
                __comprehension_result_60.push({
                    let __compare_0 = 0i64;
                    let __compare_1 = gap;
                    if (__compare_0 < __compare_1) {
                        let __compare_2 = radius;
                        (__compare_1 <= __compare_2)
                    } else {
                        false
                    }
                });
            }
            __comprehension_result_60
        })
        .into_iter()
        .map(|value| value as i64)
        .sum::<i64>(),
        ({
            let __values = &distances;
            let mut __items = __values.iter();
            let mut __best = __items.next().ok_or("min() arg is an empty sequence")?;
            for __candidate in __items {
                if __candidate < __best {
                    __best = __candidate;
                }
            }
            (*__best).clone()
        })
        .checked_neg()
        .ok_or("integer overflow")?,
    ))
}

// Python: civ3_ai/civilization_ai.py:341
pub(crate) fn CivilizationAI__play_movement__order(
    mut game: crate::openciv3::game_state::GameState,
    mut unit: crate::openciv3::units::Unit,
) -> rt::Result<i64> {
    let mut kind: crate::openciv3::unit_rules::UnitPrototype =
        rt::at(&(&(&(game).scenario).rules).units, (unit).prototype)?;
    Ok((if (((kind).orders & 4194304i64) != 0i64) {
        1i64
    } else {
        (if crate::openciv3::worker_rules::is_worker_prototype(&kind)? {
            2i64
        } else {
            0i64
        })
    }))
}
