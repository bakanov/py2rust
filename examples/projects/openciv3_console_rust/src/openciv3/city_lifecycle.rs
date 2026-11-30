use py2rust_service_runtime as rt;

#[derive(Clone, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct CityDestruction {
    pub city_id: i64,
    pub removed_units: Vec<i64>,
    pub defeated: Vec<i64>,
    pub new_capital: Option<i64>,
}

#[derive(Clone, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct CityRaid {
    pub gold_taken: i64,
    pub removal: crate::openciv3::unit_lifecycle::RemovalResult,
    pub city_owner: i64,
    pub city_name: String,
}

// Python: openciv3/city_lifecycle.py:17
pub(crate) fn capital_score(
    game: &crate::openciv3::game_state::GameState,
    city: &crate::openciv3::cities::City,
    mut neighbor_distance: Option<i64>,
) -> rt::Result<i64> {
    let mut score: i64 = ({
        let mut __comprehension_result_1160: Vec<i64> = Vec::new();
        let __comprehension_source_1159 = (&(city).residents);
        for resident in __comprehension_source_1159.iter() {
            __comprehension_result_1160.push(
                (if ((resident).nationality == (city).owner) {
                    3i64
                } else {
                    1i64
                }),
            );
        }
        __comprehension_result_1160
    })
    .into_iter()
    .sum::<i64>();
    score = (score)
        .checked_add(
            ({
                let mut __comprehension_result_1162: Vec<bool> = Vec::new();
                let __comprehension_source_1161 = (&(game).units);
                for unit in __comprehension_source_1161.iter() {
                    __comprehension_result_1162.push(
                        (((unit).owner == (city).owner)
                            && ((((unit).x, (unit).y) == ((city).x, (city).y))
                                && ((({
                                    let __source = &(&(&(game).scenario).rules).units;
                                    let __key = (unit).prototype;
                                    &__source[rt::index(__source.len(), __key)?]
                                })
                                .attack
                                    > 0i64)
                                    || (({
                                        let __source = &(&(&(game).scenario).rules).units;
                                        let __key = (unit).prototype;
                                        &__source[rt::index(__source.len(), __key)?]
                                    })
                                    .defense
                                        > 0i64)))),
                    );
                }
                __comprehension_result_1162
            })
            .into_iter()
            .map(|value| value as i64)
            .sum::<i64>(),
        )
        .ok_or("integer overflow")?;
    let mut center: Option<crate::openciv3::world::Tile> =
        crate::openciv3::world::WorldMap__tile_at(&(game).world, (city).x, (city).y)?;
    if !((center).is_some()) {
        rt::assertion(false, &("".to_string()))?;
    }
    let mut rules: crate::openciv3::global_rules::GlobalRules =
        rt::at(&(&(&(game).scenario).rules).global_rules, 0i64)?;
    if (neighbor_distance).is_none() {
        neighbor_distance = Some((rules).capital_neighbor_distance);
    }
    for mut neighbor in (&(game).cities).iter() {
        if (((neighbor).id == (city).id) || ((neighbor).owner != (city).owner)) {
            continue;
        }
        let mut tile: Option<crate::openciv3::world::Tile> =
            crate::openciv3::world::WorldMap__tile_at(&(game).world, (neighbor).x, (neighbor).y)?;
        if !((tile).is_some()) {
            rt::assertion(false, &("".to_string()))?;
        }
        if (crate::strategy::grid::distance(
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
                let __structural_optional = &center;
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
                let __structural_optional = tile;
                {
                    let __structural_value = __structural_optional.ok_or("expected a value")?;
                    crate::strategy::grid::GridPoint {
                        x: (__structural_value).x,
                        y: (__structural_value).y,
                    }
                }
            }),
        )? <= (*(neighbor_distance.clone())
            .as_ref()
            .ok_or("expected a value")?)
        .clone())
        {
            score = (score)
                .checked_add(
                    ((1i64)
                        .checked_add(
                            ((crate::openciv3::cities::City__size(neighbor)?
                                > (rules).maximum_level1_city_size)
                                as i64),
                        )
                        .ok_or("integer overflow")?)
                    .checked_add(
                        ((crate::openciv3::cities::City__size(neighbor)?
                            > (rules).maximum_level2_city_size) as i64),
                    )
                    .ok_or("integer overflow")?,
                )
                .ok_or("integer overflow")?;
        }
    }
    Ok(score)
}

