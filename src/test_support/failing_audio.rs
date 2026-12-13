//! The refusing `AudioOutput` fake and the commands it refuses.
//!
//! A test picks one of the constructors, which names the backend commands
//! that must fail, and the fake accepts every other command.

use std::sync::atomic::{AtomicUsize, Ordering};
use std::time::Duration;

use crate::apple_music::AppleMusicError;
use crate::audio::{AudioOutput, EqSnapshot};

/// The commands an [`AudioOutput`] fake refuses, so a test can name the
/// backend failure it drives.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(crate) enum FailingCommand {
    /// `play`.
    Play,
    /// `preload`.
    Preload,
    /// `pause`, `resume`, and `stop`. The three transport commands share one
    /// counter, because a test that drives them wants one total.
    Transport,
    /// `set_volume`.
    Volume,
    /// `set_balance`.
    Balance,
    /// `seek_by`.
    Seek,
    /// `set_equalizer`.
    Equalizer,
    /// `set_output_device`.
    Device,
}

/// An [`AudioOutput`] that refuses the commands a test names and accepts the
/// rest, so a test can pin that the service propagates the backend's error.
///
/// The `apple_music` and `ui` suites each need a backend that fails one
/// command — a play, a preload, a seek, the volume and balance forwards, the
/// equalizer forward, and the transport commands — and each of those fakes implemented
/// every [`AudioOutput`] method to accept the commands it did not fail.
/// One fake serves all of them here: a constructor names the commands it
/// refuses, and the per-command counters let a test prove its arm reached the
/// failing backend instead of skipping the forward, and that the other arm
/// stayed untouched.
#[derive(Debug)]
pub(crate) struct FailingAudio {
    /// The commands this fake refuses; every other command succeeds.
    failing: Vec<FailingCommand>,
    play_attempts: AtomicUsize,
    preload_attempts: AtomicUsize,
    transport_attempts: AtomicUsize,
    volume_attempts: AtomicUsize,
    balance_attempts: AtomicUsize,
    seek_attempts: AtomicUsize,
    equalizer_attempts: AtomicUsize,
    device_attempts: AtomicUsize,
}

impl FailingAudio {
    /// A fake whose `play` fails, so a test can pin that the service
    /// propagates the backend's error.
    pub(crate) fn failing_play() -> Self {
        Self::refusing(&[FailingCommand::Play])
    }

    /// A fake whose `preload` fails, so a test can pin that the UI logs a
    /// backend that cannot accept the advisory preload and leaves the
    /// committed play untouched.
    pub(crate) fn failing_preload() -> Self {
        Self::refusing(&[FailingCommand::Preload])
    }

    /// A fake whose `seek_by` fails, so a test can pin that the service
    /// propagates the backend's error and the UI logs it without scheduling
    /// work.
    pub(crate) fn failing_seek() -> Self {
        Self::refusing(&[FailingCommand::Seek])
    }

    /// A fake whose volume and balance commands fail, so a UI test can pin
    /// that each update arm logs the backend's error and still commits its
    /// state mutation.
    pub(crate) fn failing_volume_and_balance() -> Self {
        Self::refusing(&[FailingCommand::Volume, FailingCommand::Balance])
    }

    /// A fake whose equalizer command fails, so a UI test can pin that the
    /// equalizer update arm logs the backend's error and still commits its
    /// state mutation.
    pub(crate) fn failing_equalizer() -> Self {
        Self::refusing(&[FailingCommand::Equalizer])
    }

    /// A fake whose device pick fails, so a UI test can pin that a refused
    /// pick keeps the old device and draws the backend's error as its note.
    pub(crate) fn failing_device() -> Self {
        Self::refusing(&[FailingCommand::Device])
    }

    /// A fake whose pause, resume, and stop commands fail along with absolute
    /// seeks, so a UI test can reach a loaded preview and then drive each
    /// transport arm through `loading::transport_into`'s error branch —
    /// including Play's restart, which seeks rather than resuming.
    pub(crate) fn failing_transport_and_seek() -> Self {
        Self::refusing(&[FailingCommand::Transport, FailingCommand::Seek])
    }

    /// A fake that refuses exactly the commands in `commands`.
    fn refusing(commands: &[FailingCommand]) -> Self {
        Self {
            failing: commands.to_vec(),
            play_attempts: AtomicUsize::new(0),
            preload_attempts: AtomicUsize::new(0),
            transport_attempts: AtomicUsize::new(0),
            volume_attempts: AtomicUsize::new(0),
            balance_attempts: AtomicUsize::new(0),
            seek_attempts: AtomicUsize::new(0),
            equalizer_attempts: AtomicUsize::new(0),
            device_attempts: AtomicUsize::new(0),
        }
    }

    /// How many times the backend refused `command`. Only refusals are
    /// counted, so a command this fake accepts always reads zero.
    pub(crate) fn attempts(&self, command: FailingCommand) -> usize {
        self.counter(command).load(Ordering::SeqCst)
    }

    /// The counter that records the refusals of `command`.
    fn counter(&self, command: FailingCommand) -> &AtomicUsize {
        match command {
            FailingCommand::Play => &self.play_attempts,
            FailingCommand::Preload => &self.preload_attempts,
            FailingCommand::Transport => &self.transport_attempts,
            FailingCommand::Volume => &self.volume_attempts,
            FailingCommand::Balance => &self.balance_attempts,
            FailingCommand::Seek => &self.seek_attempts,
            FailingCommand::Equalizer => &self.equalizer_attempts,
            FailingCommand::Device => &self.device_attempts,
        }
    }

    /// Refuses `command` when this fake fails it, counting the refusal; the
    /// commands it does not fail succeed.
    fn attempt(&self, command: FailingCommand) -> Result<(), AppleMusicError> {
        if !self.failing.contains(&command) {
            return Ok(());
        }
        self.counter(command).fetch_add(1, Ordering::SeqCst);
        Err(AppleMusicError::new("the audio device is gone"))
    }
}

impl AudioOutput for FailingAudio {
    fn play(&self, _url: &str) -> Result<(), AppleMusicError> {
        self.attempt(FailingCommand::Play)
    }

    fn preload(&self, _url: &str) -> Result<(), AppleMusicError> {
        self.attempt(FailingCommand::Preload)
    }

    fn pause(&self) -> Result<(), AppleMusicError> {
        self.attempt(FailingCommand::Transport)
    }

    fn resume(&self) -> Result<(), AppleMusicError> {
        self.attempt(FailingCommand::Transport)
    }

    fn stop(&self) -> Result<(), AppleMusicError> {
        self.attempt(FailingCommand::Transport)
    }

    fn set_volume(&self, _volume: f32) -> Result<(), AppleMusicError> {
        self.attempt(FailingCommand::Volume)
    }

    fn set_balance(&self, _balance: f32) -> Result<(), AppleMusicError> {
        self.attempt(FailingCommand::Balance)
    }

    fn seek_by(&self, _offset_secs: i64) -> Result<(), AppleMusicError> {
        self.attempt(FailingCommand::Seek)
    }

    fn seek_to(&self, _position: Duration) -> Result<(), AppleMusicError> {
        self.attempt(FailingCommand::Seek)
    }

    fn set_equalizer(&self, _equalizer: EqSnapshot) -> Result<(), AppleMusicError> {
        self.attempt(FailingCommand::Equalizer)
    }

    fn set_output_device(&self, _name: &str) -> Result<(), AppleMusicError> {
        self.attempt(FailingCommand::Device)
    }
}
