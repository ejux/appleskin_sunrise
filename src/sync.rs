//! The food state the server tells the client, and what the client works out without it.
//!
//! Vanilla keeps the saturation and the exhaustion to itself, so on a server without the mod the
//! client has to follow them from what the game does send. The server sends both when they move,
//! and the rules the health estimate needs.

use std::collections::HashMap;
use std::sync::Mutex;

use mod_api::{
    IPayloadContext, IPayloadHandler, PayloadBytes, PayloadHandleError, PayloadId,
};

use crate::rules::{Track, advance_track};

/// The channel the server's food state travels on.
pub const SYNC_ID: &str = "appleskin:food_sync";

/// What the server tells a client about its player.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct SyncState {
    /// The player's exhaustion.
    pub exhaustion: f32,
    /// The player's saturation.
    pub saturation: f32,
    /// Whether natural health regeneration is on (`minecraft:natural_health_regeneration`).
    pub natural_regeneration: bool,
    /// Whether the world is peaceful.
    pub peaceful: bool,
}

/// Client: what the server last said, None until it does in this world.
static SYNC: Mutex<Option<SyncState>> = Mutex::new(None);

/// Server: what each player's client was last told, by uuid.
static LAST_SENT: Mutex<Option<HashMap<u128, (f32, f32, i32)>>> = Mutex::new(None);

/// Client: the estimate the client works out on a server without the mod.
static TRACK: Mutex<Track> = Mutex::new(Track {
    valid: false,
    last_count: 0.0,
    last_food: 0,
    last_saturation: 0.0,
    exhaustion: 0.0,
    saturation: 0.0,
});

/// AppleSkin sends the exhaustion again once it moves by this much; the saturation on any change.
pub const EXHAUSTION_STEP: f32 = 0.01;

/// The flag bit for natural regeneration being on.
const FLAG_REGENERATION: i32 = 1;
/// The flag bit for the world being peaceful.
const FLAG_PEACEFUL: i32 = 2;

/// What the server last said this client, None until it does in this world.
pub fn sync_state() -> Option<SyncState> {
    SYNC.lock().ok().and_then(|s| *s)
}

/// The client's own estimate, None until the first tick of this world.
pub fn track_state() -> Option<Track> {
    TRACK.lock().ok().map(|t| *t).filter(|t| t.valid)
}

/// Forget the client's estimate, as leaving a world does.
pub fn forget_track() {
    if let Ok(mut t) = TRACK.lock() {
        t.valid = false;
    }
}

/// Forget everything the last world told this client.
pub fn clear() {
    forget_track();
    if let Ok(mut s) = SYNC.lock() {
        *s = None;
    }
}

/// One client tick of the estimate, with the game's own food values of the local player.
pub fn track_unsynced(level: i32, saturation: f32, count: f32) {
    let Ok(mut t) = TRACK.lock() else {
        return;
    };
    advance_track(&mut t, level, saturation, count);
}

/// The exhaustion as the bar shows it: the server's when the mod told us, else the client's own
/// estimate, else the game's count folded into a cycle.
pub fn exhaustion_shown(client_value: f32) -> f32 {
    exhaustion_from(client_value, sync_state(), track_state())
}

/// The same choice without the statics, so it can be tested on its own.
pub fn exhaustion_from(
    client_value: f32,
    sync: Option<SyncState>,
    track: Option<Track>,
) -> f32 {
    if let Some(sync) = sync {
        return sync.exhaustion;
    }
    match track {
        Some(track) => track.exhaustion,
        None => client_value.rem_euclid(crate::rules::MAX_EXHAUSTION),
    }
}

/// The saturation as the bar shows it: the server's, else the estimate, which follows it down as
/// the exhaustion passes 4 between the packets the game sends.
pub fn saturation_shown(client_value: f32) -> f32 {
    saturation_from(client_value, sync_state(), track_state())
}

/// The same choice without the statics, so it can be tested on its own.
pub fn saturation_from(client_value: f32, sync: Option<SyncState>, track: Option<Track>) -> f32 {
    if let Some(sync) = sync {
        return sync.saturation;
    }
    track.map_or(client_value, |track| track.saturation)
}

/// Whether the values shown are estimates: no mod on the server.
pub fn estimated() -> bool {
    sync_state().is_none()
}

/// The bytes of one food state message: the exhaustion, the saturation and the flags.
pub fn encode(exhaustion: f32, saturation: f32, flags: i32) -> Vec<u8> {
    let mut bytes = Vec::with_capacity(12);
    bytes.extend_from_slice(&exhaustion.to_le_bytes());
    bytes.extend_from_slice(&saturation.to_le_bytes());
    bytes.extend_from_slice(&flags.to_le_bytes());
    bytes
}

/// The food state a message carries, None when the message is not one of ours.
pub fn decode(bytes: &[u8]) -> Option<(f32, f32, i32)> {
    if bytes.len() != 12 {
        return None;
    }
    let exhaustion = f32::from_le_bytes(bytes[0..4].try_into().ok()?);
    let saturation = f32::from_le_bytes(bytes[4..8].try_into().ok()?);
    let flags = i32::from_le_bytes(bytes[8..12].try_into().ok()?);
    Some((exhaustion, saturation, flags))
}