// Python: openciv3/city_lifecycle.py:37
pub(crate) fn relocate_capital(
    game: &crate::openciv3::game_state::GameState,
    mut owner: i64,
    neighbor_distance: &Option<i64>,
) -> rt::Result<Option<crate::openciv3::cities::City>> {
    let mut cities: Vec<crate::openciv3::cities::City> = {
        let mut __comprehension_result_1164: Vec<crate::openciv3::cities::City> = Vec::new();
        let __comprehension_source_1163 = (&(game).cities);
        for city in __comprehension_source_1163.iter() {
            if ((city).owner == owner) {
                __comprehension_result_1164.push((*city).clone());
            }
        }
        __comprehension_result_1164
    };
    if (!(((cities).len() as i64) != 0i64)
        || ({
            let mut __comprehension_result_1166: Vec<bool> = Vec::new();
            let __comprehension_source_1165 = (&cities);
            for city in __comprehension_source_1165.iter() {
                __comprehension_result_1166.push((city).capital);
            }
            __comprehension_result_1166
        })
        .into_iter()
        .any(|__value| __value))
    {
        return Ok(None);
    }
    let mut selected: crate::openciv3::cities::City = {
        let __values = &cities;
        let mut __items = __values.iter();
        let mut __best = __items.next().ok_or("max() arg is an empty sequence")?;
        let mut __best_key = {
            let city = (*__best).clone();
            {
                let __call_1167_0 = game;
                let __call_1167_1 = &city;
                let __call_1167_2 = (*neighbor_distance).clone();
                capital_score(__call_1167_0, __call_1167_1, __call_1167_2)
            }?
        };
        for __candidate in __items {
            let __key = {
                let city = (*__candidate).clone();
                {
                    let __call_1167_0 = game;
                    let __call_1167_1 = &city;
                    let __call_1167_2 = (*neighbor_distance).clone();
                    capital_score(__call_1167_0, __call_1167_1, __call_1167_2)
                }?
            };
            if __key > __best_key {
                __best = __candidate;
                __best_key = __key;
            }
        }
        (*__best).clone()
    };
    selected.capital = true;
    let mut palace: Option<i64> = {
        let __find_source_1168 = ((&(&(game).scenario).rules).buildings.clone())
            .into_iter()
            .enumerate()
            .map(|(__index, __value)| (__index as i64 + 0i64, __value))
            .collect::<Vec<_>>();
        let mut __find_result_1168: Option<i64> = None;
        for (index, building) in __find_source_1168.into_iter() {
            if (((building).effects & 1i64) != 0i64) {
                __find_result_1168 = Some(index);
                break;
            }
        }
        __find_result_1168
    };
    if ((palace).is_some()
        && !(({
            let mut __comprehension_result_1170: Vec<bool> = Vec::new();
            let __comprehension_source_1169 = (&(selected).buildings);
            for item in __comprehension_source_1169.iter() {
                __comprehension_result_1170.push((Some((item).building) == palace.clone()));
            }
            __comprehension_result_1170
        })
        .into_iter()
        .any(|__value| __value)))
    {
        ((selected).buildings).push(crate::openciv3::cities::CityBuilding {
            building: (*(palace).as_ref().ok_or("expected a value")?).clone(),
            built_by: owner,
            year: (game).year,
            total_culture: 0i64,
        });
    }
    Ok(Some(selected))
}

