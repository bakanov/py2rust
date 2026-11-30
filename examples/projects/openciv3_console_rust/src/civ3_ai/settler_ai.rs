use py2rust_service_runtime as rt;

#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash, serde::Serialize)]
pub enum SettlerStatus {
    MOVED,
    WAITING,
    RETARGETED,
    REPLAN,
    FOUNDED,
    REMOVED,
}

#[derive(Clone, PartialEq)]
pub struct SettlerStep {
    pub status: SettlerStatus,
    pub movement: Option<crate::openciv3::unit_movement::MoveResult>,
    pub city: Option<i64>,
    pub game: Option<crate::openciv3::game_state::GameState>,
    pub settler: Option<crate::openciv3::units::Unit>,
}

// Python: civ3_ai/settler_ai.py:24
pub(crate) fn _move_settler(
    game: &crate::openciv3::game_state::GameState,
    mut settler: crate::openciv3::units::Unit,
    point: &(i64, i64),
    mut rng: rt::Random,
) -> rt::Result<(
    crate::openciv3::units::Unit,
    crate::openciv3::unit_movement::MoveResult,
)> {
    let mut movement: crate::openciv3::unit_movement::MoveResult = {
        let __call_864_0 = game;
        let __call_864_1 = &settler;
        let __call_864_2 = &({
            let __star_args_865: Vec<i64> = {
                let __tuple_value = &((*point).clone());
                vec![__tuple_value.0.clone(), __tuple_value.1.clone()]
            };
            if !(2..=2).contains(&__star_args_865.len()) {
                return Err("wrong function argument count".into());
            }
            crate::openciv3::world::WorldMap__tile_at(
                &(game).world,
                rt::at(&__star_args_865, 0 as i64)?,
                rt::at(&__star_args_865, 1 as i64)?,
            )?
        });
        let __call_864_3 = &(Some(rng.clone()));
        let __call_864_default_3 = &({
            let mut __result = std::collections::BTreeSet::new();
            for __item in vec![].into_iter() {
                __result.insert(__item);
            }
            __result
        });
        let __call_864_default_4 = None;
        crate::openciv3::unit_movement::move_unit(
            __call_864_0,
            __call_864_1,
            __call_864_2,
            __call_864_default_3,
            __call_864_default_4,
            __call_864_3,
        )
    }?;
    if ((movement).status.clone() == crate::openciv3::unit_movement::MoveStatus::MOVED) {
        let mut tuple_fields_27_8: (i64, i64) = ((settler).x, (settler).y);
        settler.previous_x = (tuple_fields_27_8).0.clone();
        settler.previous_y = (tuple_fields_27_8).1.clone();
        let mut tuple_fields_28_8: (i64, i64) = (*point).clone();
        settler.x = (tuple_fields_28_8).0.clone();
        settler.y = (tuple_fields_28_8).1.clone();
        settler.movement_remaining =
            (0.0f64).max(rt::finite((settler).movement_remaining - (movement).cost)?);
    }
    Ok((settler, movement))
}

// Python: civ3_ai/settler_ai.py:51
pub(crate) fn _retarget(
    game: &crate::openciv3::game_state::GameState,
    mut settler: crate::openciv3::units::Unit,
) -> rt::Result<SettlerStep> {
    let mut mission: Option<crate::openciv3::unit_missions::SettlerMission> =
        (settler).settler_mission.clone();
    if !((mission).is_some()) {
        rt::assertion(false, &("".to_string()))?;
    }
    if (((*(mission.clone()).as_ref().ok_or("expected a value")?).clone())
        .destination
        .clone())
    .is_some()
    {
        (((*(mission.clone()).as_ref().ok_or("expected a value")?).clone())
            .excluded
            .clone())
        .insert(
            (*(((*(mission.clone()).as_ref().ok_or("expected a value")?).clone())
                .destination
                .clone())
            .as_ref()
            .ok_or("expected a value")?)
            .clone(),
        );
    }
    crate::openciv3::unit_missions::plan_settler(game, settler.clone())?;
    settler.movement_remaining = 0.0f64;
    Ok(SettlerStep {
        status: SettlerStatus::RETARGETED,
        settler: Some(settler),
        movement: None,
        city: None,
        game: None,
    })
}

