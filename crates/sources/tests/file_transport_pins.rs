//! R-983 (D-301): `FileTransport::get` as built. Path, symlink and missing-file cases.
//! Temporary directories only; no network and no environment variable.

use std::collections::BTreeMap;
use std::path::Path;

use pt_config::sources::{ForEach, Format, RecordKind, SourceCfg, Transport};
use pt_sources::error::SourcesError;
use pt_sources::transport::{Fetched, FileTransport, Transport as _};

const EVENTS: &str = "# synthetic\nid,value\na1,1\n";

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

fn make_root() -> tempfile::TempDir {
    let root = tempfile::tempdir().expect("temporary root");
    std::fs::write(root.path().join("events.csv"), EVENTS).expect("write events.csv");
    std::fs::create_dir(root.path().join("sub")).expect("create sub");
    std::fs::write(root.path().join("sub").join("x.csv"), "# synthetic\n").expect("write x.csv");
    root
}

fn get_in(dir: &Path, request: &str) -> Result<Fetched, SourcesError> {
    FileTransport::new(dir.to_path_buf()).get(&file_source(), request)
}

fn ok(status: u16, body: &[u8]) -> Result<Fetched, SourcesError> {
    Ok(Fetched {
        status,
        body: body.to_vec(),
    })
}

fn path_err(request: &str) -> Result<Fetched, SourcesError> {
    Err(SourcesError::Path(request.to_string()))
}

// R-983 (1): a file under the root, an empty file and non-UTF-8 bytes come back unchanged.
#[test]
fn files_under_the_root_return_status_200_with_their_bytes() {
    let root = make_root();
    std::fs::write(root.path().join("empty.csv"), b"").expect("write empty.csv");
    std::fs::write(root.path().join("raw.bin"), [0xFF_u8, 0x00]).expect("write raw.bin");
    assert_eq!(
        get_in(root.path(), "./events.csv"),
        ok(200, EVENTS.as_bytes())
    );
    assert_eq!(get_in(root.path(), "sub/x.csv"), ok(200, b"# synthetic\n"));
    assert_eq!(get_in(root.path(), "empty.csv"), ok(200, b""));
    assert_eq!(get_in(root.path(), "raw.bin"), ok(200, &[0xFF, 0x00]));
}

// R-983 (2): no name component, or a `..` component, is `Path` with the request as given.
#[test]
fn empty_dot_and_parent_requests_are_path_errors() {
    let root = make_root();
    for request in ["", ".", "./", ".."] {
        assert_eq!(
            get_in(root.path(), request),
            path_err(request),
            "request {request:?}"
        );
    }
}

// R-983 (3): a `..` inside the root is refused even when the target is inside.
#[test]
fn parent_component_inside_the_root_is_a_path_error() {
    let root = make_root();
    assert_eq!(
        get_in(root.path(), "sub/../events.csv"),
        path_err("sub/../events.csv")
    );
}

// R-983 (4): a directory and a file used as a directory are `Transport`, inner text not compared.
#[test]
fn directory_and_file_as_directory_are_transport_errors() {
    let root = make_root();
    for request in ["sub", "events.csv/x"] {
        assert!(
            matches!(
                get_in(root.path(), request),
                Err(SourcesError::Transport(_))
            ),
            "request {request:?}"
        );
    }
}

// R-983 (5): a symlink that resolves outside the root is `Path`.
#[cfg(unix)]
#[test]
fn symlink_to_a_file_outside_the_root_is_a_path_error() {
    let root = make_root();
    let outside = tempfile::tempdir().expect("second directory");
    std::fs::write(outside.path().join("outside.csv"), "# synthetic\n").expect("write outside");
    std::os::unix::fs::symlink(
        outside.path().join("outside.csv"),
        root.path().join("out.csv"),
    )
    .expect("symlink out.csv");
    assert_eq!(get_in(root.path(), "out.csv"), path_err("out.csv"));
}

// R-983 (5): a symlinked directory outside the root is `Path` for a file requested through it.
#[cfg(unix)]
#[test]
fn symlink_to_a_directory_outside_the_root_is_a_path_error() {
    let root = make_root();
    let outside = tempfile::tempdir().expect("second directory");
    std::fs::write(outside.path().join("outside.csv"), "# synthetic\n").expect("write outside");
    std::os::unix::fs::symlink(outside.path(), root.path().join("outdir")).expect("symlink outdir");
    assert_eq!(
        get_in(root.path(), "outdir/outside.csv"),
        path_err("outdir/outside.csv")
    );
}

// R-983 (5): a symlink to a file inside the root is read like the file.
#[cfg(unix)]
#[test]
fn symlink_to_a_file_inside_the_root_returns_its_bytes() {
    let root = make_root();
    std::os::unix::fs::symlink(root.path().join("events.csv"), root.path().join("in.csv"))
        .expect("symlink in.csv");
    assert_eq!(get_in(root.path(), "in.csv"), ok(200, EVENTS.as_bytes()));
}

// R-983 (5): a dangling symlink is a missing file.
#[cfg(unix)]
#[test]
fn dangling_symlink_returns_404() {
    let root = make_root();
    let outside = tempfile::tempdir().expect("second directory");
    std::os::unix::fs::symlink(
        outside.path().join("missing.csv"),
        root.path().join("gone.csv"),
    )
    .expect("symlink gone.csv");
    assert_eq!(get_in(root.path(), "gone.csv"), ok(404, b""));
}

// R-983 (6): a missing root and a missing directory under the root are 404.
#[test]
fn missing_root_and_missing_directory_return_404() {
    let root = make_root();
    assert_eq!(
        get_in(&root.path().join("nowhere"), "events.csv"),
        ok(404, b"")
    );
    assert_eq!(get_in(root.path(), "absent/x.csv"), ok(404, b""));
}

// R-983 (7): `?` and `%` are characters of a file name; nothing is split or decoded.
#[test]
fn query_and_percent_characters_are_part_of_the_file_name() {
    let root = make_root();
    std::fs::write(root.path().join("a?b=1"), "# synthetic\n").expect("write a?b=1");
    assert_eq!(get_in(root.path(), "a?b=1"), ok(200, b"# synthetic\n"));
    assert_eq!(get_in(root.path(), "events.csv?x=1"), ok(404, b""));
    assert_eq!(get_in(root.path(), "events%2Ecsv"), ok(404, b""));
}

// R-983 (8): nothing is cached; a rewritten file is read anew.
#[test]
fn repeated_reads_are_equal_and_a_rewritten_file_is_read_anew() {
    let root = make_root();
    let transport = FileTransport::new(root.path().to_path_buf());
    let first = transport.get(&file_source(), "events.csv");
    let second = transport.get(&file_source(), "events.csv");
    assert_eq!(first, ok(200, EVENTS.as_bytes()));
    assert_eq!(second, first);
    std::fs::write(
        root.path().join("events.csv"),
        "# synthetic\nid,value\nb2,2\n",
    )
    .expect("rewrite events.csv");
    assert_eq!(
        transport.get(&file_source(), "events.csv"),
        ok(200, b"# synthetic\nid,value\nb2,2\n")
    );
}
