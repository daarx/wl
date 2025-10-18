use chrono::NaiveDate;
use serde::Deserialize;
use serde::Serialize;
use std::error::Error;
use std::fs;
use std::io::Read;

#[derive(Debug, Deserialize, Serialize)]
pub struct Entry {
    pub date: NaiveDate,
}

pub fn load_data(config_filename: &str) -> Result<Vec<Entry>, Box<dyn Error>> {
    let mut config = fs::File::open(config_filename)?;
    let mut filename = String::new();
    config.read_to_string(&mut filename)?;
    if let Err(_) = fs::File::open(&filename.trim()) {
        fs::File::create(&filename.trim())?;
    }

    let mut reader = csv::Reader::from_path(&filename.trim())?;

    let mut deserialized_entries = Vec::new();
    for result in reader.deserialize() {
        let deserialized_entry = result?;
        deserialized_entries.push(deserialized_entry);
    }

    Ok(deserialized_entries)
}

pub fn save_data(data: &mut Vec<Entry>, config_filename: &str) -> Result<(), Box<dyn Error>> {
    let mut config = fs::File::open(config_filename)?;
    let mut filename = String::new();
    config.read_to_string(&mut filename)?;
    let mut writer = csv::Writer::from_path(&filename.trim())?;

    // Sort by ascending date
    data.sort_by(|a, b| a.date.cmp(&b.date));

    for entry in data {
        writer.serialize(entry)?;
    }

    writer.flush()?;

    Ok(())
}

pub fn get_days_between_dates(from: NaiveDate, to: NaiveDate) -> i64 {
    (to - from).num_days()
}

pub fn day_or_days(num_days: i64) -> &'static str {
    if num_days == 1 {
        "day"
    } else {
        "days"
    }
}

pub fn get_average_interval(data: &Vec<Entry>) -> Result<f32, Box<dyn Error>> {
    if data.len() < 2 {
        println!("You need at least 2 entries.");
        return Err("Too few entries".into());
    }

    let mut cumulative_intervals = 0;
    let max_index = data.len();

    for i in 1..max_index {
        let interval = get_days_between_dates(data[i - 1].date, data[i].date);
        cumulative_intervals += interval;
    }

    let average_interval = cumulative_intervals as f32 / (data.len() - 1) as f32;

    Ok(average_interval)
}
