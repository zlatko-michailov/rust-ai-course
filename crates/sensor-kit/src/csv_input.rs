//! CSV input boundary for the optional `csv` feature.

use crate::{FEATURES, Reading, Split};
use std::{error::Error, io};

pub fn read(reader: impl io::Read) -> Result<Vec<Reading>, Box<dyn Error>> {
    let mut csv = csv::Reader::from_reader(reader);
    let expected = ["split", "sensor", FEATURES[0], FEATURES[1], "target"];
    if !csv.headers()?.iter().eq(expected) {
        return Err(format!("expected CSV columns {expected:?} in that order").into());
    }

    csv.records()
        .enumerate()
        .map(|(index, record)| {
            let record = record?;
            parse_record(&record)
                .map_err(|error| format!("CSV data record {}: {error}", index + 1).into())
        })
        .collect()
}

fn parse_record(record: &csv::StringRecord) -> Result<Reading, Box<dyn Error>> {
    let split = match &record[0] {
        "train" => Split::Train,
        "validation" => Split::Validation,
        "test" => Split::Test,
        other => return Err(format!("unknown split {other:?}").into()),
    };
    Ok(Reading::new(
        record[1].to_owned(),
        split,
        [record[2].parse()?, record[3].parse()?],
        record[4].parse()?,
    )?)
}
