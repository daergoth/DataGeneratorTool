use chrono::Utc;
use sha2::Digest;
use fake::{rand, Fake, Rng, rand::rngs::StdRng, rand::SeedableRng};
use std::fs;
use serde_json::{Map, Value};

use polars::prelude::*;
use rayon::prelude::*;

use chrono::{NaiveDateTime};
use fake::faker::address::raw::*;
use fake::faker::company::raw::*;
use fake::faker::internet::raw::*;
use fake::faker::name::raw::*;
use fake::faker::phone_number::raw::*;
use fake::faker::chrono::raw::*;
use fake::faker::boolean::raw::*;
use fake::faker::lorem::raw::Words;
use fake::faker::number::raw::*;
use fake::locales::*;
use fake::rand::seq::SliceRandom;
use sha2::Sha256;
use uuid::Uuid;
use crate::locales::hu::{HungarianCityName, HU};

pub fn load_json(json_file: &str) -> Result<Value, Box<dyn std::error::Error>> {
    let json_str = fs::read_to_string(json_file)?;
    let json: Value = serde_json::from_str(&json_str)?;
    Ok(json)
}

pub fn generate_from_json(
    json_file: &str,
    no_rows: usize,
) -> Result<DataFrame, Box<dyn std::error::Error>> {
    let json = load_json(json_file)?;

    let main_seed = json.get("main_seed")
        .and_then(|v| v.as_u64())
        .unwrap_or(rand::random::<u64>());

    println!("Using seed: {}", main_seed);

    let mut columns = Vec::new();

    if let Some(columns_def) = json.get("columns").and_then(|c| c.as_array()) {
        for col_def in columns_def {
            let col_name = col_def
                .get("name")
                .and_then(|n| n.as_str())
                .unwrap_or_default();
            let col_type = col_def
                .get("type")
                .and_then(|t| t.as_str())
                .unwrap_or_default();
            let col_args: Map<String, Value> = col_def
                .as_object()
                .cloned()
                .unwrap_or_default()
                .iter()
                .filter(|&(key, _)| key != "name" && key != "type")
                .map(|(key, value)| (key.clone(), value.clone()))
                .collect();

            let series_en = create_series_from_type(col_type, col_args, col_name, no_rows, HU, main_seed);
            columns.push(Column::Series(series_en));
        }
    }
    Ok(DataFrame::new(columns)?)
}

