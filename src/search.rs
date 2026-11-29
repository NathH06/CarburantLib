use crate::{data::{get_json_data, Station}, error::SearchError};
use serde_json::Value;

fn search_by(search_type: &str, search_data: &str) -> Result<Vec<Station>, SearchError> {
    let stations = get_json_data()?;

    Ok(stations.into_iter().filter(|station| {
        let value = match search_type {
            "ville" => station.ville.as_deref(),
            "adresse" => station.adresse.as_deref(),
            "cp" => station.cp.as_deref(),
            _ => None,
        };

        value.is_some_and(|value| search_data == "*" || value == search_data)
    }).collect())
}

pub fn get_city_list() -> Result<Vec<Value>, SearchError> {
    let mut res: Vec<Value> = search_by("ville", "*")?
    .into_iter()
    .filter_map(|station| station.ville.map(Value::String))
    .collect();

    res.sort_by_cached_key(|v| v.to_string());
    res.dedup();
    Ok(res)
}

pub fn search_by_city(city: &str) -> Result<Vec<Station>, SearchError> {
    search_by("ville", city)
}

pub fn search_by_adresse(adresse: &str) -> Result<Vec<Station>, SearchError> {
    search_by("adresse", adresse)
}

pub fn search_by_postal_code(cp: &str) -> Result<Vec<Station>, SearchError> {
    search_by("cp", cp)
}