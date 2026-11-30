use py2rust_service_runtime as rt;

#[derive(Clone, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct Resident {
    pub citizen_type: i64,
    pub nationality: i64,
    pub city: i64,
    pub tile_worked: Option<(i64, i64)>,
    pub mood: i64,
}

#[derive(Clone, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct CityBuilding {
    pub building: i64,
    pub built_by: i64,
    pub year: i64,
    pub total_culture: i64,
}

#[derive(Clone, PartialEq)]
pub struct City {
    pub id: i64,
    pub owner: i64,
    pub name: String,
    pub x: i64,
    pub y: i64,
    pub capital: bool,
    pub walls: bool,
    pub level: i64,
    pub border_level: i64,
    pub auto_name: bool,
    pub producing_unit: Option<i64>,
    pub residents: Vec<Resident>,
    pub buildings: Vec<CityBuilding>,
    pub culture: indexmap::IndexMap<i64, i64>,
    pub food_stored: i64,
    pub shields_stored: i64,
    pub pop_rush_unhappiness_turns: i64,
    pub disorder: bool,
    pub producing_inflow: Option<crate::openciv3::inflows::Inflow>,
    pub producing_building: Option<i64>,
}

// Python: openciv3/cities.py:57
pub(crate) fn City__select_unit(mut self_: City, mut unit: i64) -> rt::Result<City> {
    self_.producing_unit = Some(unit);
    self_.producing_building = None;
    self_.producing_inflow = None;
    Ok(self_)
}

// Python: openciv3/cities.py:63
pub(crate) fn City__select_building(mut self_: City, mut building: i64) -> rt::Result<City> {
    self_.producing_unit = None;
    self_.producing_building = Some(building);
    self_.producing_inflow = None;
    Ok(self_)
}

// Python: openciv3/cities.py:69
pub(crate) fn City__select_inflow(
    mut self_: City,
    inflow: &Option<crate::openciv3::inflows::Inflow>,
) -> rt::Result<City> {
    self_.producing_unit = None;
    self_.producing_building = None;
    self_.producing_inflow = (*inflow).clone();
    Ok(self_)
}

// Python: openciv3/cities.py:75
pub(crate) fn City__validate_production(
    self_: &City,
    mut unit_count: i64,
    mut building_count: i64,
) -> rt::Result<()> {
    if (((&(self_).producing_unit).is_some() && (&(self_).producing_building).is_some())
        || (((&(self_).producing_unit).is_some() && (&(self_).producing_inflow).is_some())
            || ((&(self_).producing_building).is_some() && (&(self_).producing_inflow).is_some())))
    {
        return Err("City cannot produce multiple targets simultaneously"
            .to_string()
            .into());
    }
    if ((&(self_).producing_unit).is_some()
        && !({
            let __compare_0 = 0i64;
            let __compare_1 = (self_).producing_unit.clone();
            if (__compare_0 <= (*(__compare_1).as_ref().ok_or("expected a value")?).clone()) {
                let __compare_2 = unit_count;
                ((*(__compare_1).as_ref().ok_or("expected a value")?).clone() < __compare_2)
            } else {
                false
            }
        }))
    {
        return Err("Invalid production unit index".to_string().into());
    }
    if ((&(self_).producing_building).is_some()
        && !({
            let __compare_0 = 0i64;
            let __compare_1 = (self_).producing_building.clone();
            if (__compare_0 <= (*(__compare_1).as_ref().ok_or("expected a value")?).clone()) {
                let __compare_2 = building_count;
                ((*(__compare_1).as_ref().ok_or("expected a value")?).clone() < __compare_2)
            } else {
                false
            }
        }))
    {
        return Err("Invalid production building index".to_string().into());
    }
    Ok(())
}

// Python: openciv3/cities.py:86
pub(crate) fn City__size(self_: &City) -> rt::Result<i64> {
    Ok(((&(self_).residents).len() as i64))
}

