use serde::Serialize;
use std::cmp::max;
use std::collections::VecDeque;
use time::Duration;
use time::ext::NumericalDuration;

use crate::entry::{EntryType, ExistingEntry};
use crate::settings::SmoothingAlgorithm;
use crate::utils::{smooth_duration, total_work};

#[derive(Debug, Serialize, PartialEq, Eq)]
pub enum DailySummaryType {
    Break,
    Work,
}

#[derive(Serialize)]
pub struct DailySummary {
    pub name: Option<String>,
    pub description: Option<String>,
    pub duration: Duration,
    pub daily_summary_type: DailySummaryType,
}

impl DailySummary {
    pub fn from_entries(
        smoothing: &SmoothingAlgorithm,
        entries: &mut [ExistingEntry],
    ) -> Result<Vec<Self>, String> {
        entries.sort_unstable_by_key(|x| x.time);

        let total_work_duration = total_work(smoothing, entries);

        let mut results: Vec<DailySummary> = vec![];
        let mut i = 0;
        let mut j = 1;

        while j < entries.len() {
            let new = DailySummary::from_entry_pair(&entries[i], &entries[j]);

            if let Some((i, _)) = results.iter().enumerate().find(|(_, result)| {
                result.name == new.name && result.daily_summary_type == new.daily_summary_type
            }) {
                results
                    .get_mut(i)
                    .ok_or("Failed iteration at DailySummary")?
                    .combine(&new);
            } else {
                results.push(new);
            }

            i += 1;
            j += 1;
        }

        Self::smooth(smoothing, &mut results, &total_work_duration);

        results.sort_unstable_by(|x, y| x.name.cmp(&y.name));

        Ok(results)
    }

    fn combine(&mut self, other: &Self) {
        self.description = match (&self.description, &other.description) {
            (None, None) => None,
            (None, Some(b)) => Some(b.to_string()),
            (Some(a), None) => Some(a.to_string()),
            (Some(a), Some(b)) => Some(a.to_string() + "; " + b),
        };

        self.duration += other.duration;
    }

    fn from_entry_pair(a: &ExistingEntry, b: &ExistingEntry) -> Self {
        Self {
            name: a.name.clone(),
            description: a.description.clone(),
            duration: b.time - a.time,
            daily_summary_type: match a.entry_type {
                EntryType::Break => DailySummaryType::Break,
                _ => DailySummaryType::Work,
            },
        }
    }

    fn smooth(
        smoothing: &SmoothingAlgorithm,
        summaries: &mut Vec<DailySummary>,
        total_work_duration: &Duration,
    ) {
        let mut remaining_work = total_work_duration.whole_minutes();
        let mut long_work_summary_idxs: VecDeque<usize> = VecDeque::new();
        summaries.sort_unstable_by_key(|x| x.duration);

        for (i, summary) in summaries.iter_mut().enumerate() {
            if summary.daily_summary_type != DailySummaryType::Work {
                continue;
            }

            let mut duration = smooth_duration(smoothing, &summary.duration);
            duration = match smoothing {
                SmoothingAlgorithm::None => duration,
                SmoothingAlgorithm::KeepAll => max(duration, 15.minutes()),
            };
            let minutes = duration.whole_minutes();
            if minutes > 15 {
                long_work_summary_idxs.push_back(i);
            }
            remaining_work -= minutes;
            summary.duration = duration;
        }

        while remaining_work < 0
            && let Some(last) = long_work_summary_idxs.pop_back()
        {
            let new_duration = summaries[last].duration - 15.minutes();
            summaries[last].duration = new_duration;
            remaining_work += new_duration.whole_minutes();
            if new_duration > 15.minutes() {
                long_work_summary_idxs.push_front(last);
            }
        }
    }
}