/// The food state a message carries, as the client keeps it.
pub fn state_of(bytes: &[u8]) -> Option<SyncState> {
    let (exhaustion, saturation, flags) = decode(bytes)?;
    Some(SyncState {
        exhaustion,
        saturation,
        natural_regeneration: flags & FLAG_REGENERATION != 0,
        peaceful: flags & FLAG_PEACEFUL != 0,
    })
}

/// The flags of a food state: natural regeneration on, and a peaceful world.
pub fn flags_of(natural_regeneration: bool, peaceful: bool) -> i32 {
    i32::from(natural_regeneration) * FLAG_REGENERATION + i32::from(peaceful) * FLAG_PEACEFUL
}

/// The client's handler for the server's food state.
pub struct FromServer;

impl IPayloadHandler for FromServer {
    fn handle(
        &self,
        payload: PayloadBytes,
        _: &mut dyn IPayloadContext,
    ) -> Result<(), PayloadHandleError> {
        let Some(state) = state_of(&payload.0) else {
            return Err(PayloadHandleError::Failed(format!(
                "an unreadable {SYNC_ID} message"
            )));
        };
        if let Ok(mut sync) = SYNC.lock() {
            *sync = Some(state);
        }
        Ok(())
    }
}

/// The id the food state travels on.
pub fn payload_id() -> PayloadId {
    PayloadId(SYNC_ID.into())
}

/// What each player's client was last told, by uuid: the exhaustion, the saturation and the flags.
pub fn last_sent() -> Option<HashMap<u128, (f32, f32, i32)>> {
    LAST_SENT.lock().ok().and_then(|s| s.clone())
}

/// Remember what a player's client was told, and say whether it moved.
pub fn remember_sent(uuid: u128, exhaustion: f32, saturation: f32, flags: i32) -> bool {
    let Ok(mut last) = LAST_SENT.lock() else {
        return false;
    };
    let map = last.get_or_insert_with(HashMap::new);
    let moved = match map.get(&uuid) {
        Some(&(sent_exhaustion, sent_saturation, sent_flags)) => {
            (sent_exhaustion - exhaustion).abs() >= EXHAUSTION_STEP
                || saturation != sent_saturation
                || sent_flags != flags
        }
        None => true,
    };
    if moved {
        map.insert(uuid, (exhaustion, saturation, flags));
    }
    moved
}

/// Forget a player, as they log in or out.
pub fn forget_player(uuid: u128) {
    if let Ok(mut last) = LAST_SENT.lock() {
        if let Some(map) = last.as_mut() {
            map.remove(&uuid);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn sync(saturation: f32, exhaustion: f32) -> SyncState {
        SyncState {
            exhaustion,
            saturation,
            natural_regeneration: true,
            peaceful: false,
        }
    }

    fn close(a: f32, b: f32) -> bool {
        (a - b).abs() < 1e-3
    }

    #[test]
    fn saturation_prefers_the_servers_value() {
        let value = saturation_from(7.0, Some(sync(3.0, 1.0)), None);
        assert_eq!(value, 3.0);
    }

    #[test]
    fn saturation_uses_the_estimate_without_a_server() {
        let track = Track {
            saturation: 2.5,
            ..Track::default()
        };
        assert_eq!(saturation_from(7.0, None, Some(track)), 2.5);
    }

    #[test]
    fn saturation_falls_back_to_the_client() {
        assert_eq!(saturation_from(7.25, None, None), 7.25);
    }

    #[test]
    fn exhaustion_prefers_the_servers_value() {
        let value = exhaustion_from(5.5, Some(sync(3.0, 1.5)), None);
        assert_eq!(value, 1.5);
    }

    #[test]
    fn exhaustion_uses_the_estimate_without_a_server() {
        let track = Track {
            exhaustion: 2.25,
            ..Track::default()
        };
        assert_eq!(exhaustion_from(5.5, None, Some(track)), 2.25);
    }

    #[test]
    fn exhaustion_folds_into_one_cycle() {
        assert!(close(exhaustion_from(5.5, None, None), 1.5));
        assert!(close(exhaustion_from(2.0, None, None), 2.0));
    }

    #[test]
    fn a_message_round_trips() {
        let bytes = encode(2.5, 7.25, flags_of(true, false));
        let (exhaustion, saturation, flags) = decode(&bytes).expect("a message we made");
        assert!((exhaustion - 2.5).abs() < 1e-6);
        assert!((saturation - 7.25).abs() < 1e-6);
        assert_eq!(flags, FLAG_REGENERATION);
    }

    #[test]
    fn the_flags_carry_the_rules() {
        let flags = flags_of(true, true);
        let state = state_of(&encode(0.0, 0.0, flags)).expect("a message we made");
        assert!(state.natural_regeneration);
        assert!(state.peaceful);
    }

    #[test]
    fn a_short_message_is_refused() {
        assert!(decode(&[0, 1, 2]).is_none());
        assert!(state_of(b"not ours").is_none());
    }
}