// Python: civ3_ai/settler_ai.py:61
pub(crate) fn advance_settler(
    mut game: crate::openciv3::game_state::GameState,
    mut settler: crate::openciv3::units::Unit,
    mut rng: rt::Random,
) -> rt::Result<SettlerStep> {
    if !(({
        let mut __comprehension_result_867: Vec<bool> = Vec::new();
        let __comprehension_source_866 = (&(game).units);
        for unit in __comprehension_source_866.iter() {
            __comprehension_result_867.push(((unit).id == (settler).id));
        }
        __comprehension_result_867
    })
    .into_iter()
    .any(|__value| __value))
    {
        return Ok(SettlerStep {
            status: SettlerStatus::REMOVED,
            settler: Some(settler),
            movement: None,
            city: None,
            game: None,
        });
    }
    if ((settler).movement_remaining <= 0.0001f64) {
        return Ok(SettlerStep {
            status: SettlerStatus::WAITING,
            settler: Some(settler),
            movement: None,
            city: None,
            game: None,
        });
    }
    let mut mission: crate::openciv3::unit_missions::SettlerMission =
        match ((settler).settler_mission.clone()) {
            Some(__value) => __value,
            None => crate::openciv3::unit_missions::plan_settler(&game, settler.clone())?,
        };
    if (AsRef::<str>::as_ref(&(mission).goal) == "join_city") {
        let mut routes: Vec<(
            crate::openciv3::pathfinding::UnitPath,
            crate::openciv3::cities::City,
        )> = vec![];
        for mut city in (&(game).cities).iter() {
            if !(crate::openciv3::city_growth::can_join_city(&game, &settler, city)?) {
                continue;
            }
            let mut center: Option<crate::openciv3::world::Tile> =
                crate::openciv3::world::WorldMap__tile_at(&(game).world, (city).x, (city).y)?;
            if (center).is_none() {
                continue;
            }
            let mut route: crate::openciv3::pathfinding::UnitPath =
                crate::openciv3::pathfinding::find_path(
                    &game,
                    &settler,
                    (&center).as_ref().ok_or("expected a value")?,
                    &({
                        let mut __result = std::collections::BTreeSet::new();
                        for __item in vec![].into_iter() {
                            __result.insert(__item);
                        }
                        __result
                    }),
                )?;
            if (route).reachable {
                {
                    routes.push((route.clone(), (*city).clone()));
                };
            }
        }
        if (((routes).len() as i64) != 0i64) {
            let (mut route, mut city): (
                crate::openciv3::pathfinding::UnitPath,
                crate::openciv3::cities::City,
            ) = {
                let __values = &routes;
                let mut __items = __values.iter();
                let mut __best = __items.next().ok_or("min() arg is an empty sequence")?;
                let mut __best_key = {
                    let item = (*__best).clone();
                    (
                        (&(item).0).cost,
                        ((&(&(item).0).steps).len() as i64),
                        (&(item).1).id,
                    )
                };
                for __candidate in __items {
                    let __key = {
                        let item = (*__candidate).clone();
                        (
                            (&(item).0).cost,
                            ((&(&(item).0).steps).len() as i64),
                            (&(item).1).id,
                        )
                    };
                    if __key < __best_key {
                        __best = __candidate;
                        __best_key = __key;
                    }
                }
                (*__best).clone()
            };
            if !(((&(route).steps).len() as i64) != 0i64) {
                crate::openciv3::city_growth::join_city(&game, &settler, city.clone())?;
                return Ok(SettlerStep {
                    status: SettlerStatus::REMOVED,
                    city: Some((city).id),
                    settler: Some(settler),
                    movement: None,
                    game: None,
                });
            }
            mission.destination = Some((route).destination.clone());
            let (mut settler, mut movement): (
                crate::openciv3::units::Unit,
                crate::openciv3::unit_movement::MoveResult,
            ) = _move_settler(
                &game,
                settler.clone(),
                {
                    let __source = &(route).steps;
                    let __key = 0i64;
                    &__source[rt::index(__source.len(), __key)?]
                },
                rng.clone(),
            )?;
            if ((movement).status.clone() == crate::openciv3::unit_movement::MoveStatus::MOVED) {
                return Ok(SettlerStep {
                    status: SettlerStatus::MOVED,
                    movement: Some(movement),
                    settler: Some(settler),
                    city: None,
                    game: None,
                });
            }
            if ((movement).status.clone() == crate::openciv3::unit_movement::MoveStatus::KILLED) {
                return Ok(SettlerStep {
                    status: SettlerStatus::REMOVED,
                    movement: Some(movement),
                    settler: Some(settler),
                    city: None,
                    game: None,
                });
            }
            settler.movement_remaining = 0.0f64;
            return Ok(SettlerStep {
                status: SettlerStatus::WAITING,
                movement: Some(movement),
                settler: Some(settler),
                city: None,
                game: None,
            });
        }
        crate::openciv3::unit_lifecycle::remove_unit(&game, &settler)?;
        return Ok(SettlerStep {
            status: SettlerStatus::REMOVED,
            settler: Some(settler),
            movement: None,
            city: None,
            game: None,
        });
    }
    let mut target: Option<crate::openciv3::world::Tile> = (if (&(mission).destination).is_some() {
        {
            let __star_args_868: Vec<i64> = {
                let __tuple_value = &((*((mission).destination.clone())
                    .as_ref()
                    .ok_or("expected a value")?)
                .clone());
                vec![__tuple_value.0.clone(), __tuple_value.1.clone()]
            };
            if !(2..=2).contains(&__star_args_868.len()) {
                return Err("wrong function argument count".into());
            }
            crate::openciv3::world::WorldMap__tile_at(
                &(game).world,
                rt::at(&__star_args_868, 0 as i64)?,
                rt::at(&__star_args_868, 1 as i64)?,
            )?
        }
    } else {
        None
    });
    let mut centers: std::collections::BTreeSet<(i64, i64)> = {
        let mut __comprehension_result_870: std::collections::BTreeSet<(i64, i64)> =
            std::collections::BTreeSet::new();
        let __comprehension_source_869 = (&(game).cities);
        for city in __comprehension_source_869.iter() {
            __comprehension_result_870.insert(((city).x, (city).y));
        }
        __comprehension_result_870
    };
    if ((target).is_none()
        || ({
            let __needle = (
                ((*(target.clone()).as_ref().ok_or("expected a value")?).clone()).x,
                ((*(target.clone()).as_ref().ok_or("expected a value")?).clone()).y,
            );
            let __container = &centers;
            __container.contains(&__needle)
        } || ({
            let mut __comprehension_result_872: Vec<bool> = Vec::new();
            let __comprehension_source_871 = (crate::openciv3::world::WorldMap__neighbors(
                &(game).world,
                (&target).as_ref().ok_or("expected a value")?,
            )?);
            for tile in __comprehension_source_871.into_iter() {
                __comprehension_result_872.push({
                    let __needle = ((tile).x, (tile).y);
                    let __container = &centers;
                    __container.contains(&__needle)
                });
            }
            __comprehension_result_872
        })
        .into_iter()
        .any(|__value| __value)))
    {
        crate::openciv3::unit_missions::clear_unit_missions(game, settler.clone())?;
        return Ok(SettlerStep {
            status: SettlerStatus::REPLAN,
            settler: Some(settler),
            movement: None,
            city: None,
            game: None,
        });
    }
    if (Some(((settler).x, (settler).y)) == (mission).destination.clone()) {
        if !(crate::openciv3::city_founding::can_found_city(&game, &settler)?) {
            return _retarget(&game, settler);
        }
        let (mut game, mut city): (
            crate::openciv3::game_state::GameState,
            crate::openciv3::cities::City,
        ) = {
            let __call_873_0 = game.clone();
            let __call_873_1 = &(settler.clone());
            let __call_873_2 =
                &(crate::openciv3::city_names::next_city_name(&game, (settler).owner)?);
            let __call_873_3 = rng.clone();
            crate::openciv3::city_founding::found_city_state(
                __call_873_0,
                __call_873_1,
                __call_873_2,
                __call_873_3,
            )
        }?;
        return Ok(SettlerStep {
            status: SettlerStatus::FOUNDED,
            city: Some((city).id),
            game: Some(game),
            settler: Some(settler),
            movement: None,
        });
    }
    if (&(mission).escort).is_none() {
        settler.movement_remaining = 0.0f64;
        return Ok(SettlerStep {
            status: SettlerStatus::WAITING,
            settler: Some(settler),
            movement: None,
            city: None,
            game: None,
        });
    }
    let mut path: crate::openciv3::pathfinding::UnitPath = crate::openciv3::pathfinding::find_path(
        &game,
        &settler,
        (&target).as_ref().ok_or("expected a value")?,
        &({
            let mut __result = std::collections::BTreeSet::new();
            for __item in vec![].into_iter() {
                __result.insert(__item);
            }
            __result
        }),
    )?;
    if (!((path).reachable) || !(((&(path).steps).len() as i64) != 0i64)) {
        return _retarget(&game, settler);
    }
    let (mut settler, mut movement): (
        crate::openciv3::units::Unit,
        crate::openciv3::unit_movement::MoveResult,
    ) = _move_settler(
        &game,
        settler.clone(),
        {
            let __source = &(path).steps;
            let __key = 0i64;
            &__source[rt::index(__source.len(), __key)?]
        },
        rng.clone(),
    )?;
    if ((movement).status.clone() == crate::openciv3::unit_movement::MoveStatus::MOVED) {
        return Ok(SettlerStep {
            status: SettlerStatus::MOVED,
            movement: Some(movement),
            settler: Some(settler),
            city: None,
            game: None,
        });
    }
    if ((movement).status.clone() == crate::openciv3::unit_movement::MoveStatus::KILLED) {
        return Ok(SettlerStep {
            status: SettlerStatus::REMOVED,
            movement: Some(movement),
            settler: Some(settler),
            city: None,
            game: None,
        });
    }
    _retarget(&game, settler)
}