// Python: openciv3/city_lifecycle.py:58
pub(crate) fn raze_cities(
    mut game: crate::openciv3::game_state::GameState,
    cities: &[crate::openciv3::cities::City],
) -> rt::Result<()> {
    if !(((cities).len() as i64) != 0i64) {
        return Ok(());
    }
    game.next_city_id = ((game).next_city_id).max(
        ({
            let __values = &({
                let mut __comprehension_result_1172: Vec<i64> = Vec::new();
                let __comprehension_source_1171 = (&(game).cities);
                for other in __comprehension_source_1171.iter() {
                    __comprehension_result_1172.push((other).id);
                }
                __comprehension_result_1172
            });
            let mut __items = __values.iter();
            let mut __best = __items.next().ok_or("max() arg is an empty sequence")?;
            for __candidate in __items {
                if __candidate > __best {
                    __best = __candidate;
                }
            }
            (*__best).clone()
        })
        .checked_add(1i64)
        .ok_or("integer overflow")?,
    );
    let mut coordinates: std::collections::BTreeSet<(i64, i64)> = {
        let mut __comprehension_result_1174: std::collections::BTreeSet<(i64, i64)> =
            std::collections::BTreeSet::new();
        let __comprehension_source_1173 = (cities);
        for city in __comprehension_source_1173.iter() {
            __comprehension_result_1174.insert(((city).x, (city).y));
        }
        __comprehension_result_1174
    };
    for mut city in (cities).iter().cloned() {
        ((city).residents).clear();
    }
    let mut removed_ids: std::collections::BTreeSet<i64> = {
        let mut __comprehension_result_1176: std::collections::BTreeSet<i64> =
            std::collections::BTreeSet::new();
        let __comprehension_source_1175 = (cities);
        for city in __comprehension_source_1175.iter() {
            __comprehension_result_1176.insert((city).id);
        }
        __comprehension_result_1176
    };
    ((game).cities.clone()).clear();
    ((game).cities.clone()).extend({
        let mut __comprehension_result_1178: Vec<crate::openciv3::cities::City> = Vec::new();
        let __comprehension_source_1177 = (&(game).cities);
        for city in __comprehension_source_1177.iter() {
            if {
                let __needle = (city).id;
                let __container = &removed_ids;
                !__container.contains(&__needle)
            } {
                __comprehension_result_1178.push((*city).clone());
            }
        }
        __comprehension_result_1178
    });
    game.world = {
        let mut __replacement = ((game).world.clone()).clone();
        __replacement.tiles = ({
            let mut __comprehension_result_1180: Vec<crate::openciv3::world::Tile> = Vec::new();
            let __comprehension_source_1179 = ((&(game).world).tiles.clone());
            for tile in __comprehension_source_1179.into_iter() {
                __comprehension_result_1180.push(
                    (if {
                        let __needle = ((tile).x, (tile).y);
                        let __container = &coordinates;
                        __container.contains(&__needle)
                    } {
                        {
                            let mut __replacement = (tile.clone()).clone();
                            __replacement.overlay_terrain = (tile).base_terrain;
                            __replacement.overlays = 0i64;
                            __replacement.ruin = 1i64;
                            __replacement.installation_owner = None;
                            __replacement
                        }
                    } else {
                        tile.clone()
                    }),
                );
            }
            __comprehension_result_1180
        })
        .iter()
        .cloned()
        .collect::<Vec<_>>();
        __replacement
    };
    game.scenario.world = Some((game).world.clone());
    crate::openciv3::city_culture::refresh_ownership(&game)?;
    Ok(())
}

