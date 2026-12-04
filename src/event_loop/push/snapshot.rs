use redb::{ReadTransaction, ReadableTable};

use crate::{database::{table::{Entry, State}, table_trait::Txn}, util::rel_path::RelPath};


#[derive(Debug, )]
pub struct Snapshot {
    pub state: Box<[(Box<RelPath>, Entry)]>,
}

impl Snapshot {
    pub fn serialize(txn: ReadTransaction) -> Box<u8> {
        let state_tbl = txn.open::<State>().unwrap();
        let state = state_tbl.iter().unwrap().map(Result::unwrap).map(|(k,v)| (k.value().into(),v.value())).collect();
        let snapshot = Snapshot {state};
        wincode::serialize(&snapshot).unwrap().into()
    }

    pub fn deserialize(bytes: &[u8]) -> Snapshot {
        let versioned = wincode::deserialize(bytes);
    }
}