use serde::de::DeserializeOwned;

#[derive(Debug, From, Error, Display)]
pub struct FromCsvRecordError(serde_json::Error);

#[derive(Debug, From, Error, Display)]
#[from(forward)]
pub enum FromCsvError {
    FromCsvRecord(FromCsvRecordError),
    FromCsv(csv::Error),
}

/// Workaround trait to create a type from a csv deserialized record.
pub trait CsvRecordWorkaroundJson {
    /// Create a type from a csv deserialized record.
    ///
    /// Used as a workaround for the issue of `csv` + `serde` not supporting enums properly
    /// See [issue](https://github.com/BurntSushi/rust-csv/issues/211)
    fn from_csv_record(
        record: serde_json::Map<String, serde_json::Value>,
    ) -> Result<Self, FromCsvRecordError>
    where
        Self: Sized;
}

impl<T> CsvRecordWorkaroundJson for T
where
    T: DeserializeOwned,
{
    fn from_csv_record(
        record: serde_json::Map<String, serde_json::Value>,
    ) -> Result<Self, FromCsvRecordError> {
        let json_value = serde_json::Value::Object(record.into());
        Ok(serde_json::from_value(json_value)?)
    }
}

/// Create a type from a CSV reader.
pub trait FromCsv {
    fn from_csv<R: std::io::Read>(reader: &mut csv::Reader<R>) -> Result<Self, FromCsvError>
    where
        Self: Sized;
}

impl<T> FromCsv for Vec<T>
where
    T: CsvRecordWorkaroundJson,
{
    fn from_csv<R: std::io::Read>(reader: &mut csv::Reader<R>) -> Result<Self, FromCsvError> {
        let mut records = Vec::new();

        for result in reader.deserialize() {
            let record = result?;
            records.push(T::from_csv_record(record)?);
        }

        Ok(records)
    }
}

pub trait IntoCsv {
    fn into_csv<W: std::io::Write>(self, writer: &mut csv::Writer<W>) -> Result<(), csv::Error>;
}

impl<T> IntoCsv for T
where
    T: Iterator,
    T::Item: serde::Serialize,
{
    fn into_csv<W: std::io::Write>(self, writer: &mut csv::Writer<W>) -> Result<(), csv::Error> {
        for item in self.into_iter() {
            writer.serialize(item)?;
        }

        writer.flush()?;

        Ok(())
    }
}
