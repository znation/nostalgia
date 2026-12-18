# Principles

Design principles this project holds — the codified answer to "what would a senior engineer on
this team always do." Every loop's prompt carries these; uphold them in everything you produce.
Only the director and steward roles may edit this file. Phrase new principles positively: state
what to do, not what to avoid. This list is a starting point: the director and steward own it
and will tune it to this project.

- Prefer the standard library over a new dependency.
- Keep each file focused on one responsibility, and small enough to read in one sitting.
- Every behavior change ships with a test.
- Keep the usage reference (`docs/usage.md`) current: a change to what the player shows or how a control behaves updates it in the same change.
- Small, complete, and correct beats big and half-done: one focused change per tick.
- Keep external integrations behind a narrow seam so a stub can stand in until the real service lands.
- Match the original pixel for pixel: when a change touches anything visible, compare it against the closest reference screenshot in `winamp-screenshots/` (indexed in `winamp-screenshots/README.md`) and reproduce its chrome, palette, bevels, layout, and geometry at this project's scale, so a scaled capture lines up with the reference except where nostalgia necessarily replaces a component — and replacements keep the classic chrome style.
- Bind every asynchronous result to the state that asked for it (an epoch, id, or generation), and apply it only while that state is current; drop a reply that arrives after its state was replaced.
