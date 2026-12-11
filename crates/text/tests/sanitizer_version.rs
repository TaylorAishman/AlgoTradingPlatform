//! R-878: the sanitizer version constant is the `u32` 1.

// R-878, D-136, D-167
#[test]
fn sanitizer_version_is_u32_one() {
    let v: u32 = pt_text::normalize::SANITIZER_VERSION;
    assert_eq!(v, 1);
}
