use crate::{game::Game, packet::ToClientPacket};

impl Game {
    /// The packet that tells clients how much time is left in the current phase.
    pub fn phase_time_left_packet(&self) -> ToClientPacket {
        ToClientPacket::PhaseTimeLeft {
            seconds_left: self.phase_machine.time_remaining
                .map(|o|o.as_secs().try_into().expect("Phase time should be below 18 hours"))
        }
    }
}
