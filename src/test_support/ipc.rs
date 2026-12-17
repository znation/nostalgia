//! Command-to-message conversion for tests that drive the player from IPC
//! action commands.

use crate::ipc::Command;
use crate::ui::Message;

/// The player message an action command maps to.
///
/// [`Command::message`] returns an `Option` because the `NowPlaying` query
/// maps to `None` — it is answered through its own reply channel, never
/// queued. Every action variant maps to `Some`, so tests that drive the
/// player with an action command unwrap it here instead of repeating
/// `.message().expect(..)` at every site.
#[must_use]
pub(crate) fn command_message(command: Command) -> Message {
    command
        .message()
        .expect("action commands map to a player message")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn command_message_unwraps_the_messages_of_action_commands() {
        assert!(matches!(command_message(Command::Play), Message::Play));
        assert!(matches!(
            command_message(Command::FadeStop),
            Message::FadeOutAndStop
        ));
    }
}