// Python: civ3_ai/settler_ai.py:117
pub(crate) fn recruit_escort(
    game: &crate::openciv3::game_state::GameState,
    escort: &crate::openciv3::units::Unit,
) -> rt::Result<Option<crate::openciv3::units::Unit>> {
    if ((&(escort).escorting).is_some()
        || !(crate::openciv3::unit_entry::can_defend_on_land(game, escort)?))
    {
        return Ok(None);
    }
    for mut settler in (&(game).units).iter() {
        if (((settler).id != (escort).id)
            && (((settler).owner == (escort).owner)
                && ((((settler).x, (settler).y) == ((escort).x, (escort).y))
                    && ((&(settler).transported_by).is_none()
                        && ((&(settler).settler_mission).is_some()
                            && (((((*((settler).settler_mission.clone())
                                .as_ref()
                                .ok_or("expected a value")?)
                            .clone())
                            .goal
                            .clone())
                            .as_str()
                                == "build_city")
                                && (((*((settler).settler_mission.clone())
                                    .as_ref()
                                    .ok_or("expected a value")?)
                                .clone())
                                .escort
                                .clone())
                                .is_none()))))))
        {
            crate::openciv3::unit_missions::assign_escort(game, settler, escort)?;
            return Ok(Some((*settler).clone()));
        }
    }
    Ok(None)
}