/// Destroy the city and garrison, clearing space progress on enemy conquest of a capital.
// Python: openciv3/city_lifecycle.py:74
pub(crate) fn destroy_city(
    game: &crate::openciv3::game_state::GameState,
    city: &crate::openciv3::cities::City,
    mut conquered: bool,
) -> rt::Result<CityDestruction> {
    if !(({
        let mut __comprehension_result_1182: Vec<bool> = Vec::new();
        let __comprehension_source_1181 = (&(game).cities);
        for other in __comprehension_source_1181.iter() {
            __comprehension_result_1182.push(((other).id == (city).id));
        }
        __comprehension_result_1182
    })
    .into_iter()
    .any(|__value| __value))
    {
        return Err("City is not in this game".to_string().into());
    }
    let mut player: crate::openciv3::players::Player = rt::at(&(game).players, (city).owner)?;
    let mut eliminate: bool = false;
    if (conquered
        && (!(crate::openciv3::players::Player__barbarian(&player)?)
            && ((&(&(game).scenario).options).victory_flags & rt::int_lshift(1i64, 10i64)?) != 0))
    {
        player.cities_lost = ((player).cities_lost)
            .checked_add(1i64)
            .ok_or("integer overflow")?;
        eliminate = ((player).cities_lost
            >= crate::openciv3::scenario_model::ScenarioDefinition__city_elimination_limit(
                &(game).scenario,
            )?);
    }
    let mut lost: Vec<crate::openciv3::cities::City> = (if eliminate {
        {
            let mut __comprehension_result_1184: Vec<crate::openciv3::cities::City> = Vec::new();
            let __comprehension_source_1183 = (&(game).cities);
            for other in __comprehension_source_1183.iter() {
                if ((other).owner == (city).owner) {
                    __comprehension_result_1184.push((*other).clone());
                }
            }
            __comprehension_result_1184
        }
    } else {
        vec![(*city).clone()]
    });
    let mut coordinates: std::collections::BTreeSet<(i64, i64)> = {
        let mut __comprehension_result_1186: std::collections::BTreeSet<(i64, i64)> =
            std::collections::BTreeSet::new();
        let __comprehension_source_1185 = (&lost);
        for other in __comprehension_source_1185.iter() {
            __comprehension_result_1186.insert(((other).x, (other).y));
        }
        __comprehension_result_1186
    };
    raze_cities((*game).clone(), &lost)?;
    let mut garrison: crate::openciv3::unit_lifecycle::RemovalResult =
        crate::openciv3::unit_lifecycle::remove_units(
            (*game).clone(),
            &({
                let mut __comprehension_result_1188: Vec<crate::openciv3::units::Unit> = Vec::new();
                let __comprehension_source_1187 = (&(game).units);
                for unit in __comprehension_source_1187.iter() {
                    if (((unit).owner == (city).owner) && {
                        let __needle = ((unit).x, (unit).y);
                        let __container = &coordinates;
                        __container.contains(&__needle)
                    }) {
                        __comprehension_result_1188.push((*unit).clone());
                    }
                }
                __comprehension_result_1188
            }),
        )?;
    let mut result: crate::openciv3::unit_lifecycle::RemovalResult = {
        let __call_1189_0 = (*game).clone();
        let __call_1189_1 = (city).owner;
        let __call_1189_2 = eliminate;
        crate::openciv3::unit_lifecycle::eliminate_if_needed(
            __call_1189_0,
            __call_1189_1,
            __call_1189_2,
        )
    }?;
    let mut capital: Option<crate::openciv3::cities::City> =
        relocate_capital(game, (city).owner, &None)?;
    let mut remaining: Vec<crate::openciv3::cities::City> = {
        let mut __comprehension_result_1191: Vec<crate::openciv3::cities::City> = Vec::new();
        let __comprehension_source_1190 = (&(game).cities);
        for other in __comprehension_source_1190.iter() {
            if ((other).owner == (city).owner) {
                __comprehension_result_1191.push((*other).clone());
            }
        }
        __comprehension_result_1191
    };
    let mut buildings: Vec<crate::openciv3::building_rules::Building> =
        (&(&(game).scenario).rules).buildings.clone();
    let mut launched: bool = ((&(game).winner).is_some()
        && ((((*((game).winner.clone()).as_ref().ok_or("expected a value")?).clone()).owner
            == (city).owner)
            && ((*(((*((game).winner.clone()).as_ref().ok_or("expected a value")?).clone())
                .kind
                .clone())
            .as_ref()
            .ok_or("expected a value")?)
            .clone())
                == (crate::openciv3::victory::VictoryKind::SPACE_RACE)));
    if (conquered && ((city).capital && !(launched))) {
        for mut other in remaining {
            ((other).buildings.clone()).clear();
            ((other).buildings.clone()).extend({
                let mut __comprehension_result_1193: Vec<crate::openciv3::cities::CityBuilding> =
                    Vec::new();
                let __comprehension_source_1192 = (&(other).buildings);
                for item in __comprehension_source_1192.iter() {
                    if (({
                        let __source = &buildings;
                        let __key = (item).building;
                        &__source[rt::index(__source.len(), __key)?]
                    })
                    .spaceship_part
                        < 0i64)
                    {
                        __comprehension_result_1193.push((*item).clone());
                    }
                }
                __comprehension_result_1193
            });
        }
    } else {
        let mut launch_site: Option<crate::openciv3::cities::City> = (if (capital).is_some() {
            capital.clone()
        } else {
            {
                let __find_source_1194 = &remaining;
                let mut __find_result_1194: Option<crate::openciv3::cities::City> = None;
                for other in __find_source_1194.iter() {
                    if (other).capital {
                        __find_result_1194 = Some((*other).clone());
                        break;
                    }
                }
                __find_result_1194
            }
        });
        if (launch_site).is_some() {
            (((*(launch_site).as_ref().ok_or("expected a value")?).clone())
                .buildings
                .clone())
            .extend({
                let mut __comprehension_result_1196: Vec<crate::openciv3::cities::CityBuilding> =
                    Vec::new();
                let __comprehension_source_1195 = (&(city).buildings);
                for item in __comprehension_source_1195.iter() {
                    if (({
                        let __source = &buildings;
                        let __key = (item).building;
                        &__source[rt::index(__source.len(), __key)?]
                    })
                    .spaceship_part
                        >= 0i64)
                    {
                        __comprehension_result_1196.push((*item).clone());
                    }
                }
                __comprehension_result_1196
            });
        }
    }
    Ok(CityDestruction {
        city_id: (city).id,
        removed_units: {
            let mut __left: Vec<i64> = (garrison).removed.clone();
            let __right: Vec<i64> = (result).removed.clone();
            __left.extend(__right);
            __left
        },
        defeated: ({
            let mut __seen = std::collections::BTreeSet::new();
            let mut __result: Vec<i64> = Vec::new();
            for __item in ({
                let mut __left: Vec<i64> = (garrison).defeated.clone();
                let __right: Vec<i64> = (result).defeated.clone();
                __left.extend(__right);
                __left
            })
            .into_iter()
            {
                if __seen.insert(__item.clone()) {
                    __result.push(__item);
                }
            }
            __result
        })
        .iter()
        .cloned()
        .collect::<Vec<_>>(),
        new_capital: (if (capital).is_none() {
            None
        } else {
            Some(((*(capital.clone()).as_ref().ok_or("expected a value")?).clone()).id)
        }),
    })
}

