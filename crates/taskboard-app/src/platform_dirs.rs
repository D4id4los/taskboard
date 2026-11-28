// SPDX-License-Identifier: AGPL-3.0-only

//! The test-sandbox platform-dirs seam (#1561): the crate's
//! platform-homed directory reads go through [`data_dir`],
//! [`config_dir`], and [`document_dir`] instead of `dirs::` directly,
//! so a sandboxed test can redirect the whole home tree on *every*
//! platform. The direct `dirs` calls honour the XDG vars the test
//! helpers plant on Linux only — on macOS and Windows a sandboxed
//! boot would mint device identity and the db default in the
//! operator's real home.
//!
//! Resolution order: when the sandbox sentinel
//! ([`crate::config::SANDBOX_SENTINEL_ENV`]) is armed **and**
//! [`SANDBOX_HOME_ENV`] names an absolute path, the read returns the
//! platform-shaped directory under the override — the mapping mirrors
//! what `dirs` would have built from the real home. Otherwise the
//! read passes through to `dirs::` untouched: outside the test
//! helpers both envs are unset and the seam is byte-identical to the
//! direct `dirs` call. Absence mirrors too — a platform where `dirs`
//! resolves nothing keeps resolving nothing under the override.
//!
//! Evidence basis for the per-platform mappings: the `dirs` 6.0
//! documentation tables — data/config dirs: macOS
//! `$HOME/Library/Application Support`, Windows
//! `{FOLDERID_RoamingAppData}` (`AppData/Roaming`); document dir:
//! macOS/Windows `$HOME/Documents` / `{FOLDERID_Documents}`; Linux:
//! the XDG layout (`.local/share`, `.config`, `XDG_DOCUMENTS_DIR`,
//! defaulting to `Documents`). Linux is verified on the development
//! box; **macOS and Windows cannot be executed there** — their
//! mappings rest on those tables plus the pure core's truth tables.
//! Unlike `#[cfg(target_os = …)]` arms (which a foreign build alone
//! can even parse), the mappings are total matches over the
//! [`PlatformLayout`] enum, so all three compile and their truth
//! tables run on every host; a foreign-target compile smoke, when a
//! toolchain exists, closes the last gap.

use std::path::{Path, PathBuf};

/// The test-sandbox home override (`TASKBOARD_TEST_SANDBOX_HOME`).
/// Conventions shared with [`crate::config::SANDBOX_SENTINEL_ENV`]:
/// the `TASKBOARD_` prefix, and presence-semantics only under the
/// sentinel — the seam consults this variable *after* the sentinel is
/// armed, so production (neither env set) can never enter the
/// override arm. The value must be absolute; a relative value is
/// ignored, never resolved (documented leniency: an ambiguous
/// override must not invent a home-relative path).
pub(crate) const SANDBOX_HOME_ENV: &str = "TASKBOARD_TEST_SANDBOX_HOME";

/// The platform families whose `dirs` layouts the seam mirrors. A
/// parameter of the pure core so every platform's truth table runs on
/// the development host.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum PlatformLayout {
    /// The XDG layout (`.local/share`, `.config`, `Documents`).
    Linux,
    /// The `Library` layout (`Library/Application Support`,
    /// `Documents`).
    MacOS,
    /// The known-folder layout (`AppData/Roaming`, `Documents`).
    Windows,
}

/// Which home-derived directory a mapping names.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum DirKind {
    /// `dirs::data_dir`'s table row.
    Data,
    /// `dirs::config_dir`'s table row.
    Config,
    /// `dirs::document_dir`'s table row.
    Document,
}

/// The compile-time platform as a [`PlatformLayout`] (a `cfg!`
/// constant — every branch compiles everywhere, so no arm hides a
/// foreign-only typo).
#[must_use]
fn current_platform() -> PlatformLayout {
    if cfg!(target_os = "macos") {
        PlatformLayout::MacOS
    } else if cfg!(windows) {
        PlatformLayout::Windows
    } else {
        PlatformLayout::Linux
    }
}