// Python: openciv3/cities.py:90
pub(crate) fn initialize_cities(
    definition: &crate::openciv3::scenario_model::ScenarioDefinition,
) -> rt::Result<Vec<City>> {
    let mut world: Option<crate::openciv3::world::WorldMap> = (definition).world.clone();
    if (world).is_none() {
        return Err("Generate a map before initializing cities"
            .to_string()
            .into());
    }
    if !(((((*(world.clone()).as_ref().ok_or("expected a value")?).clone())
        .cities
        .clone())
    .len() as i64)
        != 0i64)
    {
        return Ok(vec![]);
    }
    let mut rules: crate::openciv3::rules::RuleCatalog = (definition).rules.clone();
    if (((&(rules).global_rules).len() as i64) != 1i64) {
        return Err("City initialization needs one global rules record"
            .to_string()
            .into());
    }
    let mut default_citizen: Option<i64> = {
        let __find_source_115 = ((rules).citizens.clone())
            .into_iter()
            .enumerate()
            .map(|(__index, __value)| (__index as i64 + 0i64, __value))
            .collect::<Vec<_>>();
        let mut __find_result_115: Option<i64> = None;
        for (i, citizen) in __find_source_115.into_iter() {
            if (citizen).default_citizen {
                __find_result_115 = Some(i);
                break;
            }
        }
        __find_result_115
    };
    if (default_citizen).is_none() {
        return Err("City initialization needs a default citizen type"
            .to_string()
            .into());
    }
    let mut production: i64 = ({
        let __source = &(rules).global_rules;
        let __key = 0i64;
        &__source[rt::index(__source.len(), __key)?]
    })
    .start_unit_type2;
    if (production >= ((&(rules).units).len() as i64)) {
        return Err({
            let __separator = &(String::new());
            (&(vec![
                "Invalid initial city production unit: ".to_string(),
                (production).to_string(),
            ]))
                .join(__separator)
        }
        .into());
    }
    let mut cities: Vec<City> = vec![];
    let mut occupied: std::collections::BTreeSet<(i64, i64)> = std::collections::BTreeSet::new();
    for mut for_target_107_4 in (((*(world.clone()).as_ref().ok_or("expected a value")?).clone())
        .cities
        .clone())
    .into_iter()
    .enumerate()
    .map(|(__index, __value)| (__index as i64 + 0i64, __value))
    .collect::<Vec<_>>()
    {
        let (mut index, mut placed): (i64, crate::openciv3::world::PlacedCity) = for_target_107_4;
        let mut owner: Option<i64> = crate::openciv3::world::resolve_owner(
            (placed).owner_kind,
            (placed).owner,
            &(definition).assigned_civilizations,
            ((&(definition).civilizations).len() as i64),
        )?;
        if (owner).is_none() {
            return Err({
                let __separator = &(String::new());
                (&(vec![
                    "CITY[".to_string(),
                    (index).to_string(),
                    "] has no owner".to_string(),
                ]))
                    .join(__separator)
            }
            .into());
        }
        let mut tile: Option<crate::openciv3::world::Tile> =
            crate::openciv3::world::WorldMap__tile_at(
                (&world).as_ref().ok_or("expected a value")?,
                (placed).x,
                (placed).y,
            )?;
        if (tile).is_none() {
            return Err({
                let __separator = &(String::new());
                (&(vec![
                    "CITY[".to_string(),
                    (index).to_string(),
                    "] is outside the map".to_string(),
                ]))
                    .join(__separator)
            }
            .into());
        }
        if {
            let __needle = (
                ((*(tile.clone()).as_ref().ok_or("expected a value")?).clone()).x,
                ((*(tile.clone()).as_ref().ok_or("expected a value")?).clone()).y,
            );
            let __container = &occupied;
            __container.contains(&__needle)
        } {
            return Err({
                let __separator = &(String::new());
                (&(vec![
                    "CITY[".to_string(),
                    (index).to_string(),
                    "] overlaps another city".to_string(),
                ]))
                    .join(__separator)
            }
            .into());
        }
        {
            occupied.insert((
                ((*(tile.clone()).as_ref().ok_or("expected a value")?).clone()).x,
                ((*(tile.clone()).as_ref().ok_or("expected a value")?).clone()).y,
            ));
        };
        if ((placed).size < 0i64) {
            return Err({
                let __separator = &(String::new());
                (&(vec![
                    "CITY[".to_string(),
                    (index).to_string(),
                    "] has negative population".to_string(),
                ]))
                    .join(__separator)
            }
            .into());
        }
        if ({
            let mut __comprehension_result_117: Vec<bool> = Vec::new();
            let __comprehension_source_116 = (&(placed).buildings);
            for building in __comprehension_source_116.iter().copied() {
                __comprehension_result_117.push(
                    !({
                        let __compare_0 = 0i64;
                        let __compare_1 = building;
                        if (__compare_0 <= __compare_1) {
                            let __compare_2 = ((&(rules).buildings).len() as i64);
                            (__compare_1 < __compare_2)
                        } else {
                            false
                        }
                    }),
                );
            }
            __comprehension_result_117
        })
        .into_iter()
        .any(|__value| __value)
        {
            return Err({
                let __separator = &(String::new());
                (&(vec![
                    "CITY[".to_string(),
                    (index).to_string(),
                    "] has an invalid building".to_string(),
                ]))
                    .join(__separator)
            }
            .into());
        }
        let mut city: City = City {
            id: index,
            owner: (*(owner.clone()).as_ref().ok_or("expected a value")?).clone(),
            name: (placed).name.clone(),
            x: ((*(tile.clone()).as_ref().ok_or("expected a value")?).clone()).x,
            y: ((*(tile.clone()).as_ref().ok_or("expected a value")?).clone()).y,
            capital: (placed).palace,
            walls: (placed).walls,
            level: (placed).level,
            border_level: (placed).border_level,
            auto_name: (placed).auto_name,
            producing_unit: (if (production >= 0i64) {
                Some(production)
            } else {
                None
            }),
            residents: {
                let mut __comprehension_result_119: Vec<Resident> = Vec::new();
                let __comprehension_source_118 = ((0i64..(placed).size).collect::<Vec<i64>>());
                for _ in __comprehension_source_118.into_iter() {
                    __comprehension_result_119.push(Resident {
                        citizen_type: (*(default_citizen.clone())
                            .as_ref()
                            .ok_or("expected a value")?)
                        .clone(),
                        nationality: (*(owner.clone()).as_ref().ok_or("expected a value")?).clone(),
                        city: index,
                        tile_worked: None,
                        mood: 0i64,
                    });
                }
                __comprehension_result_119
            },
            buildings: {
                let mut __comprehension_result_121: Vec<CityBuilding> = Vec::new();
                let __comprehension_source_120 = (&(placed).buildings);
                for building in __comprehension_source_120.iter().copied() {
                    __comprehension_result_121.push(CityBuilding {
                        building: building,
                        built_by: (*(owner.clone()).as_ref().ok_or("expected a value")?).clone(),
                        year: 0i64,
                        total_culture: 0i64,
                    });
                }
                __comprehension_result_121
            },
            culture: [(
                (*(owner.clone()).as_ref().ok_or("expected a value")?).clone(),
                (placed).culture,
            )]
            .into_iter()
            .collect::<indexmap::IndexMap<_, _>>(),
            food_stored: 0i64,
            shields_stored: 0i64,
            pop_rush_unhappiness_turns: 0i64,
            disorder: false,
            producing_inflow: None,
            producing_building: None,
        };
        {
            cities.push(city);
        };
    }
    Ok(cities)
}

// Python: openciv3/cities.py:134
pub(crate) fn built_great_wonders(
    cities: &[City],
    definition: &crate::openciv3::scenario_model::ScenarioDefinition,
) -> rt::Result<std::collections::BTreeSet<i64>> {
    Ok({
        let mut __comprehension_result_124: std::collections::BTreeSet<i64> =
            std::collections::BTreeSet::new();
        let __comprehension_source_122 = (cities);
        for city in __comprehension_source_122.iter() {
            let __comprehension_source_123 = (&(city).buildings);
            for constructed in __comprehension_source_123.iter() {
                if ((({
                    let __source = &(&(definition).rules).buildings;
                    let __key = (constructed).building;
                    &__source[rt::index(__source.len(), __key)?]
                })
                .effects
                    & 268435456i64)
                    != 0i64)
                {
                    __comprehension_result_124.insert((constructed).building);
                }
            }
        }
        __comprehension_result_124
    })
}