/// Apply the former Lua raid reward once a barbarian has entered the city.
// Python: openciv3/city_lifecycle.py:115
pub(crate) fn ransack_city(
    game: &crate::openciv3::game_state::GameState,
    barbarian: &crate::openciv3::units::Unit,
    city: &crate::openciv3::cities::City,
) -> rt::Result<CityRaid> {
    if (((barbarian).owner != 0i64)
        || (((city).owner == 0i64) || (((barbarian).x, (barbarian).y) != ((city).x, (city).y))))
    {
        return Err("Raid requires a barbarian inside a foreign city"
            .to_string()
            .into());
    }
    if (!(({
        let mut __comprehension_result_1198: Vec<bool> = Vec::new();
        let __comprehension_source_1197 = (&(game).cities);
        for other in __comprehension_source_1197.iter() {
            __comprehension_result_1198.push(((other).id == (city).id));
        }
        __comprehension_result_1198
    })
    .into_iter()
    .any(|__value| __value))
        || !(({
            let mut __comprehension_result_1200: Vec<bool> = Vec::new();
            let __comprehension_source_1199 = (&(game).units);
            for other in __comprehension_source_1199.iter() {
                __comprehension_result_1200.push(((other).id == (barbarian).id));
            }
            __comprehension_result_1200
        })
        .into_iter()
        .any(|__value| __value)))
    {
        return Err("Raid participants are not in this game".to_string().into());
    }
    let mut player: crate::openciv3::players::Player = rt::at(&(game).players, (city).owner)?;
    let mut gold: i64 = (0i64).max(rt::int_floor_div((player).gold, 4i64)?);
    let mut removal: crate::openciv3::unit_lifecycle::RemovalResult =
        crate::openciv3::unit_lifecycle::remove_unit(game, barbarian)?;
    player.gold = ((player).gold)
        .checked_sub(gold)
        .ok_or("integer overflow")?;
    Ok(CityRaid {
        gold_taken: gold,
        removal: removal,
        city_owner: (city).owner,
        city_name: (city).name.clone(),
    })
}
