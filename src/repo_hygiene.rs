//! Repository-hygiene guards: no backup artifacts are committed, the `--help`
//! text, README.md and `docs/usage.md` stay in step with the CLI flags the
//! `src/cli` module accepts; README's Usage section stays a summary of
//! `docs/usage.md`, and `docs/invariants.md`
//! carries a bulleted `**Pinned by.**` list under every section, each entry
//! naming a test the file it cites defines.

#[cfg(test)]
mod artifacts;
#[cfg(test)]
mod cli_docs;
#[cfg(test)]
mod invariants;
