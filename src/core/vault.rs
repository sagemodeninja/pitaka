pub(super) mod header;

use std::fs::{File, OpenOptions};
use std::io;
use std::path::PathBuf;

use super::collection::{
    CollectionError, CollectionQueryBuilder, CollectionType, RootCollection, filter,
};
use super::record::{Account, RecordSlice, Transaction};
use crate::utils::file::FileHandle;
use header::PitakaVaultHeader;

type CollectionResult = Result<(), CollectionError>;

pub struct PitakaVault {
    file: File,
    header: PitakaVaultHeader,
    collections: RootCollection,
}

impl PitakaVault {
    pub fn create(name: impl Into<String>, path: &PathBuf) -> io::Result<Self> {
        let mut file = open_file(path, true)?;

        let mut header = PitakaVaultHeader::new(name);
        let mut collections = RootCollection::create();

        // Write to file...
        header.write_to_file(&mut file)?;
        collections.write_to_file(&mut file)?;
        collections.init(&mut file)?;

        Ok(Self {
            file,
            header,
            collections,
        })
    }

    pub fn open(path: &PathBuf) -> io::Result<Self> {
        let mut file = open_file(path, false)?;

        let header = PitakaVaultHeader::read_from_file(&mut file)?;
        header.validate()?;

        // Collection discovery...
        let mut collections = RootCollection::read_from_file(&mut file)?;
        collections.init(&mut file)?;

        Ok(PitakaVault {
            file,
            header,
            collections,
        })
    }

    pub fn display_name(&self) -> &String {
        &self.header.display_name
    }

    #[rustfmt::skip]
    pub fn query<T: CollectionType + 'static>(
        &mut self
    ) -> CollectionQueryBuilder<'_, T> {
        self.collections
            .get::<T>()
            .query(&mut self.file)
    }

    #[rustfmt::skip]
    pub fn add<T: CollectionType + 'static>(&mut self, item: T) {
        self.collections
            .get::<T>()
            .add(item)
    }

    #[rustfmt::skip]
    pub fn update<T: CollectionType + 'static>(
        &mut self,
        id: u64,
        item: T,
    ) -> CollectionResult {
        self.collections
            .get::<T>()
            .update(id, item)
    }

    #[rustfmt::skip]
    pub fn delete<T: CollectionType + 'static>(
        &mut self, id: u64
    ) -> CollectionResult {
        self.collections
            .get::<T>()
            .delete(id)
    }

    pub fn get_all_accts(&mut self) -> io::Result<Vec<RecordSlice<Account>>> {
        self.collections
            .get::<Account>()
            .query(&mut self.file)
            .collect()
    }

    pub fn get_acct_trans(&mut self, id: u64) -> io::Result<Vec<RecordSlice<Transaction>>> {
        self.collections
            .get::<Transaction>()
            .query(&mut self.file)
            .all(filter!(|transaction| transaction.item.account_id == id))
            .reverse()
            .collect()
    }

    pub fn save(&mut self) -> io::Result<()> {
        self.collections.write_to_file(&mut self.file)
    }
}

fn open_file(path: &PathBuf, truncate: bool) -> io::Result<File> {
    OpenOptions::new()
        .read(true)
        .write(true)
        .create(true)
        .truncate(truncate)
        .open(path)
}