/// The layout mapping (plan D6): the platform-shaped path `dirs`
/// would build from a home at `override_home`. Total match — each
/// row is one `dirs` documentation table lifted verbatim.
#[must_use]
fn shaped(platform: PlatformLayout, kind: DirKind, override_home: &Path) -> PathBuf {
    match kind {
        // The three platforms' document rows coincide (`dirs` docs:
        // Linux's XDG default, macOS `$HOME/Documents`, Windows
        // `{FOLDERID_Documents}`), so one row carries them all.
        DirKind::Document => override_home.join("Documents"),
        DirKind::Config => match platform {
            PlatformLayout::Linux => override_home.join(".config"),
            PlatformLayout::MacOS => override_home.join("Library/Application Support"),
            PlatformLayout::Windows => override_home.join("AppData/Roaming"),
        },
        DirKind::Data => match platform {
            PlatformLayout::Linux => override_home.join(".local/share"),
            PlatformLayout::MacOS => override_home.join("Library/Application Support"),
            PlatformLayout::Windows => override_home.join("AppData/Roaming"),
        },
    }
}

/// The pure core (the `sandbox_real_home_refusal` precedent):
/// `Some(mapped)` when the sentinel is armed and the override is an
/// absolute path — the platform-shaped directory under the override.
/// `None` passthrough when unarmed, when the override is missing or
/// relative (ignored, never resolved), or when `dirs` itself would
/// resolve nothing on this platform (absence mirrors).
#[must_use]
fn sandbox_dir_override(
    platform: PlatformLayout,
    kind: DirKind,
    sentinel_armed: bool,
    override_home: Option<&Path>,
    real_dir: Option<&Path>,
) -> Option<PathBuf> {
    if !sentinel_armed {
        return None;
    }
    let override_home = override_home?;
    if !override_home.is_absolute() {
        return None;
    }
    real_dir?;
    Some(shaped(platform, kind, override_home))
}

/// The seam's read side: consult the sentinel + override before the
/// `dirs` resolver; the `dirs` result passes through when the
/// override arm does not fire.
macro_rules! seam_read {
    ($dirs_fn:ident, $kind:expr) => {{
        let real = dirs::$dirs_fn();
        let override_home = std::env::var_os(SANDBOX_HOME_ENV).map(PathBuf::from);
        let sandboxed = std::env::var_os(crate::config::SANDBOX_SENTINEL_ENV).is_some();
        sandbox_dir_override(
            current_platform(),
            $kind,
            sandboxed,
            override_home.as_deref(),
            real.as_deref(),
        )
        .or(real)
    }};
}

/// `dirs::data_dir` behind the sandbox seam — see the module docs.
#[must_use]
pub(crate) fn data_dir() -> Option<PathBuf> {
    seam_read!(data_dir, DirKind::Data)
}

/// `dirs::config_dir` behind the sandbox seam — see the module docs.
#[must_use]
pub(crate) fn config_dir() -> Option<PathBuf> {
    seam_read!(config_dir, DirKind::Config)
}

/// `dirs::document_dir` behind the sandbox seam — see the module
/// docs.
#[must_use]
pub(crate) fn document_dir() -> Option<PathBuf> {
    seam_read!(document_dir, DirKind::Document)
}

#[cfg(test)]
mod tests {
    use super::*;

    // ---- the truth table (plan D6): injected inputs, all three
    // platform arms exercised on the development host --------------

    #[test]
    fn unarmed_passthrough_is_none() {
        let home = Path::new("/var/tmp/sandbox");
        for platform in [
            PlatformLayout::Linux,
            PlatformLayout::MacOS,
            PlatformLayout::Windows,
        ] {
            assert_eq!(
                sandbox_dir_override(
                    platform,
                    DirKind::Data,
                    false,
                    Some(home),
                    Some(Path::new("/home/operator/.local/share")),
                ),
                None,
                "an unarmed sentinel never maps"
            );
        }
    }

