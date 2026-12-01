//! Bar ingest, CSV import, reference data sync, data quality checks, universe verification and the store-backed market view.
#![allow(clippy::expect_used)]

pub mod capture;
pub mod csv_import;
pub mod doctor;
pub mod error;
pub mod ingest;
pub mod quality;
pub mod reference;
pub mod universe;
pub mod view;
