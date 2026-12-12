//! The state-backed settings snapshot: build it from [`AppState`] at save,
//! apply it at boot, and carry the state-owned resume/notes maps.

use super::*;

impl Settings {
    /// Build the persisted snapshot of `state`, reading its public flags and
    /// its getters for the private clamped values.
    #[must_use]
    pub fn from_state(state: &AppState) -> Self {
        Self::from_state_with_maps(
            state,
            state.resume_positions.clone(),
            Arc::new(state.notes.clone()),
        )
    }

    /// Build the same snapshot as [`Self::from_state`] but leave the two
    /// state-owned maps, [`Self::resume_positions`] and [`Self::notes`], empty.
    /// The persist path compares those maps by reference against the state and
    /// clones them onto the snapshot only when a save is actually due, so a
    /// message that changes nothing does not copy a note map that grows with
    /// the library. A caller that does save must fill them in.
    #[must_use]
    pub(crate) fn from_state_without_state_maps(state: &AppState) -> Self {
        Self::from_state_with_maps(state, BTreeMap::new(), Arc::new(BTreeMap::new()))
    }

    fn from_state_with_maps(
        state: &AppState,
        resume_positions: BTreeMap<String, u64>,
        notes: Arc<BTreeMap<String, String>>,
    ) -> Self {
        Self {
            volume: state.volume(),
            balance: state.balance(),
            current_track: state.current_track.clone(),
            repeat: state.repeat,
            shuffle: state.shuffle,
            manual_advance: state.manual_advance,
            eq_enabled: state.eq_enabled,
            eq_auto: state.eq_auto,
            eq_preamp: state.eq_preamp(),
            eq_bands: state.eq_bands(),
            eq_preset: state.eq_preset(),
            // Every remaining field is UI- or player-owned and deliberately
            // not read from `AppState`: the saved lists and played ids, the
            // readout mode, visualizer, panel and window choices, the title
            // format, keymap, fade length, skin, and last URL all start at
            // [`Self::default`]'s values, and `apply_to` leaves them alone.
            // The two state-owned maps are carried in explicitly.
            resume_positions,
            notes,
            ..Self::default()
        }
    }

    /// Restore this snapshot into `state`.
    ///
    /// The private values go through the state's clamped setters
    /// (`set_volume`, `set_balance`, `set_eq_preamp`, and `set_eq_band`), so a
    /// hand-edited file cannot push the state out of range. An applied preset
    /// is restored last through `apply_eq_preset`, after the per-band writes
    /// have cleared the selection. The AUTO flag and the last-played track id
    /// (`current_track`, held in [`AppState`]) are plain restored fields: the
    /// track comes back stopped with a blank elapsed readout.
    /// The UI-owned readout mode, visualizer
    /// choice, panel choices, always-on-top flag, shade mode, window
    /// position, browse list, and track-name format are deliberately left alone.
    pub fn apply_to(&self, state: &mut AppState) {
        state.set_volume(self.volume);
        state.set_balance(self.balance);
        state.current_track = self.current_track.clone();
        state.resume_positions = self.resume_positions.clone();
        state.notes = (*self.notes).clone();
        state.repeat = self.repeat;
        state.shuffle = self.shuffle;
        state.manual_advance = self.manual_advance;
        state.eq_enabled = self.eq_enabled;
        state.eq_auto = self.eq_auto;
        state.set_eq_preamp(self.eq_preamp);
        for (band, gain) in self.eq_bands.iter().enumerate() {
            state.set_eq_band(band, *gain);
        }
        if let Some(preset) = self.eq_preset {
            state.apply_eq_preset(preset);
        }
        // The saved customs deliberately apply nothing: the applied curve
        // comes back through the `eq_preamp`/`eq_band_*` lines above, and the
        // list only re-feeds the pick list through the player's restored
        // value (`adopt_saved_settings`), exactly like the UI-owned flags
        // `apply_to` leaves alone.
    }

    /// The saved resume positions, keyed by song id, in id order. Held in
    /// [`AppState`] like the last-played track, so the snapshot carries it
    /// straight through [`Self::from_state`] and [`Self::apply_to`] restores
    /// it into the next launch's state; the player reads it back to assert
    /// what the save wrote.
    #[must_use]
    pub fn resume_positions(&self) -> &BTreeMap<String, u64> {
        &self.resume_positions
    }

    /// The user's per-song notes, keyed by song id, in id order. Held in
    /// [`AppState`] like the resume positions, so the snapshot carries the
    /// whole map straight through [`Self::from_state`] and [`Self::apply_to`]
    /// restores it into the next launch's state; the File info panel reads it
    /// for its `Notes:` line and its `Edit note` box.
    #[must_use]
    pub fn notes(&self) -> &BTreeMap<String, String> {
        &self.notes
    }

    /// Set the state-owned resume positions on a snapshot built by
    /// [`Self::from_state_without_state_maps`], which leaves them empty until
    /// a save is due.
    pub(crate) fn set_resume_positions(&mut self, positions: BTreeMap<String, u64>) {
        self.resume_positions = positions;
    }

    /// Set the state-owned notes on a snapshot built by
    /// [`Self::from_state_without_state_maps`], which leaves them empty until
    /// a save is due. Accepts the shared map as well as a fresh one, so a save
    /// whose notes did not change can hand over [`Self::take_notes`]'s clone
    /// instead of copying every note.
    pub(crate) fn set_notes(&mut self, notes: impl Into<Arc<BTreeMap<String, String>>>) {
        self.notes = notes.into();
    }

    /// Move the resume map out of this snapshot. The notes map is shared, so
    /// [`Self::take_notes`] clones that handle rather than its contents.
    ///
    /// The persist path calls these when the saved maps already equal the
    /// state's, so the new snapshot can take the values instead of cloning
    /// the state's maps. A later save replaces this snapshot wholesale, so
    /// leaving the resume map empty here is not observable.
    pub(crate) fn take_resume_positions(&mut self) -> BTreeMap<String, u64> {
        std::mem::take(&mut self.resume_positions)
    }

    /// The shared notes map for the new snapshot, when it already matches the
    /// state's. Cloning the `Arc` is O(1), so a resume-position save with
    /// unchanged notes copies no note text.
    pub(crate) fn take_notes(&mut self) -> Arc<BTreeMap<String, String>> {
        Arc::clone(&self.notes)
    }
}
