//! The remote-control command subscription: the messages the running
//! player's socket listener (`crate::ipc`) parsed, delivered into iced.
//!
//! iced's event feed carries window and keyboard events only, so the
//! listener's std channel is bridged onto a futures channel by one named
//! thread, the same shape as the timers in [`super::ticks`]. The subscription
//! is always on while the listener is running; the bridge waits for a command
//! rather than waking on a timer, so an idle player does no work.

use std::io;
use std::sync::{Arc, Mutex, mpsc::Receiver};

use iced::futures::{SinkExt, StreamExt, channel::mpsc};

use crate::ui::Message;

/// The thread name a panic in the bridge is attributed to.
const COMMAND_THREAD_NAME: &str = "nostalgia-ipc-commands";

/// The report for a command bridge thread that could not start: it names the
/// cause and what the user loses — commands from remote-control clients — so a
/// client whose commands never take effect is diagnosable instead of
/// mysterious. Pure, so the report contract is testable without capturing
/// stderr.
pub(super) fn command_thread_failure_report(error: &io::Error) -> String {
    format!(
        "remote control is off: the command thread could not start: {error}; \
         remote commands will not reach the player"
    )
}

/// The subscription that delivers each command the listener parsed as its
/// mapped [`Message`].
///
/// The identity is a constant: the listener's channel is the same source for
/// the app's whole life, so an update that leaves it running must not rebuild
/// the stream (and the bridge that drains it).
pub(super) fn remote_commands(
    receiver: Arc<Mutex<Receiver<Message>>>,
) -> iced::Subscription<Message> {
    iced::advanced::subscription::from_recipe(RemoteCommands { receiver })
}

struct RemoteCommands {
    receiver: Arc<Mutex<Receiver<Message>>>,
}

impl iced::advanced::subscription::Recipe for RemoteCommands {
    type Output = Message;

    fn hash(&self, state: &mut iced::advanced::subscription::Hasher) {
        use std::hash::Hash;
        "nostalgia-remote-commands".hash(state);
    }

    fn stream(
        self: Box<Self>,
        _input: iced::advanced::subscription::EventStream,
    ) -> iced::futures::stream::BoxStream<'static, Self::Output> {
        let receiver = self.receiver;
        let (mut sender, stream) = mpsc::channel(16);
        let work = Box::new(move || {
            loop {
                // Recover a poisoned lock: the only code that holds it is a
                // `recv` on this same bridge, which cannot corrupt a guarded
                // value, so a panic elsewhere must not silently end commands.
                let command = match receiver.lock() {
                    Ok(guard) => guard.recv(),
                    Err(poisoned) => poisoned.into_inner().recv(),
                };
                let Ok(message) = command else {
                    break;
                };
                // Blocking here backpressures the listener instead of dropping
                // a user's command when the UI is briefly behind; a closed
                // receiver means the subscription ended.
                if iced::futures::executor::block_on(sender.send(message)).is_err() {
                    break;
                }
            }
        });
        if let Err(error) = crate::threads::spawn_named(COMMAND_THREAD_NAME, work) {
            eprintln!("{}", command_thread_failure_report(&error));
        }
        stream.boxed()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_refused_command_thread_names_the_cause_and_the_lost_commands() {
        let report = command_thread_failure_report(&std::io::Error::other("no threads left"));

        assert!(
            report.contains("no threads left"),
            "the report must name the cause, got: {report}"
        );
        assert!(
            report.contains("will not reach the player"),
            "the report must say what is lost, got: {report}"
        );
    }

    #[test]
    fn a_queued_command_arrives_as_its_message() {
        use iced::futures::executor::block_on;

        let (sender, receiver) = std::sync::mpsc::channel();
        let subscription = remote_commands(Arc::new(Mutex::new(receiver)));
        let recipe = iced::advanced::subscription::into_recipes(subscription).remove(0);
        let mut stream = recipe.stream(Box::pin(iced::futures::stream::empty()));

        sender
            .send(Message::NextTrack)
            .expect("the bridge should still be listening");
        assert!(matches!(
            block_on(iced::futures::StreamExt::next(&mut stream)),
            Some(Message::NextTrack)
        ));
    }
}