    #[test]
    fn armed_without_an_override_is_none() {
        for platform in [
            PlatformLayout::Linux,
            PlatformLayout::MacOS,
            PlatformLayout::Windows,
        ] {
            assert_eq!(
                sandbox_dir_override(platform, DirKind::Data, true, None, Some(Path::new("/x"))),
                None,
                "no override env, no mapping"
            );
        }
    }

    #[test]
    fn a_relative_override_is_ignored_not_resolved() {
        assert_eq!(
            sandbox_dir_override(
                PlatformLayout::Linux,
                DirKind::Data,
                true,
                Some(Path::new("relative/sandbox")),
                Some(Path::new("/x")),
            ),
            None,
            "documented leniency: a relative override never invents a home"
        );
    }

    #[test]
    fn absence_mirrors_the_platforms_dirs_result() {
        assert_eq!(
            sandbox_dir_override(
                PlatformLayout::Linux,
                DirKind::Document,
                true,
                Some(Path::new("/var/tmp/sandbox")),
                None,
            ),
            None,
            "a platform without the dir keeps none under the override"
        );
    }

    #[test]
    fn the_linux_mapping_is_the_xdg_layout() {
        let home = Path::new("/var/tmp/sandbox");
        assert_eq!(
            sandbox_dir_override(
                PlatformLayout::Linux,
                DirKind::Data,
                true,
                Some(home),
                Some(Path::new("/x")),
            )
            .as_deref(),
            Some(Path::new("/var/tmp/sandbox/.local/share"))
        );
        assert_eq!(
            sandbox_dir_override(
                PlatformLayout::Linux,
                DirKind::Config,
                true,
                Some(home),
                Some(Path::new("/x")),
            )
            .as_deref(),
            Some(Path::new("/var/tmp/sandbox/.config"))
        );
        assert_eq!(
            sandbox_dir_override(
                PlatformLayout::Linux,
                DirKind::Document,
                true,
                Some(home),
                Some(Path::new("/x")),
            )
            .as_deref(),
            Some(Path::new("/var/tmp/sandbox/Documents"))
        );
    }

    /// The macOS mapping rests on the `dirs` 6.0 documentation table
    /// (data/config = `Library/Application Support`, document =
    /// `Documents`); the platform cannot be executed on the
    /// development box.
    #[test]
    fn the_macos_mapping_is_the_library_layout() {
        let home = Path::new("/var/tmp/sandbox");
        for kind in [DirKind::Data, DirKind::Config] {
            assert_eq!(
                sandbox_dir_override(
                    PlatformLayout::MacOS,
                    kind,
                    true,
                    Some(home),
                    Some(Path::new("/x")),
                )
                .as_deref(),
                Some(Path::new("/var/tmp/sandbox/Library/Application Support"))
            );
        }
        assert_eq!(
            sandbox_dir_override(
                PlatformLayout::MacOS,
                DirKind::Document,
                true,
                Some(home),
                Some(Path::new("/x")),
            )
            .as_deref(),
            Some(Path::new("/var/tmp/sandbox/Documents"))
        );
    }

    /// The Windows mapping rests on the `dirs` 6.0 documentation
    /// table (data/config = `{FOLDERID_RoamingAppData}`, document =
    /// `{FOLDERID_Documents}`); the platform cannot be executed on
    /// the development box.
    #[test]
    fn the_windows_mapping_is_the_roaming_layout() {
        let home = Path::new("/var/tmp/sandbox");
        for kind in [DirKind::Data, DirKind::Config] {
            assert_eq!(
                sandbox_dir_override(
                    PlatformLayout::Windows,
                    kind,
                    true,
                    Some(home),
                    Some(Path::new("/x")),
                )
                .as_deref(),
                Some(Path::new("/var/tmp/sandbox/AppData/Roaming"))
            );
        }
        assert_eq!(
            sandbox_dir_override(
                PlatformLayout::Windows,
                DirKind::Document,
                true,
                Some(home),
                Some(Path::new("/x")),
            )
            .as_deref(),
            Some(Path::new("/var/tmp/sandbox/Documents"))
        );
    }
}
