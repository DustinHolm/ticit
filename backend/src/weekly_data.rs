use time::Weekday::*;
use time::{Date, Duration};

use crate::settings::SmoothingAlgorithm;
use crate::{entry::ExistingEntry, utils::total_work};

/// Sums based on a week starting on monday
pub fn weekly_summary(
    smoothing: &SmoothingAlgorithm,
    read_all_for_day: impl Fn(Date) -> Result<Vec<ExistingEntry>, String>,
    day: Date,
) -> Result<Duration, String> {
    let mut day = day;

    while day.weekday() != Monday {
        day = day.previous_day().ok_or("subtracted from MIN day")?;
    }

    let mut total_work_in_week = Duration::ZERO;

    while day.weekday() != Sunday {
        let mut entries = read_all_for_day(day)?;

        total_work_in_week += total_work(smoothing, &mut entries);

        day = day.next_day().ok_or("added to MAX day")?;
    }

    if day.weekday() == Sunday {
        let mut entries = read_all_for_day(day)?;
        total_work_in_week += total_work(smoothing, &mut entries);
    }

    Ok(total_work_in_week)
}

#[cfg(test)]
mod test {
    use time::{
        Month::December,
        macros::{date, offset, time},
    };

    use super::*;
    use crate::entry::EntryType;

    fn for_day(day: Date) -> Result<Vec<ExistingEntry>, String> {
        Ok(vec![
            ExistingEntry {
                id: 0,
                name: None,
                description: None,
                time: day.with_time(time!(8:00)).assume_offset(offset!(UTC)),
                entry_type: EntryType::Work,
            },
            ExistingEntry {
                id: 1,
                name: None,
                description: None,
                time: day.with_time(time!(9:00)).assume_offset(offset!(UTC)),
                entry_type: EntryType::Break,
            },
        ])
    }

    #[test]
    fn sums_all_days() {
        let result = weekly_summary(&SmoothingAlgorithm::None, for_day, date!(2000 - 12 - 11));

        assert_eq!(result, Ok(Duration::hours(7)))
    }

    #[test]
    fn sums_all_days_regardless_of_start() {
        for day in 1..=31u8 {
            let result = weekly_summary(
                &SmoothingAlgorithm::None,
                for_day,
                Date::from_calendar_date(2000, December, day).unwrap(),
            );

            assert_eq!(result, Ok(Duration::hours(7)))
        }
    }
}
