use subtle::ConstantTimeEq;

pub fn csrf_ok(cookie: Option<&str>, submitted: &str) -> bool {
    let Some(cookie) = cookie else {
        return false;
    };
    cookie.as_bytes().ct_eq(submitted.as_bytes()).into()
}
