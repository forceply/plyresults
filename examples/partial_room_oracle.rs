//! Test-only native oracle for independently synthetic partial room fixtures.
use plyresults::room::{
    RoomGameIdentityScope, RoomLimits, derive_partial_chesscom_room_json_with_scope,
};
fn main() -> Result<(), Box<dyn std::error::Error>> {
    let path = std::env::args().nth(1).ok_or("fixture path")?;
    let scope = match std::env::args().nth(2).as_deref() {
        Some("resolved_round") => RoomGameIdentityScope::ResolvedRound,
        None | Some("room") => RoomGameIdentityScope::Room,
        _ => return Err("invalid scope".into()),
    };
    let bytes = std::fs::read(path)?;
    let out = derive_partial_chesscom_room_json_with_scope(&bytes, &RoomLimits::default(), scope)?;
    println!("{}", serde_json::to_string(&out)?);
    Ok(())
}