/// Move the settler first, then catch up and consume remaining escort movement.
// Python: civ3_ai/settler_ai.py:129
pub(crate) fn play_escort_state(
    mut game: crate::openciv3::game_state::GameState,
    mut escort: crate::openciv3::units::Unit,
    mut rng: rt::Random,
) -> rt::Result<(
    crate::openciv3::game_state::GameState,
    crate::openciv3::units::Unit,
    crate::openciv3::units::Unit,
    Vec<crate::openciv3::unit_movement::MoveResult>,
)> {
    let mut settler: Option<crate::openciv3::units::Unit> = {
        let __find_source_874 = &(game).units;
        let mut __find_result_874: Option<crate::openciv3::units::Unit> = None;
        for unit in __find_source_874.iter() {
            if (Some((unit).id) == (escort).escorting.clone()) {
                __find_result_874 = Some((*unit).clone());
                break;
            }
        }
        __find_result_874
    };
    if ((settler).is_none()
        || (((*(settler.clone()).as_ref().ok_or("expected a value")?).clone())
            .settler_mission
            .clone())
        .is_none())
    {
        escort.escorting = None;
        return Ok((game, escort.clone(), escort.clone(), vec![]));
    }
    while ((((*(settler.clone()).as_ref().ok_or("expected a value")?).clone()).movement_remaining
        > 0.0001f64)
        && (((*(settler.clone()).as_ref().ok_or("expected a value")?).clone())
            .transported_by
            .clone())
        .is_none())
    {
        let mut before: (i64, i64, f64) = (
            ((*(settler.clone()).as_ref().ok_or("expected a value")?).clone()).x,
            ((*(settler.clone()).as_ref().ok_or("expected a value")?).clone()).y,
            ((*(settler.clone()).as_ref().ok_or("expected a value")?).clone()).movement_remaining,
        );
        let mut result: SettlerStep = {
            let __call_875_0 = game.clone();
            let __call_875_1 = (*(settler.clone()).as_ref().ok_or("expected a value")?).clone();
            let __call_875_2 = rng.clone();
            advance_settler(__call_875_0, __call_875_1, __call_875_2)
        }?;
        if (&(result).game).is_some() {
            game = (*((result).game.clone()).as_ref().ok_or("expected a value")?).clone();
        }
        if (&(result).settler).is_some() {
            settler = (result).settler.clone();
        }
        if {
            let __needle = (result).status.clone();
            let __container = &({
                let __tuple_value = &((
                    SettlerStatus::FOUNDED,
                    SettlerStatus::REMOVED,
                    SettlerStatus::REPLAN,
                ));
                vec![
                    __tuple_value.0.clone(),
                    __tuple_value.1.clone(),
                    __tuple_value.2.clone(),
                ]
            });
            __container.contains(&__needle)
        } {
            return Ok((
                game,
                escort,
                (*(settler).as_ref().ok_or("expected a value")?).clone(),
                vec![],
            ));
        }
        if ((result).status.clone() != SettlerStatus::MOVED) {
            break;
        }
        if (before
            == (
                ((*(settler.clone()).as_ref().ok_or("expected a value")?).clone()).x,
                ((*(settler.clone()).as_ref().ok_or("expected a value")?).clone()).y,
                ((*(settler.clone()).as_ref().ok_or("expected a value")?).clone())
                    .movement_remaining,
            ))
        {
            settler
                .as_mut()
                .ok_or("expected a value")?
                .movement_remaining = 0.0f64;
            return Ok((
                game,
                escort,
                (*(settler).as_ref().ok_or("expected a value")?).clone(),
                vec![],
            ));
        }
    }
    if (((escort).x, (escort).y)
        == (
            ((*(settler.clone()).as_ref().ok_or("expected a value")?).clone()).x,
            ((*(settler.clone()).as_ref().ok_or("expected a value")?).clone()).y,
        ))
    {
        escort.movement_remaining = 0.0f64;
        return Ok((
            game,
            escort,
            (*(settler).as_ref().ok_or("expected a value")?).clone(),
            vec![],
        ));
    }
    let mut tile: Option<crate::openciv3::world::Tile> = crate::openciv3::world::WorldMap__tile_at(
        &(game).world,
        ((*(settler.clone()).as_ref().ok_or("expected a value")?).clone()).x,
        ((*(settler.clone()).as_ref().ok_or("expected a value")?).clone()).y,
    )?;
    if !((tile).is_some()) {
        rt::assertion(false, &("".to_string()))?;
    }
    let mut path: crate::openciv3::pathfinding::UnitPath = crate::openciv3::pathfinding::find_path(
        &game,
        &escort,
        (&tile).as_ref().ok_or("expected a value")?,
        &({
            let mut __result = std::collections::BTreeSet::new();
            for __item in vec![].into_iter() {
                __result.insert(__item);
            }
            __result
        }),
    )?;
    let mut progress: crate::openciv3::unit_movement::PathProgress = {
        let __call_876_0 = &game;
        let __call_876_1 = &escort;
        let __call_876_2 = &path;
        let __call_876_3 = &(Some(rng.clone()));
        let __call_876_default_3 = &({
            let mut __result = std::collections::BTreeSet::new();
            for __item in vec![].into_iter() {
                __result.insert(__item);
            }
            __result
        });
        let __call_876_default_4 = &None;
        crate::openciv3::unit_movement::follow_path(
            __call_876_0,
            __call_876_1,
            __call_876_2,
            __call_876_default_3,
            __call_876_default_4,
            __call_876_3,
        )
    }?;
    for mut for_target_156_4 in ((progress).moves.clone())
        .into_iter()
        .enumerate()
        .map(|(__index, __value)| (__index as i64 + 0i64, __value))
        .collect::<Vec<_>>()
    {
        let (mut index, mut movement): (i64, crate::openciv3::unit_movement::MoveResult) =
            for_target_156_4;
        escort = crate::openciv3::unit_movement::apply_move_result(
            escort,
            {
                let __source = &(path).steps;
                let __key = index;
                &__source[rt::index(__source.len(), __key)?]
            },
            &movement,
        )?;
    }
    if (((escort).x, (escort).y)
        == (
            ((*(settler.clone()).as_ref().ok_or("expected a value")?).clone()).x,
            ((*(settler.clone()).as_ref().ok_or("expected a value")?).clone()).y,
        ))
    {
        escort.movement_remaining = 0.0f64;
    }
    let mut stopped: Option<crate::openciv3::unit_movement::MoveResult> =
        (progress).stopped.clone();
    if ((stopped).is_some()
        && match (stopped.clone()) {
            Some(__value) => {
                let __needle = __value;
                let __container = &(progress).moves;
                !__container.contains(&__needle)
            }
            None => true,
        })
    {
        return Ok((
            game,
            escort,
            (*(settler).as_ref().ok_or("expected a value")?).clone(),
            {
                let mut __left: Vec<crate::openciv3::unit_movement::MoveResult> =
                    (progress).moves.clone();
                let __right: Vec<crate::openciv3::unit_movement::MoveResult> = ({
                    let __tuple_value = &((stopped,));
                    vec![__tuple_value.0.clone()]
                })
                .into_iter()
                .map(|__value| __value.ok_or("expected a value".into()))
                .collect::<rt::Result<Vec<_>>>()?;
                __left.extend(__right);
                __left
            },
        ));
    }
    Ok((
        game,
        escort,
        (*(settler).as_ref().ok_or("expected a value")?).clone(),
        (progress).moves.clone(),
    ))
}

// Python: civ3_ai/settler_ai.py:166
pub(crate) fn play_escort(
    game: &crate::openciv3::game_state::GameState,
    escort: &crate::openciv3::units::Unit,
    mut rng: rt::Random,
) -> rt::Result<Vec<crate::openciv3::unit_movement::MoveResult>> {
    let (_, _, _, mut moves): (
        crate::openciv3::game_state::GameState,
        crate::openciv3::units::Unit,
        crate::openciv3::units::Unit,
        Vec<crate::openciv3::unit_movement::MoveResult>,
    ) = {
        let __call_877_0 = (*game).clone();
        let __call_877_1 = (*escort).clone();
        let __call_877_2 = rng.clone();
        play_escort_state(__call_877_0, __call_877_1, __call_877_2)
    }?;
    Ok(moves)
}
