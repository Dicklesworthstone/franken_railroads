//! Generated dispatch (fixture).
pub fn exit(code: &str) -> Option<u8> {
    match code {
        "RC-101" => Some(2),
        "RC-402" => Some(4),
        "RC-415" => Some(4),
        "RC-720" => Some(7),
        "RC-730" => Some(7),
        _ => None,
    }
}
