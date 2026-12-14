//! R-780 (D-130): `FileTransport` reads a file below its root and refuses a request that leaves
//! the root. Temporary directories only; no network and no environment variable.

use std::collections::BTreeMap;

use pt_config::sources::{ForEach, Format, RecordKind, SourceCfg, Transport};
use pt_sources::error::SourcesError;
use pt_sources::transport::{Fetched, FileTransport, Transport as _};

const CSV: &str = "id,value\na1,1\na2,2\n";

fn file_source() -> SourceCfg {
    SourceCfg {
        name: "local".to_string(),
        transport: Transport::File,
        host: String::new(),
        request: "events.csv".to_string(),
        for_each: ForEach::Once,
        of: String::new(),
        series: vec![],
        format: Format::Csv,
        record_kind: RecordKind::Observation,
        rows: String::new(),
        fields: BTreeMap::new(),
        min_interval_minutes: 60,
        max_requests_per_minute: 60,
        auth_header: String::new(),
        secret: String::new(),
        lookback_days: 7,
    }
}

fn root_with_events() -> tempfile::TempDir {
    let root = tempfile::tempdir().expect("temporary root");
    std::fs::write(root.path().join("events.csv"), CSV).expect("write events.csv");
    root
}

// R-780: a file `events.csv` under the root is returned with status 200 and its bytes.
#[test]
fn get_returns_status_200_and_the_bytes_of_a_file_under_the_root() {
    let root = root_with_events();
    let transport = FileTransport::new(root.path().to_path_buf());
    let fetched = transport.get(&file_source(), "events.csv");
    assert_eq!(
        fetched,
        Ok(Fetched {
            status: 200,
            body: CSV.as_bytes().to_vec()
        })
    );
}

// R-780: a missing file is status 404 with an empty body, not an error.
#[test]
fn get_returns_status_404_and_an_empty_body_for_a_missing_file() {
    let root = root_with_events();
    let transport = FileTransport::new(root.path().to_path_buf());
    let fetched = transport.get(&file_source(), "absent.csv");
    assert_eq!(
        fetched,
        Ok(Fetched {
            status: 404,
            body: vec![]
        })
    );
}

// R-780: a request that climbs out of the root is `Path`, whose field is the request text
// (6.13 `Path(String)`; the file `x` is not needed, the refusal comes first).
#[test]
fn get_refuses_a_request_that_leaves_the_root_with_path() {
    let root = root_with_events();
    let transport = FileTransport::new(root.path().to_path_buf());
    let fetched = transport.get(&file_source(), "../x");
    assert_eq!(fetched, Err(SourcesError::Path("../x".to_string())));
}

// R-780: a `..` that leaves the root is refused even when the target file exists, so the
// refusal does not depend on a missing file.
#[test]
fn get_refuses_a_climbing_request_even_when_the_target_exists() {
    let parent = tempfile::tempdir().expect("temporary parent");
    let root = parent.path().join("root");
    std::fs::create_dir(&root).expect("create root");
    std::fs::write(parent.path().join("secret.csv"), CSV).expect("write secret.csv");
    let transport = FileTransport::new(root);
    let request = "../secret.csv";
    let fetched = transport.get(&file_source(), request);
    assert_eq!(fetched, Err(SourcesError::Path(request.to_string())));
}

// R-780: an absolute path is `Path`, also when it names an existing file under the root.
#[test]
fn get_refuses_an_absolute_path_with_path() {
    let root = root_with_events();
    let transport = FileTransport::new(root.path().to_path_buf());
    let absolute = root
        .path()
        .join("events.csv")
        .to_string_lossy()
        .into_owned();
    let fetched = transport.get(&file_source(), &absolute);
    assert_eq!(fetched, Err(SourcesError::Path(absolute)));
}