fn create_series_from_type<L>(type_name: &str, type_args: Map<String, Value>, col_name: &str, no_rows: usize, locale: L, main_seed: u64) -> Series
    where
        L: Data + Sync + Send + Copy,
{
    println!("Generating column: {}", col_name);

    let seed = type_args.get("seed")
        .and_then(|v| v.as_u64())
        .unwrap_or(main_seed);

    match type_name {
        "Hash" => {
            let salt_default = main_seed.to_string();
            let salt = type_args.get("salt")
                .and_then(|v| v.as_str())
                .unwrap_or(&*salt_default);

            let format = type_args.get("format")
                .and_then(|v| v.as_str())
                .unwrap_or("{col_name}{row_num}{salt}");

            let input_str = format.replace("{col_name}", col_name)
                .replace("{salt}", salt);

            let data = (0..no_rows)
                .into_par_iter()
                .map(|row_num| {
                    let mut hasher = Sha256::new();
                    hasher.update(input_str.replace("{row_num}", &(row_num + 1).to_string()));
                    format!("{:x}", hasher.finalize())
                })
                .collect::<Vec<String>>();
            Series::new(col_name.into(), data)
        }
        "Uuid" => {
            let data = (0..no_rows)
                .into_par_iter()
                .map(|row_num| {
                    let mut rng = StdRng::seed_from_u64(seed + row_num as u64);
                    Uuid::from_u128(rng.gen()).to_string()
                })
                .collect::<Vec<String>>();
            Series::new(col_name.into(), data)
        }
        "RowNumber" => {
            let data = (0..no_rows).map(|i| (i + 1).to_string()).collect::<Vec<String>>();
            Series::new(col_name.into(), data)
        }
        "Number" => {
            let min = type_args.get("min")
                .and_then(|v| v.as_u64())
                .unwrap_or(0);
            let max = type_args.get("max")
                .and_then(|v| v.as_u64())
                .unwrap_or(1000);
            let seed = type_args.get("seed")
                .and_then(|v| v.as_u64())
                .unwrap_or(main_seed);
            let data = (0..no_rows)
                .into_par_iter()
                .map(|row_num| {
                    let mut rng = StdRng::seed_from_u64(seed + row_num as u64);
                    (min..max).fake_with_rng::<u64, StdRng>(&mut rng).to_string()
                })
                .collect::<Vec<String>>();
            Series::new(col_name.into(), data)
        }
        "FirstName" => {
            let data: Vec<String> = (0..no_rows)
                .into_par_iter()
                .map(|row_num| {
                    let mut rng = StdRng::seed_from_u64(seed + row_num as u64);
                    FirstName(locale).fake_with_rng(&mut rng)
                })
                .collect();
            Series::new(col_name.into(), data)
        }
        "LastName" => {
            let data: Vec<String> = (0..no_rows)
                .into_par_iter()
                .map(|row_num| {
                    let mut rng = StdRng::seed_from_u64(seed + row_num as u64);
                    LastName(locale).fake_with_rng(&mut rng)
                })
                .collect();
            Series::new(col_name.into(), data)
        }
        "FullName" => {
            let data: Vec<String> = (0..no_rows)
                .into_par_iter()
                .map(|row_num| {
                    let mut rng = StdRng::seed_from_u64(seed + row_num as u64);
                    Name(locale).fake_with_rng(&mut rng)
                })
                .collect();
            Series::new(col_name.into(), data)
        }
        "Address" => {
            let data: Vec<String> = (0..no_rows)
                .into_par_iter()
                .map(|row_num| {
                    let mut rng = StdRng::seed_from_u64(seed + row_num as u64);
                    format!("{}, {}.", StreetName(locale).fake_with_rng::<String, StdRng>(&mut rng), BuildingNumber(locale).fake_with_rng::<String, StdRng>(&mut rng))
                })
                .collect();
            Series::new(col_name.into(), data)
        }
        "City" => {
            let data: Vec<String> = (0..no_rows)
                .into_par_iter()
                .map(|row_num| {
                    let mut rng = StdRng::seed_from_u64(seed + row_num as u64);
                    HungarianCityName(CityName(HU)).fake_with_rng(&mut rng)
                })
                .collect();
            Series::new(col_name.into(), data)
        }
        "State" => {
            let data: Vec<String> = (0..no_rows)
                .into_par_iter()
                .map(|row_num| {
                    let mut rng = StdRng::seed_from_u64(seed + row_num as u64);
                    StateName(locale).fake_with_rng(&mut rng)
                })
                .collect();
            Series::new(col_name.into(), data)
        }
        "Zip"  => {
            let data: Vec<String> = (0..no_rows)
                .into_par_iter()
                .map(|row_num| {
                    let mut rng = StdRng::seed_from_u64(seed + row_num as u64);
                    ZipCode(locale).fake_with_rng(&mut rng)
                })
                .collect();
            Series::new(col_name.into(), data)
        }
        "FreeEmail" => {
            let data: Vec<String> = (0..no_rows)
                .into_par_iter()
                .map(|row_num| {
                    let mut rng = StdRng::seed_from_u64(seed + row_num as u64);
                    FreeEmail(locale).fake_with_rng(&mut rng)
                })
                .collect();
            Series::new(col_name.into(), data)
        }
        "CompanyName" => {
            let data: Vec<String> = (0..no_rows)
                .into_par_iter()
                .map(|row_num| {
                    let mut rng = StdRng::seed_from_u64(seed + row_num as u64);
                    CompanyName(locale).fake_with_rng(&mut rng)
                })
                .collect();
            Series::new(col_name.into(), data)
        }
        "PhoneNumber" => {
            let data: Vec<String> = (0..no_rows)
                .into_par_iter()
                .map(|row_num| {
                    let mut rng = StdRng::seed_from_u64(seed + row_num as u64);
                    PhoneNumber(locale).fake_with_rng(&mut rng)
                })
                .collect();
            Series::new(col_name.into(), data)
        }
        "StreetName" => {
            let data: Vec<String> = (0..no_rows)
                .into_par_iter()
                .map(|row_num| {
                    let mut rng = StdRng::seed_from_u64(seed + row_num as u64);
                    StreetName(locale).fake_with_rng(&mut rng)
                })
                .collect();
            Series::new(col_name.into(), data)
        }
        "Numerify" => {
            let format = type_args.get("format")
                .expect("Numerify format not provided")
                .as_str()
                .unwrap_or_default();
            let data: Vec<String> = (0..no_rows)
                .into_par_iter()
                .map(|row_num| {
                    let mut rng = StdRng::seed_from_u64(seed + row_num as u64);
                    NumberWithFormat(locale, format).fake_with_rng(&mut rng)
                })
                .collect();
            Series::new(col_name.into(), data)
        }
        "Date" => {
            let format = type_args.get("format")
                .expect("Date format not provided")
                .as_str()
                .unwrap_or_default();
            let start = NaiveDateTime::parse_from_str(type_args.get("start")
                                                          .unwrap_or(&Value::String("1970-01-01 00:00:00".into()))
                                                          .as_str()
                                                          .unwrap_or_default(),
                                                      "%Y-%m-%d %H:%M:%S")
                .unwrap()
                .and_utc();

            let end = NaiveDateTime::parse_from_str(type_args.get("end")
                                                        .unwrap_or(&Value::String("3000-01-01 00:00:00".into()))
                                                        .as_str()
                                                        .unwrap_or_default(),
                                                    "%Y-%m-%d %H:%M:%S")
                .unwrap()
                .and_utc();
            let data: Vec<String> = (0..no_rows)
                .into_par_iter()
                .map(|row_num| {
                    let mut rng = StdRng::seed_from_u64(seed + row_num as u64);
                    DateTimeBetween(locale, start, end).fake_with_rng(&mut rng)
                })
                .map(|d: chrono::DateTime<Utc> | d.date_naive().format(format).to_string())
                .collect();
            Series::new(col_name.into(), data)
        }
        "Bool" => {
            let ratio = (type_args.get("ratio")
                .and_then(|v| v.as_f64())
                .unwrap_or(0.5) * 100.0) as u8;
            let data: Vec<String> = (0..no_rows)
                .into_par_iter()
                .map(|row_num| {
                    let mut rng = StdRng::seed_from_u64(seed + row_num as u64);
                    Boolean(locale, ratio).fake_with_rng(&mut rng)
                })
                .map(|b: bool| (b as i32).to_string())
                .collect();
            Series::new(col_name.into(), data)
        }
        "Enum" => {
            let values = type_args.get("values")
                .expect("Enum values not provided")
                .as_array()
                .unwrap();

            let data: Vec<String> = (0..no_rows)
                .into_par_iter()
                .map(|row_num| {
                    let mut rng = StdRng::seed_from_u64(seed + row_num as u64);
                    values.choose(&mut rng).unwrap().as_str().unwrap().to_string()
                })
                .collect();
            Series::new(col_name.into(), data)
        }
        "Words" => {
            let count = type_args.get("count")
                .and_then(|v| v.as_u64())
                .unwrap_or(3) as usize;
            let data: Vec<String> = (0..no_rows)
                .into_par_iter()
                .map(|row_num| {
                    let mut rng = StdRng::seed_from_u64(seed + row_num as u64);
                    Words(locale, count..count+1).fake_with_rng::<Vec<String>, StdRng>(&mut rng).join(" ")
                })
                .collect();
            Series::new(col_name.into(), data)
        }
        _ => panic!("Unsupported type: {}", type_name),
    }
}