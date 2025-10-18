extern crate core;

use chrono::*;
use clap::{Parser, Subcommand};
use std::error::Error;

#[derive(Parser, Debug)]
#[command(
    author,
    version,
    about,
    long_about = "Allows the saving of date entries. You can query the last saved date and request some statistics of the saved dates."
)]
struct Args {
    #[command(subcommand)]
    cmd: Commands,
}

#[derive(Subcommand, Debug, Clone)]
enum Commands {
    #[command(
        long_about = "Saves the given ISO date. Defaults to today.",
        short_flag = 'a'
    )]
    Add { date: Option<NaiveDate> },
    #[command(long_about = "Displays the latest entry.", short_flag = 'l')]
    Last,
    #[command(
        long_about = "Gets the average time between entries.",
        short_flag = 'b'
    )]
    Between,
    #[command(
        long_about = "Get the time between the last two entries.",
        short_flag = 'p'
    )]
    Prev,
}

const CONFIG_FILENAME: &str = "config.txt";

fn main() -> Result<(), Box<dyn Error>> {
    let args = Args::parse();

    let data = wl::load_data(CONFIG_FILENAME)?;

    match args.cmd {
        Commands::Add { date } => handle_add(data, date.unwrap_or(Local::now().date_naive()))?,
        Commands::Last => handle_last(&data)?,
        Commands::Between => handle_between(&data)?,
        Commands::Prev => handle_prev(&data)?,
    }

    Ok(())
}

fn handle_add(mut data: Vec<wl::Entry>, date: NaiveDate) -> Result<(), Box<dyn Error>> {
    data.push(wl::Entry { date });

    wl::save_data(&mut data, CONFIG_FILENAME)?;

    println!("Saved new entry: {}", date);

    Ok(())
}

fn handle_last(data: &Vec<wl::Entry>) -> Result<(), Box<dyn Error>> {
    match data.last() {
        Some(last_entry) => {
            let now = Local::now().date_naive();
            let days_passed = wl::get_days_between_dates(last_entry.date, now);

            println!(
                "Last entry: {} which was {} {} ago",
                last_entry.date,
                days_passed,
                wl::day_or_days(days_passed)
            );
        }
        None => println!("There are no entries yet."),
    }

    Ok(())
}

fn handle_between(data: &Vec<wl::Entry>) -> Result<(), Box<dyn Error>> {
    match wl::get_average_interval(data) {
        Ok(average_interval) => {
            println!(
                "Average interval of {} dates is {}",
                data.len(),
                average_interval
            );
        }
        Err(error) => {
            println!("{}", error);
        }
    }

    Ok(())
}

fn handle_prev(data: &Vec<wl::Entry>) -> Result<(), Box<dyn Error>> {
    match data.last() {
        Some(last_entry) => match data
            .len()
            .checked_add_signed(-2)
            .and_then(|index| data.get(index))
        {
            Some(second_to_last_entry) => {
                let days_passed =
                    wl::get_days_between_dates(second_to_last_entry.date, last_entry.date);

                println!(
                    "Last entries: {} and {}, which were {} {} apart.",
                    last_entry.date,
                    second_to_last_entry.date,
                    days_passed,
                    wl::day_or_days(days_passed)
                );
            }
            None => println!("Need at least 2 entries - second to last entry not found."),
        },
        None => println!("Need at least 2 entries - last entry not found."),
    }

    Ok(())
}
