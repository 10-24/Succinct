use chrono::{DateTime, Utc};

use crate::{database::table_trait::TableDef, derive_redb_dynamic_value, util::timestamp::Timestamp};



#[derive(Debug,  Clone, Copy, redb_derive::Value)]
pub struct Entry {
    modified_at: Timestamp,
    is_deleted: bool,
    is_dir: bool,
}

impl Entry {
    pub fn new(modified_at: Timestamp, is_deleted: bool) -> Self {
        Self { modified_at, is_deleted }
    }

    pub fn is_newer(&self, other:&Self ) -> bool {
        
        self.modified_at > other.modified_at
    }

    pub fn is_deleted(&self) -> bool {
        self.is_deleted
    }
}



pub struct StagedDeltas;
impl TableDef for StagedDeltas {
    const NAME:&str = "staged_deltas";
    type Key = &'static str;
    type Value = Entry;
}

pub struct State;
impl TableDef for State {
    const NAME: &str = "state";
    type Key = &'static str;
    type Value = Entry;
}

pub struct MetadataTbl;
impl TableDef for MetadataTbl {
    const NAME: &'static str = "metadata";
    type Key = ();
    type Value = Metadata;
}

#[derive(Debug, Clone, Copy, wincode::SchemaWrite, wincode::SchemaRead)]
pub struct Metadata {
    last_pull: Option<Timestamp>,
   
    last_push: Timestamp,

}
derive_redb_dynamic_value!(Metadata);

