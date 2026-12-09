use std::{fmt, num::NonZeroU64, time::SystemTime};

use chrono::{DateTime, Utc};
use wincode::{SchemaRead, SchemaWrite};

/// Unix timestamp in microseconds (8 bytes on the wire).
#[derive(Clone, Copy, PartialEq, Default,Eq, PartialOrd, Ord, Hash, SchemaWrite, SchemaRead)]
pub struct Timestamp(i64);

impl Timestamp {
    pub fn now() -> Self {
        SystemTime::now().into()
    }

    pub fn as_datetime(&self) -> DateTime<Utc> {
        DateTime::from(*self)
    }

    pub fn from_millis(millis: i64) -> Self {
        Self(millis)
    }

    pub fn millis(&self) -> i64 {
        self.0
    }
    pub fn as_duration(&self) -> std::time::Duration {
        std::time::Duration::from_millis(self.millis() as u64)
    }
}

// DateTime<Utc> <-> Timestamp
impl From<DateTime<Utc>> for Timestamp {
    fn from(dt: DateTime<Utc>) -> Self {
        Self::from_millis(dt.timestamp_millis())
    }
}

impl From<Timestamp> for DateTime<Utc> {
    fn from(ts: Timestamp) -> Self {
        // Only None for values beyond chrono's range (~±262k years).
        DateTime::from_timestamp_millis(ts.millis() as i64).unwrap_or_default()
    }
}

impl From<SystemTime> for Timestamp {
    fn from(t: SystemTime) -> Self {
        let millis = t.duration_since(SystemTime::UNIX_EPOCH).unwrap().as_millis();
        Self::from_millis(millis as i64)
    }
}

impl From<Timestamp> for SystemTime {
    fn from(ts: Timestamp) -> Self {
        SystemTime::UNIX_EPOCH + ts.as_duration()
    }
}

impl fmt::Debug for Timestamp {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        fmt::Debug::fmt(&DateTime::<Utc>::from(*self), f)
    }
}

impl fmt::Display for Timestamp {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        fmt::Display::fmt(&DateTime::<Utc>::from(*self), f)
    }
}