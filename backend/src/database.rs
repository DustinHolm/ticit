use std::cmp::Ordering;

use bincode::{
    config,
    serde::{decode_from_slice, encode_to_vec},
};
use sled::{Db, open};
use time::{Date, format_description::FormatDescriptionV3, format_description::parse_borrowed};

use crate::entry::{Entry, ExistingEntry, NewEntry};
use crate::settings::Settings;

pub struct Database<'a> {
    config: config::Configuration<config::LittleEndian, config::Fixint, config::NoLimit>,
    db: Db,
    date_formatter: FormatDescriptionV3<'a>,
}

impl<'a> Database<'_> {
    pub fn new(path: &str) -> Result<Self, String> {
        Ok(Self {
            config: config::legacy(),
            db: open(path).map_err(|err| err.to_string())?,
            date_formatter: parse_borrowed::<3>("[year]-[month]-[day]")
                .map_err(|err| err.to_string())?,
        })
    }

    pub fn create(&self, entry: NewEntry) -> Result<(), String> {
        let db = &self.db;
        let date = entry.iso_date(&self.date_formatter)?;
        let generated_key = db.generate_id().map_err(|err| err.to_string())?;
        let key = format!("{date}:{generated_key}");
        let serialized_entry = encode_to_vec(
            &ExistingEntry::from_new_entry(entry, generated_key),
            self.config,
        )
        .map_err(|err| err.to_string())?;
        db.insert(key, serialized_entry)
            .map_err(|err| err.to_string())?;

        Ok(())
    }

    pub fn read_all_for_day(&self, day: &Date) -> Result<Vec<ExistingEntry>, String> {
        let db = &self.db;
        let prefix = day
            .format(&self.date_formatter)
            .map_err(|err| err.to_string())?;

        let mut result = db
            .scan_prefix(prefix)
            .filter_map(|it| it.ok())
            .map(|(_, val)| {
                decode_from_slice::<ExistingEntry, _>(&val, self.config)
                    .map(|item| item.0)
                    .map_err(|err| err.to_string())
            })
            .collect::<Result<Vec<ExistingEntry>, String>>()?;

        result.sort_by(|a, b| {
            let primary_order = a.time.cmp(&b.time);

            match primary_order {
                Ordering::Equal => a.id.cmp(&b.id),
                _ => primary_order,
            }
        });

        Ok(result)
    }

    pub fn update(&self, entry: ExistingEntry) -> Result<(), String> {
        let db = &self.db;
        let key = entry.get_db_key(&self.date_formatter)?;
        let serialized_entry = encode_to_vec(&entry, self.config).map_err(|err| err.to_string())?;
        db.insert(key, serialized_entry)
            .map_err(|err| err.to_string())?;

        Ok(())
    }

    pub fn delete(&self, entry: ExistingEntry) -> Result<(), String> {
        let db = &self.db;
        let key = entry.get_db_key(&self.date_formatter)?;
        db.remove(key).map_err(|err| err.to_string())?;

        Ok(())
    }

    pub fn read_settings(&self) -> Result<Settings, String> {
        let db = &self.db;
        let key = Settings::db_key();
        let entry = db.get(key).map_err(|err| err.to_string())?.map(|res| {
            decode_from_slice::<Settings, _>(&res, self.config).map_err(|err| err.to_string())
        });

        match entry {
            Some(settings) => settings.map(|item| item.0),
            None => Ok(Settings::default()),
        }
    }

    pub fn update_settings(&self, settings: &Settings) -> Result<(), String> {
        let db = &self.db;
        let key = Settings::db_key();
        let serialized_settings =
            encode_to_vec(settings, self.config).map_err(|err| err.to_string())?;
        db.insert(key, serialized_settings)
            .map_err(|err| err.to_string())?;

        Ok(())
    }

    pub fn update_day(&self, day: &Date, value: bool) -> Result<(), String> {
        let db = &self.db;
        let formatted_day = day
            .format(&self.date_formatter)
            .map_err(|err| err.to_string())?;
        let key = format!("mark:{}", formatted_day);
        let serialized = encode_to_vec(value, self.config).map_err(|err| err.to_string())?;
        db.insert(key, serialized).map_err(|err| err.to_string())?;

        Ok(())
    }

    pub fn read_day(&self, day: &Date) -> Result<Option<bool>, String> {
        let db = &self.db;
        let formatted_day = day
            .format(&self.date_formatter)
            .map_err(|err| err.to_string())?;
        let key = format!("mark:{}", formatted_day);
        let entry = db.get(key).map_err(|err| err.to_string())?.map(|res| {
            decode_from_slice::<bool, _>(&res, self.config)
                .map(|item| item.0)
                .map_err(|err| err.to_string())
        });

        match entry {
            None => Ok(None),
            Some(result) => result.map(|v| Some(v)),
        }
    }
}
