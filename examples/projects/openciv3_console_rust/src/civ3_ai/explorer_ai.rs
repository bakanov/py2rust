use py2rust_service_runtime as rt;

#[derive(Clone, PartialEq)]
pub struct ExplorationPlan {
    pub path: crate::openciv3::pathfinding::UnitPath,
    pub score: i64,
}

#[derive(Clone, PartialEq)]
pub struct ExplorationStep {
    pub plan: Option<ExplorationPlan>,
    pub movement: Option<crate::openciv3::unit_movement::MoveResult>,
    pub unit: Option<crate::openciv3::units::Unit>,
    pub game: Option<crate::openciv3::game_state::GameState>,
}

// Python: civ3_ai/explorer_ai.py:32
pub(crate) fn exploration_score(
    game: &crate::openciv3::game_state::GameState,
    unit: &crate::openciv3::units::Unit,
    tile: &crate::openciv3::world::Tile,
) -> rt::Result<Option<i64>> {
    let mut knowledge: crate::openciv3::visibility::TileKnowledge = (&(game).visibility)
        .get(&((unit).owner))
        .ok_or("missing dict key")?
        .clone();
    let mut point: (i64, i64) = ((tile).x, (tile).y);
    if ({
        let mut __comprehension_result_760: Vec<bool> = Vec::new();
        let __comprehension_source_759 = (&(game).cities);
        for city in __comprehension_source_759.iter() {
            __comprehension_result_760.push((((city).x, (city).y) == point.clone()));
        }
        __comprehension_result_760
    })
    .into_iter()
    .any(|__value| __value)
    {
        return Ok(None);
    }
    let mut targets: Vec<Option<crate::openciv3::world::Tile>> = {
        let mut __comprehension_result_763: Vec<Option<crate::openciv3::world::Tile>> = Vec::new();
        let __comprehension_source_761 = (((knowledge).exploration_targets.clone())
            .iter()
            .map(|(__key, __value)| (__key.clone(), __value.clone()))
            .collect::<Vec<_>>());
        for (owner, target) in __comprehension_source_761.into_iter() {
            if (owner != (unit).id) {
                __comprehension_result_763.push({
                    let __star_args_762: Vec<i64> = {
                        let __tuple_value = &(target.clone());
                        vec![__tuple_value.0.clone(), __tuple_value.1.clone()]
                    };
                    if !(2..=2).contains(&__star_args_762.len()) {
                        return Err("wrong function argument count".into());
                    }
                    crate::openciv3::world::WorldMap__tile_at(
                        &(game).world,
                        rt::at(&__star_args_762, 0 as i64)?,
                        rt::at(&__star_args_762, 1 as i64)?,
                    )?
                });
            }
        }
        __comprehension_result_763
    };
    if ({
        let mut __comprehension_result_765: Vec<bool> = Vec::new();
        let __comprehension_source_764 = (&targets);
        for target in __comprehension_source_764.iter() {
            __comprehension_result_765.push(((*target).clone() == Some((*tile).clone())));
        }
        __comprehension_result_765
    })
    .into_iter()
    .any(|__value| __value)
    {
        return Ok(None);
    }
    let mut unknown: i64 = ({
        let mut __comprehension_result_767: Vec<bool> = Vec::new();
        let __comprehension_source_766 = ({
            let mut __left: Vec<crate::openciv3::world::Tile> = vec![(*tile).clone()];
            let __right: Vec<crate::openciv3::world::Tile> =
                crate::openciv3::world::WorldMap__neighbors(&(game).world, tile)?;
            __left.extend(__right);
            __left
        });
        for neighbor in __comprehension_source_766.into_iter() {
            __comprehension_result_767.push({
                let __needle = ((neighbor).x, (neighbor).y);
                let __container = &(knowledge).known;
                !__container.contains(&__needle)
            });
        }
        __comprehension_result_767
    })
    .into_iter()
    .map(|value| value as i64)
    .sum::<i64>();
    if !(unknown != 0i64) {
        return Ok(None);
    }
    let mut origin: Option<crate::openciv3::world::Tile> =
        crate::openciv3::world::WorldMap__tile_at(&(game).world, (unit).x, (unit).y)?;
    if (origin).is_none() {
        return Err("Explorer is outside the map".to_string().into());
    }
    let mut score: i64 = ({
        let __exponent = 2i64;
        if __exponent < 0 {
            return Err("negative integer exponent".into());
        }
        (unknown)
            .checked_pow(__exponent as u32)
            .ok_or("integer power overflow")?
    })
    .checked_sub(crate::strategy::grid::distance(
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
            let __structural_optional = origin;
            {
                let __structural_value = __structural_optional.ok_or("expected a value")?;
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
    )?)
    .ok_or("integer overflow")?;
    let mut cities: Vec<Option<crate::openciv3::world::Tile>> = {
        let mut __comprehension_result_769: Vec<Option<crate::openciv3::world::Tile>> = Vec::new();
        let __comprehension_source_768 = (&(game).cities);
        for city in __comprehension_source_768.iter() {
            if ((city).owner == (unit).owner) {
                __comprehension_result_769.push(crate::openciv3::world::WorldMap__tile_at(
                    &(game).world,
                    (city).x,
                    (city).y,
                )?);
            }
        }
        __comprehension_result_769
    };
    if (((cities).len() as i64) != 0i64) {
        score = (score)
            .checked_sub({
                let __values = &({
                    let mut __comprehension_result_771: Vec<i64> = Vec::new();
                    let __comprehension_source_770 = (&cities);
                    for city in __comprehension_source_770.iter() {
                        if (city).is_some() {
                            __comprehension_result_771.push(crate::strategy::grid::distance(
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
                                    let __structural_optional = city;
                                    {
                                        let __structural_value = (__structural_optional)
                                            .as_ref()
                                            .ok_or("expected a value")?;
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
                            )?);
                        }
                    }
                    __comprehension_result_771
                });
                let mut __items = __values.iter();
                let mut __best = __items.next().ok_or("min() arg is an empty sequence")?;
                for __candidate in __items {
                    if __candidate < __best {
                        __best = __candidate;
                    }
                }
                (*__best).clone()
            })
            .ok_or("integer overflow")?;
    }
    if (((targets).len() as i64) != 0i64) {
        score = (score)
            .checked_add({
                let __values = &({
                    let mut __comprehension_result_773: Vec<i64> = Vec::new();
                    let __comprehension_source_772 = (&targets);
                    for target in __comprehension_source_772.iter() {
                        if (target).is_some() {
                            __comprehension_result_773.push(crate::strategy::grid::distance(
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
                                    let __structural_optional = target;
                                    {
                                        let __structural_value = (__structural_optional)
                                            .as_ref()
                                            .ok_or("expected a value")?;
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
                            )?);
                        }
                    }
                    __comprehension_result_773
                });
                let mut __items = __values.iter();
                let mut __best = __items.next().ok_or("min() arg is an empty sequence")?;
                for __candidate in __items {
                    if __candidate < __best {
                        __best = __candidate;
                    }
                }
                (*__best).clone()
            })
            .ok_or("integer overflow")?;
    }
    Ok(Some(score))
}

// Python: civ3_ai/explorer_ai.py:55
pub(crate) fn _safe_naval_route(
    game: &crate::openciv3::game_state::GameState,
    unit: &crate::openciv3::units::Unit,
    kind: &crate::openciv3::unit_rules::UnitPrototype,
    path: &crate::openciv3::pathfinding::UnitPath,
    mut safe_sea: bool,
) -> rt::Result<bool> {
    let mut source: Option<crate::openciv3::world::Tile> =
        crate::openciv3::world::WorldMap__tile_at(&(game).world, (unit).x, (unit).y)?;
    if !((source).is_some()) {
        rt::assertion(false, &("".to_string()))?;
    }
    let mut remaining: f64 = (unit).movement_remaining;
    for mut point in (&(path).steps).iter() {
        if (remaining <= 0.0001f64) {
            if {
                let __call_774_0 = kind;
                let __call_774_1 = (&source).as_ref().ok_or("expected a value")?;
                let __call_774_2 = safe_sea;
                crate::openciv3::naval_risk::hazardous_waters(
                    __call_774_0,
                    __call_774_1,
                    __call_774_2,
                )
            }? {
                return Ok(false);
            }
            remaining = ((kind).movement as f64);
        }
        let mut target: Option<crate::openciv3::world::Tile> = {
            let __star_args_775: Vec<i64> = {
                let __tuple_value = &((*point).clone());
                vec![__tuple_value.0.clone(), __tuple_value.1.clone()]
            };
            if !(2..=2).contains(&__star_args_775.len()) {
                return Err("wrong function argument count".into());
            }
            crate::openciv3::world::WorldMap__tile_at(
                &(game).world,
                rt::at(&__star_args_775, 0 as i64)?,
                rt::at(&__star_args_775, 1 as i64)?,
            )?
        };
        if !((target).is_some()) {
            rt::assertion(false, &("".to_string()))?;
        }
        if (crate::openciv3::hydrology::land_strip(
            &(game).world,
            (&source).as_ref().ok_or("expected a value")?,
            (&target).as_ref().ok_or("expected a value")?,
        )? || !(crate::openciv3::unit_entry::EntryIntent__peaceful({
            let __call_776_0 = game;
            let __call_776_1 = unit;
            let __call_776_2 = &target;
            let __call_776_3 = false;
            crate::openciv3::unit_entry::resolve_entry(
                __call_776_0,
                __call_776_1,
                __call_776_2,
                __call_776_3,
            )
        }?)?)) {
            return Ok(false);
        }
        remaining = rt::finite(
            remaining - {
                let __call_777_0 = game;
                let __call_777_1 = (unit).owner;
                let __call_777_2 = (&source).as_ref().ok_or("expected a value")?;
                let __call_777_3 = (&target).as_ref().ok_or("expected a value")?;
                let __call_777_4 = &(Some((unit).prototype));
                let __call_777_5 = false;
                let __call_777_default_4 = &({
                    let mut __result = std::collections::BTreeSet::new();
                    for __item in vec![].into_iter() {
                        __result.insert(__item);
                    }
                    __result
                });
                crate::openciv3::pathfinding::movement_cost(
                    __call_777_0,
                    __call_777_1,
                    __call_777_2,
                    __call_777_3,
                    __call_777_default_4,
                    __call_777_4,
                    __call_777_5,
                )
            }?,
        )?;
        source = target;
    }
    Ok(!({
        let __call_778_0 = kind;
        let __call_778_1 = (&source).as_ref().ok_or("expected a value")?;
        let __call_778_2 = safe_sea;
        crate::openciv3::naval_risk::hazardous_waters(__call_778_0, __call_778_1, __call_778_2)
    }?))
}

// Python: civ3_ai/explorer_ai.py:74
pub(crate) fn plan_exploration(
    game: &crate::openciv3::game_state::GameState,
    unit: &crate::openciv3::units::Unit,
    mut reserve: bool,
) -> rt::Result<Option<ExplorationPlan>> {
    let mut knowledge: crate::openciv3::visibility::TileKnowledge = (&(game).visibility)
        .get(&((unit).owner))
        .ok_or("missing dict key")?
        .clone();
    if reserve {
        ((knowledge).exploration_targets).remove(&((unit).id));
    }
    let mut kind: crate::openciv3::unit_rules::UnitPrototype =
        rt::at(&(&(&(game).scenario).rules).units, (unit).prototype)?;
    let mut land: bool = ((kind).domain == 0i64);
    let mut avoid_wreck: bool = (((kind).domain == 1i64)
        && (((kind).abilities & (2048i64 | 4096i64)) != 0
            && !(({
                let __source = &(game).players;
                let __key = (unit).owner;
                &__source[rt::index(__source.len(), __key)?]
            })
            .human)));
    let mut safe_sea: bool =
        (avoid_wreck && crate::openciv3::naval_risk::safe_sea_travel(game, (unit).owner)?);
    let mut candidates: Vec<(i64, crate::openciv3::world::Tile)> = vec![];
    for mut tile in (&(&(game).world).tiles).iter() {
        if ({
            let __needle = ((tile).x, (tile).y);
            let __container = &(knowledge).frontier;
            !__container.contains(&__needle)
        } || (crate::openciv3::hydrology::is_water(tile)? == land))
        {
            continue;
        }
        if (avoid_wreck && {
            let __call_779_0 = &kind;
            let __call_779_1 = tile;
            let __call_779_2 = safe_sea;
            crate::openciv3::naval_risk::hazardous_waters(__call_779_0, __call_779_1, __call_779_2)
        }?) {
            continue;
        }
        let mut score: Option<i64> = exploration_score(game, unit, tile)?;
        if (score).is_some() {
            {
                candidates.push((
                    (*(score.clone()).as_ref().ok_or("expected a value")?).clone(),
                    (*tile).clone(),
                ));
            };
        }
    }
    for mut for_target_91_4 in {
        let mut __decorated: Vec<(i64, (i64, crate::openciv3::world::Tile))> = Vec::new();
        for __item in (candidates).into_iter() {
            let item = __item;
            let __key = { (item).0.clone() };
            __decorated.push((__key, item));
        }
        __decorated.sort_by(|left, right| {
            if true {
                right.0.cmp(&left.0)
            } else {
                left.0.cmp(&right.0)
            }
        });
        let mut __result = Vec::new();
        for (_, __item) in __decorated {
            __result.push(__item);
        }
        __result
    } {
        let (mut score, mut tile): (i64, crate::openciv3::world::Tile) = for_target_91_4;
        let mut path: crate::openciv3::pathfinding::UnitPath =
            crate::openciv3::pathfinding::find_path(
                game,
                unit,
                &tile,
                &({
                    let mut __result = std::collections::BTreeSet::new();
                    for __item in vec![].into_iter() {
                        __result.insert(__item);
                    }
                    __result
                }),
            )?;
        if ((path).reachable
            && (!(avoid_wreck) || {
                let __call_780_0 = game;
                let __call_780_1 = unit;
                let __call_780_2 = &kind;
                let __call_780_3 = &path;
                let __call_780_4 = safe_sea;
                _safe_naval_route(
                    __call_780_0,
                    __call_780_1,
                    __call_780_2,
                    __call_780_3,
                    __call_780_4,
                )
            }?))
        {
            if reserve {
                knowledge
                    .exploration_targets
                    .insert((unit).id, (path).destination.clone());
            }
            return Ok(Some(ExplorationPlan {
                path: path,
                score: score,
            }));
        }
    }
    if (reserve
        && (!(land) && (!(avoid_wreck) || !(((&(knowledge).frontier).len() as i64) != 0i64))))
    {
        knowledge.fully_explored_oceans = true;
    }
    Ok(None)
}

// Python: civ3_ai/explorer_ai.py:102
pub(crate) fn advance_exploration_plan(
    mut game: crate::openciv3::game_state::GameState,
    mut unit: crate::openciv3::units::Unit,
    plan: &ExplorationPlan,
    rng: &Option<rt::Random>,
) -> rt::Result<ExplorationStep> {
    let mut knowledge: crate::openciv3::visibility::TileKnowledge = (&(game).visibility)
        .get(&((unit).owner))
        .ok_or("missing dict key")?
        .clone();
    let mut kind: crate::openciv3::unit_rules::UnitPrototype =
        rt::at(&(&(&(game).scenario).rules).units, (unit).prototype)?;
    let mut avoid_wreck: bool = (((kind).domain == 1i64)
        && (((kind).abilities & (2048i64 | 4096i64)) != 0
            && !(({
                let __source = &(game).players;
                let __key = (unit).owner;
                &__source[rt::index(__source.len(), __key)?]
            })
            .human)));
    let mut safe_sea: bool =
        (avoid_wreck && crate::openciv3::naval_risk::safe_sea_travel(&game, (unit).owner)?);
    let mut origin: Option<crate::openciv3::world::Tile> =
        crate::openciv3::world::WorldMap__tile_at(&(game).world, (unit).x, (unit).y)?;
    let mut endangered: bool = (avoid_wreck
        && ((origin).is_some() && {
            let __call_781_0 = &kind;
            let __call_781_1 = (&origin).as_ref().ok_or("expected a value")?;
            let __call_781_2 = safe_sea;
            crate::openciv3::naval_risk::hazardous_waters(__call_781_0, __call_781_1, __call_781_2)
        }?));
    if (!(({
        let mut __comprehension_result_783: Vec<bool> = Vec::new();
        let __comprehension_source_782 = (&(game).units);
        for other in __comprehension_source_782.iter() {
            __comprehension_result_783.push(((other).id == (unit).id));
        }
        __comprehension_result_783
    })
    .into_iter()
    .any(|__value| __value))
        || (({
            let __needle = (&(plan).path).destination.clone();
            let __container = &(knowledge).known;
            __container.contains(&__needle)
        } && !(endangered))
            || ((((unit).x, (unit).y) == (&(plan).path).destination.clone())
                || !(((&(&(plan).path).steps).len() as i64) != 0i64))))
    {
        ((knowledge).exploration_targets).remove(&((unit).id));
        return Ok(ExplorationStep {
            plan: None,
            game: Some(game),
            movement: None,
            unit: None,
        });
    }
    let mut destination: Option<crate::openciv3::world::Tile> = {
        let __star_args_784: Vec<i64> = {
            let __tuple_value = &(rt::at(&(&(plan).path).steps, 0i64)?);
            vec![__tuple_value.0.clone(), __tuple_value.1.clone()]
        };
        if !(2..=2).contains(&__star_args_784.len()) {
            return Err("wrong function argument count".into());
        }
        crate::openciv3::world::WorldMap__tile_at(
            &(game).world,
            rt::at(&__star_args_784, 0 as i64)?,
            rt::at(&__star_args_784, 1 as i64)?,
        )?
    };
    let mut entering_risk: bool = (avoid_wreck
        && ((destination).is_some() && {
            let __call_785_0 = &kind;
            let __call_785_1 = (&destination).as_ref().ok_or("expected a value")?;
            let __call_785_2 = safe_sea;
            crate::openciv3::naval_risk::hazardous_waters(__call_785_0, __call_785_1, __call_785_2)
        }?));
    if (entering_risk
        && !({
            let __call_786_0 = &game;
            let __call_786_1 = &unit;
            let __call_786_2 = &kind;
            let __call_786_3 = &(plan).path;
            let __call_786_4 = safe_sea;
            _safe_naval_route(
                __call_786_0,
                __call_786_1,
                __call_786_2,
                __call_786_3,
                __call_786_4,
            )
        }?))
    {
        ((knowledge).exploration_targets).remove(&((unit).id));
        return Ok(ExplorationStep {
            plan: None,
            game: Some(game),
            movement: None,
            unit: None,
        });
    }
    let mut result: crate::openciv3::unit_movement::MoveResult = {
        let __call_787_0 = &game;
        let __call_787_1 = &unit;
        let __call_787_2 = &destination;
        let __call_787_3 = rng;
        let __call_787_default_3 = &({
            let mut __result = std::collections::BTreeSet::new();
            for __item in vec![].into_iter() {
                __result.insert(__item);
            }
            __result
        });
        let __call_787_default_4 = None;
        crate::openciv3::unit_movement::move_unit(
            __call_787_0,
            __call_787_1,
            __call_787_2,
            __call_787_default_3,
            __call_787_default_4,
            __call_787_3,
        )
    }?;
    unit = crate::openciv3::unit_movement::apply_move_result(
        unit,
        {
            let __source = &(&(plan).path).steps;
            let __key = 0i64;
            &__source[rt::index(__source.len(), __key)?]
        },
        &result,
    )?;
    let mut unit_index: Option<i64> = {
        let __find_source_788 = ((game).units.clone())
            .into_iter()
            .enumerate()
            .map(|(__index, __value)| (__index as i64 + 0i64, __value))
            .collect::<Vec<_>>();
        let mut __find_result_788: Option<i64> = None;
        for (index, candidate) in __find_source_788.into_iter() {
            if ((candidate).id == (unit).id) {
                __find_result_788 = Some(index);
                break;
            }
        }
        __find_result_788
    };
    if (unit_index).is_some() {
        {
            let __index = rt::index(
                game.units.len(),
                (*(unit_index).as_ref().ok_or("expected a value")?).clone(),
            )?;
            game.units[__index] = unit.clone();
        }
    }
    game.visibility = {
        let __call_789_0 = &(game).world;
        let __call_789_1 = &(game).cities;
        let __call_789_2 = &(game).units;
        let __call_789_3 = &(&(game).scenario).rules;
        let __call_789_4 = &(game).ownership;
        let __call_789_5 = (game).visibility.clone();
        let __call_789_6 = &(Some((unit).owner));
        let __call_789_default_6 = None;
        crate::openciv3::visibility::update_visibility(
            __call_789_0,
            __call_789_1,
            __call_789_2,
            __call_789_3,
            __call_789_4,
            __call_789_5,
            __call_789_default_6,
            __call_789_6,
        )
    }?;
    if ((result).status.clone() == crate::openciv3::unit_movement::MoveStatus::EXHAUSTED) {
        return Ok(ExplorationStep {
            plan: Some((*plan).clone()),
            movement: Some(result),
            unit: Some(unit),
            game: Some(game),
        });
    }
    if (((result).status.clone() != crate::openciv3::unit_movement::MoveStatus::MOVED)
        || ((&(result).combat).is_some()
            || ((&(result).raid).is_some()
                || (({
                    let __needle = (&(plan).path).destination.clone();
                    let __container = &(knowledge).known;
                    __container.contains(&__needle)
                } && !(entering_risk))
                    || (((&(&(plan).path).steps).len() as i64) == 1i64)))))
    {
        ((knowledge).exploration_targets).remove(&((unit).id));
        return Ok(ExplorationStep {
            plan: None,
            movement: Some(result),
            unit: Some(unit),
            game: Some(game),
        });
    }
    Ok(ExplorationStep {
        plan: Some({
            let mut __replacement = ((*plan).clone()).clone();
            __replacement.path = {
                let mut __replacement = ((plan).path.clone()).clone();
                __replacement.steps = rt::list_slice(&(&(plan).path).steps, 1i64, i64::MAX);
                __replacement
            };
            __replacement
        }),
        movement: Some(result),
        unit: Some(unit),
        game: Some(game),
    })
}
