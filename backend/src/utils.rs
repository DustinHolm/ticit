use time::{Duration, OffsetDateTime};

use crate::entry::{EntryType, ExistingEntry};
use crate::settings::SmoothingAlgorithm;

pub fn total_work(smoothing: &SmoothingAlgorithm, entries: &mut [ExistingEntry]) -> Duration {
    entries.sort_unstable_by_key(|x| x.time);

    let mut total_work_duration: Duration = Duration::ZERO;
    let mut last_work: Option<OffsetDateTime> = None;

    for entry in entries {
        if let Some(last_work) = last_work {
            total_work_duration += entry.time - last_work;
        }
        if entry.entry_type == EntryType::Work {
            last_work = Some(entry.time);
        } else {
            last_work = None;
        }
    }

    smooth_duration(smoothing, &total_work_duration)
}

/// rounds to full minutes + applies smoothing algorithm
pub fn smooth_duration(smoothing: &SmoothingAlgorithm, duration: &Duration) -> Duration {
    let minutes = duration.whole_minutes();
    let rounded = match smoothing {
        SmoothingAlgorithm::None => minutes,
        _ => {
            let quarters = minutes / 15;
            let remaining = minutes % 15;
            if remaining < 8 {
                quarters * 15
            } else {
                quarters * 15 + 15
            }
        }
    };

    Duration::minutes(rounded)
}
