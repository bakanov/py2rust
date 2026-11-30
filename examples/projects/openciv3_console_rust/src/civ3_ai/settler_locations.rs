use py2rust_service_runtime as rt;

#[derive(Clone, PartialEq)]
pub struct SettlerWeights {
    pub distance_radius: i64,
    pub distance_penalty: f64,
    pub food: f64,
    pub shields: f64,
    pub commerce: f64,
    pub hills: f64,
    pub luxury: f64,
    pub strategic: f64,
    pub water: f64,
}

/// Score sites, with this player's settler destinations supplied explicitly.
///
/// Like legacy planning, same-continent candidates are not path-tested yet.
/// Unknown surrounding tiles contribute yields; only the candidate must be known.
// Python: civ3_ai/settler_locations.py:28
pub(crate) fn settlement_scores(
    game: &crate::openciv3::game_state::GameState,
    player: &crate::openciv3::players::Player,
    start: &(i64, i64),
    reserved: &std::collections::BTreeSet<(i64, i64)>,
    excluded: &std::collections::BTreeSet<(i64, i64)>,
    weights: &SettlerWeights,
    mut workable_rank: Option<i64>,
) -> rt::Result<indexmap::IndexMap<(i64, i64), f64>> {
    let (mut world, mut rules): (
        crate::openciv3::world::WorldMap,
        crate::openciv3::rules::RuleCatalog,
    ) = ((game).world.clone(), (&(game).scenario).rules.clone());
    if (workable_rank).is_none() {
        workable_rank = Some(crate::openciv3::rules::RuleCatalog__workable_rank(&rules)?);
    }
    let mut origin: Option<crate::openciv3::world::Tile> = {
        let __star_args_1001: Vec<i64> = {
            let __tuple_value = &((*start).clone());
            vec![__tuple_value.0.clone(), __tuple_value.1.clone()]
        };
        if !(2..=2).contains(&__star_args_1001.len()) {
            return Err("wrong function argument count".into());
        }
        crate::openciv3::world::WorldMap__tile_at(
            &world,
            rt::at(&__star_args_1001, 0 as i64)?,
            rt::at(&__star_args_1001, 1 as i64)?,
        )?
    };
    if ((origin).is_none()
        || ((*(workable_rank.clone()).as_ref().ok_or("expected a value")?).clone() < 1i64))
    {
        return Err("Invalid settlement origin or workable radius"
            .to_string()
            .into());
    }
    let mut blocked: std::collections::BTreeSet<(i64, i64)> = ((*excluded).clone())
        .into_iter()
        .collect::<std::collections::BTreeSet<_>>(
    );
    let mut exclusions: Vec<(i64, i64, bool)> = {
        let mut __comprehension_result_1003: Vec<(i64, i64, bool)> = Vec::new();
        let __comprehension_source_1002 = (&(game).cities);
        for city in __comprehension_source_1002.iter() {
            __comprehension_result_1003.push(((city).x, (city).y, false));
        }
        __comprehension_result_1003
    };
    {
        let __values = {
            let mut __comprehension_result_1005: Vec<(i64, i64, bool)> = Vec::new();
            let __comprehension_source_1004 = (reserved);
            for point in __comprehension_source_1004.iter() {
                __comprehension_result_1005.push(((point).0.clone(), (point).1.clone(), true));
            }
            __comprehension_result_1005
        };
        exclusions.extend(__values);
    };
    for mut for_target_46_4 in exclusions {
        let (mut x, mut y, mut land_only): (i64, i64, bool) = for_target_46_4;
        let mut center: Option<crate::openciv3::world::Tile> =
            crate::openciv3::world::WorldMap__tile_at(&world, x, y)?;
        if (center).is_none() {
            return Err("Invalid city or reserved destination".to_string().into());
        }
        {
            blocked.insert((
                ((*(center.clone()).as_ref().ok_or("expected a value")?).clone()).x,
                ((*(center.clone()).as_ref().ok_or("expected a value")?).clone()).y,
            ));
        };
        let mut first: Vec<crate::openciv3::world::Tile> = {
            let mut __comprehension_result_1007: Vec<crate::openciv3::world::Tile> = Vec::new();
            let __comprehension_source_1006 = (crate::openciv3::world::WorldMap__neighbors(
                &world,
                (&center).as_ref().ok_or("expected a value")?,
            )?);
            for tile in __comprehension_source_1006.into_iter() {
                if (!(land_only) || !(crate::openciv3::hydrology::is_water(&tile)?)) {
                    __comprehension_result_1007.push(tile.clone());
                }
            }
            __comprehension_result_1007
        };
        for mut tile in first {
            {
                blocked.insert(((tile).x, (tile).y));
            };
            (blocked).extend({
                let mut __comprehension_result_1009: Vec<(i64, i64)> = Vec::new();
                let __comprehension_source_1008 =
                    (crate::openciv3::world::WorldMap__neighbors(&world, &tile)?);
                for other in __comprehension_source_1008.into_iter() {
                    if (!(land_only) || !(crate::openciv3::hydrology::is_water(&other)?)) {
                        __comprehension_result_1009.push(((other).x, (other).y));
                    }
                }
                __comprehension_result_1009
            });
        }
    }
    let mut memo: indexmap::IndexMap<(i64, i64), f64> =
        [].into_iter().collect::<indexmap::IndexMap<_, _>>();

    let mut scores: indexmap::IndexMap<(i64, i64), f64> =
        [].into_iter().collect::<indexmap::IndexMap<_, _>>();
    for mut tile in (&(world).tiles).iter() {
        let mut point: (i64, i64) = ((tile).x, (tile).y);
        if ({
            let __needle = point.clone();
            let __container = &((&(game).visibility)
                .get(&((player).civilization))
                .ok_or("missing dict key")?)
            .known;
            !__container.contains(&__needle)
        } || ({
            let __needle = point.clone();
            let __container = &blocked;
            __container.contains(&__needle)
        } || (((tile).continent
            != ((*(origin.clone()).as_ref().ok_or("expected a value")?).clone()).continent)
            || (!(({
                let __source = &(rules).terrains;
                let __key = (tile).overlay_terrain;
                &__source[rt::index(__source.len(), __key)?]
            })
            .allow_cities)
                || ((tile).overlays & 128i64) != 0))))
        {
            continue;
        }
        let mut score: f64 = settlement_scores__yield_score(
            memo.clone(),
            player,
            game,
            &rules,
            &world,
            weights,
            tile,
        )?;
        for mut other in crate::strategy::grid::within_rank(
            &world,
            tile,
            (*(workable_rank.clone()).as_ref().ok_or("expected a value")?).clone(),
        )? {
            let mut rank: i64 = crate::strategy::grid::rank_distance(
                &({
                    let __structural_value = &world;
                    crate::strategy::grid::DistanceMap {
                        width: (__structural_value).width,
                        height: (__structural_value).height,
                        wrap_x: (__structural_value).wrap_x,
                        wrap_y: (__structural_value).wrap_y,
                    }
                }),
                &({
                    let __structural_value = tile;
                    crate::strategy::grid::GridPoint {
                        x: (__structural_value).x,
                        y: (__structural_value).y,
                    }
                }),
                &({
                    let __structural_value = &other;
                    crate::strategy::grid::GridPoint {
                        x: (__structural_value).x,
                        y: (__structural_value).y,
                    }
                }),
            )?;
            if (rank > 0i64) {
                score = rt::finite(
                    score
                        + rt::finite(
                            settlement_scores__yield_score(
                                memo.clone(),
                                player,
                                game,
                                &rules,
                                &world,
                                weights,
                                &other,
                            )? * ((0i64) as f64).max(rt::int_true_div(
                                (((*(workable_rank.clone())
                                    .as_ref()
                                    .ok_or("expected a value")?)
                                .clone())
                                .checked_sub(rank)
                                .ok_or("integer overflow")?)
                                .checked_add(1i64)
                                .ok_or("integer overflow")?,
                                (*(workable_rank.clone()).as_ref().ok_or("expected a value")?)
                                    .clone(),
                            )?),
                        )?,
                )?;
            }
        }
        if ((tile).base_terrain == 5i64) {
            score = rt::finite(score + (weights).hills)?;
        }
        if ({
            let mut __comprehension_result_1011: Vec<bool> = Vec::new();
            let __comprehension_source_1010 =
                (crate::openciv3::world::WorldMap__neighbors(&world, tile)?);
            for other in __comprehension_source_1010.into_iter() {
                __comprehension_result_1011.push(crate::openciv3::hydrology::is_water(&other)?);
            }
            __comprehension_result_1011
        })
        .into_iter()
        .any(|__value| __value)
        {
            score = rt::finite(score + (weights).water)?;
        }
        score = rt::finite(
            score
                + rt::finite(
                    rt::int_true_div(
                        ({
                            let __source = &(rules).terrains;
                            let __key = (tile).base_terrain;
                            &__source[rt::index(__source.len(), __key)?]
                        })
                        .defense_bonus,
                        100i64,
                    )? * ((20i64) as f64),
                )?,
        )?;
        let mut before_distance: f64 = score;
        let mut separation: i64 = crate::strategy::grid::distance(
            &({
                let __structural_value = &world;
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
        )?;
        if (separation > (weights).distance_radius) {
            score = rt::finite(
                score + rt::finite((weights).distance_penalty * ((separation) as f64))?,
            )?;
        }
        if ((before_distance > ((0i64) as f64)) && (score <= ((0i64) as f64))) {
            score = ((1i64) as f64);
        }
        if (score > ((0i64) as f64)) {
            {
                let __value = score;
                let __key = point;
                scores.insert(__key, __value);
            }
        }
    }
    Ok(scores)
}

// Python: civ3_ai/settler_locations.py:100
pub(crate) fn count_open_sites(
    game: &crate::openciv3::game_state::GameState,
    scores: &indexmap::IndexMap<(i64, i64), f64>,
) -> rt::Result<i64> {
    let mut remaining: std::collections::BTreeSet<(i64, i64)> =
        (((*scores).clone()).keys().cloned().collect::<Vec<_>>())
            .into_iter()
            .collect::<std::collections::BTreeSet<_>>();
    let mut count: i64 = 0i64;
    for mut point in {
        let mut __decorated: Vec<(f64, (i64, i64))> = Vec::new();
        for __item in (((*scores).clone()).keys().cloned().collect::<Vec<_>>()).into_iter() {
            let point = __item;
            let __key = {
                (scores)
                    .get(&(point.clone()))
                    .ok_or("missing dict key")?
                    .clone()
            };
            __decorated.push((__key, point));
        }
        __decorated.sort_by(|left, right| {
            if true {
                right.0.total_cmp(&left.0)
            } else {
                left.0.total_cmp(&right.0)
            }
        });
        let mut __result = Vec::new();
        for (_, __item) in __decorated {
            __result.push(__item);
        }
        __result
    } {
        if {
            let __needle = point.clone();
            let __container = &remaining;
            !__container.contains(&__needle)
        } {
            continue;
        }
        count = (count).checked_add(1i64).ok_or("integer overflow")?;
        let mut tile: Option<crate::openciv3::world::Tile> = {
            let __star_args_1012: Vec<i64> = {
                let __tuple_value = &point;
                vec![__tuple_value.0.clone(), __tuple_value.1.clone()]
            };
            if !(2..=2).contains(&__star_args_1012.len()) {
                return Err("wrong function argument count".into());
            }
            crate::openciv3::world::WorldMap__tile_at(
                &(game).world,
                rt::at(&__star_args_1012, 0 as i64)?,
                rt::at(&__star_args_1012, 1 as i64)?,
            )?
        };
        if (tile).is_none() {
            return Err("Invalid settlement candidate".to_string().into());
        }
        {
            let __other = {
                let mut __comprehension_result_1014: Vec<(i64, i64)> = Vec::new();
                let __comprehension_source_1013 = (crate::openciv3::world::WorldMap__neighbors(
                    &(game).world,
                    (&tile).as_ref().ok_or("expected a value")?,
                )?);
                for other in __comprehension_source_1013.into_iter() {
                    __comprehension_result_1014.push(((other).x, (other).y));
                }
                __comprehension_result_1014
            };
            (remaining).retain(|__item| !(__other).contains(__item));
        };
    }
    Ok(count)
}

// Python: civ3_ai/settler_locations.py:57
pub(crate) fn settlement_scores__yield_score(
    mut memo: indexmap::IndexMap<(i64, i64), f64>,
    player: &crate::openciv3::players::Player,
    game: &crate::openciv3::game_state::GameState,
    rules: &crate::openciv3::rules::RuleCatalog,
    world: &crate::openciv3::world::WorldMap,
    weights: &SettlerWeights,
    tile: &crate::openciv3::world::Tile,
) -> rt::Result<f64> {
    let mut point: (i64, i64) = ((tile).x, (tile).y);
    if {
        let __needle = point.clone();
        let __container = &memo;
        !__container.contains_key(&__needle)
    } {
        let mut value: crate::civ::economy::Yield = {
            let __call_1015_0 = &((*tile).clone());
            let __call_1015_1 = &((*player).clone());
            let __call_1015_2 = &(Some(rt::at(
                &(&(game).scenario).civilizations,
                (player).civilization,
            )?));
            let __call_1015_3 = &((*rules).clone());
            let __call_1015_4 =
                &(Some((crate::openciv3::hydrology::river_edges(world, tile)?) != 0));
            let __call_1015_default_4 = &None;
            let __call_1015_default_5 = false;
            let __call_1015_default_6 = false;
            let __call_1015_default_7 = &(vec![]);
            crate::openciv3::yields::tile_yield(
                __call_1015_0,
                __call_1015_1,
                __call_1015_2,
                __call_1015_3,
                __call_1015_default_4,
                __call_1015_default_5,
                __call_1015_default_6,
                __call_1015_default_7,
                __call_1015_4,
            )
        }?;
        let mut score: f64 = rt::finite(
            rt::finite(
                rt::finite((((value).food) as f64) * (weights).food)?
                    + rt::finite((((value).shields) as f64) * (weights).shields)?,
            )? + rt::finite((((value).commerce) as f64) * (weights).commerce)?,
        )?;
        if ((tile).resource >= 0i64) {
            let mut resource: crate::openciv3::rules::Resource =
                rt::at(&(rules).resources, (tile).resource)?;
            if (((resource).prerequisite < 0i64) || {
                let __needle = (resource).prerequisite;
                let __container = &(player).known_technologies;
                __container.contains(&__needle)
            }) {
                if ((resource).kind == 1i64) {
                    score = rt::finite(score + (weights).luxury)?;
                } else {
                    if ((resource).kind == 2i64) {
                        score = rt::finite(score + (weights).strategic)?;
                    }
                }
            }
        }
        {
            let __value = score;
            let __key = point.clone();
            memo.insert(__key, __value);
        }
    }
    Ok((memo).get(&(point)).ok_or("missing dict key")?.clone())
}
