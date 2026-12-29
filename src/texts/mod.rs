//! Every text that the user sees, in every language. A language that lacks one doesn't compile.

mod de;
mod en;
mod es;
mod fr;
mod ja;

use crate::engine::convert::Target;
use crate::engine::error::Error;
use crate::engine::keys::TITLE_KEY;
use crate::engine::monitor::Step;
use crate::engine::scan::Obstacle;
use serde::{Deserialize, Serialize};
use std::io;

#[derive(Clone, Copy, PartialEq, Eq, Debug, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Language {
    English,
    German,
    French,
    Spanish,
    Japanese,
}

impl Language {
    pub const ALL: [Self; 5] = [Self::English, Self::German, Self::French, Self::Spanish, Self::Japanese];

    pub fn texts(self) -> &'static Texts {
        match self {
            Self::English => &en::TEXTS,
            Self::German => &de::TEXTS,
            Self::French => &fr::TEXTS,
            Self::Spanish => &es::TEXTS,
            Self::Japanese => &ja::TEXTS,
        }
    }

    /// The name of the language in itself.
    pub fn name(self) -> &'static str {
        match self {
            Self::English => "English",
            Self::German => "Deutsch",
            Self::French => "Français",
            Self::Spanish => "Español",
            Self::Japanese => "日本語",
        }
    }

    /// From a tag like `de-AT`. English for all others.
    pub fn from_tag(tag: &str) -> Self {
        match tag.split(['-', '_']).next().unwrap_or_default().to_ascii_lowercase().as_str() {
            "de" => Self::German,
            "fr" => Self::French,
            "es" => Self::Spanish,
            "ja" => Self::Japanese,
            _ => Self::English,
        }
    }

    /// For the texts that GPUI Kit brings along.
    pub fn tag(self) -> &'static str {
        match self {
            Self::English => "en",
            Self::German => "de",
            Self::French => "fr",
            Self::Spanish => "es",
            Self::Japanese => "ja",
        }
    }

    /// Languages of a game's name and icon, best first.
    pub fn of_games(self) -> &'static [&'static str] {
        match self {
            Self::English => &["AmericanEnglish", "BritishEnglish"],
            Self::German => &["German", "BritishEnglish", "AmericanEnglish"],
            Self::French => &["French", "CanadianFrench", "BritishEnglish", "AmericanEnglish"],
            Self::Spanish => &["Spanish", "LatinAmericanSpanish", "BritishEnglish", "AmericanEnglish"],
            Self::Japanese => &["Japanese", "AmericanEnglish"],
        }
    }
}

/// A text with a name, a version or the like in it.
pub type With = fn(&str) -> String;
pub type WithTwo = fn(&str, &str) -> String;
pub type Count = fn(usize) -> String;

pub struct Texts {
    // The sidebar.
    pub extract: &'static str,
    pub convert: &'static str,
    pub firmware: &'static str,
    pub settings: &'static str,

    // Lists of files.
    pub drop_files: &'static str,
    pub drop_folder_or_nx: &'static str,
    pub drop_folder_or_nup: &'static str,
    pub drop_hint_extract: &'static str,
    pub drop_hint_packages: &'static str,
    pub drop_hint_folder: &'static str,
    pub choose_files: &'static str,
    pub choose_folder: &'static str,
    pub remove_all: &'static str,
    pub remove_file: With,
    pub undo: &'static str,
    /// How many files are on a list, and how many were just taken off it.
    pub file_count: Count,
    pub files_removed: Count,
    /// The same for a list that has folders on it, too.
    pub item_count: Count,
    pub items_removed: Count,
    /// Why nothing can be started.
    pub nothing_usable: &'static str,
    pub reading_files: &'static str,
    pub filter_packages: &'static str,
    pub filter_keys: &'static str,

    // Extracting.
    pub game: &'static str,
    pub update: With,
    pub dlc: Count,
    pub version: With,
    pub not_used: &'static str,
    pub same_file: &'static str,
    pub nx_as_a_whole: &'static str,
    pub what_to_extract: &'static str,
    /// Why nothing can be started: nothing of it is chosen.
    pub choose_a_part: &'static str,
    pub part_exefs: &'static str,
    pub part_romfs: &'static str,
    pub part_control: &'static str,
    pub part_dlc: &'static str,
    pub not_in_files: &'static str,
    pub game_missing: &'static str,
    pub key_missing: With,
    pub title_key_missing: With,
    pub start_extract: &'static str,
    /// Name, publisher, version and title ID in `info.txt`.
    pub info_labels: [&'static str; 4],

    // The output folder.
    pub save_to: &'static str,
    pub change: &'static str,
    /// Where nothing is chosen yet that could be changed.
    pub choose: &'static str,
    pub space: WithTwo,
    pub free: With,
    pub too_little_space: WithTwo,

    // Converting.
    pub convert_to: &'static str,
    pub about_nsp: &'static str,
    pub about_nsz: &'static str,
    pub about_nup: &'static str,
    pub about_nx: &'static str,
    pub level: &'static str,
    pub level_hint: &'static str,
    pub becomes: With,
    pub replaces: With,
    /// After a job, when its result is there.
    pub replaces_again: With,
    pub checking: &'static str,
    pub start_convert: &'static str,

    // Lowering the firmware.
    pub firmware_about: &'static str,
    pub firmware_signature: &'static str,
    pub firmware_crash: &'static str,
    pub firmware_untested: &'static str,
    pub firmware_target: &'static str,
    pub nothing_to_choose: &'static str,
    pub firmware_no_keys: &'static str,
    pub lower_required: &'static str,
    pub lower_required_hint: &'static str,
    pub start_lower: &'static str,

    // Keys and settings.
    pub no_keys_title: &'static str,
    pub no_keys_text: &'static str,
    pub open_settings: &'static str,
    pub keys: &'static str,
    pub keys_hint: &'static str,
    pub keys_up_to: With,
    pub keys_useless: &'static str,
    pub keys_not_chosen: &'static str,
    pub title_keys_optional: &'static str,
    pub title_key_count: Count,
    pub file_gone: &'static str,
    pub choose_file: With,
    pub forget_file: With,
    pub file_forgotten: With,
    pub language: &'static str,
    pub appearance: &'static str,
    pub as_system: &'static str,
    pub light: &'static str,
    pub dark: &'static str,
    pub motion: &'static str,
    pub on: &'static str,
    pub off: &'static str,
    /// What is written on the key.
    pub ctrl: &'static str,

    // Updates.
    pub updates: &'static str,
    pub updates_automatic: &'static str,
    pub updates_automatic_hint: &'static str,
    pub updates_check: &'static str,
    pub updates_none: &'static str,
    pub updates_available: With,
    pub updates_install: &'static str,
    pub updates_installing: &'static str,
    /// Below the version, before somebody clicks.
    pub updates_restarts: &'static str,
    pub updates_news: &'static str,
    pub updates_page: &'static str,
    pub updates_offline: &'static str,
    pub updates_untrusted: &'static str,
    pub updates_no_access: &'static str,
    pub updates_no_start: &'static str,

    // The running job.
    pub starting: &'static str,
    pub step_reading: With,
    pub step_unpacking: With,
    pub step_extracting: With,
    pub step_copying: With,
    pub step_compressing: With,
    pub step_packing: With,
    pub step_verifying: With,
    pub progress: &'static str,
    pub cancel: &'static str,
    pub cancelling: &'static str,
    pub show_log: &'static str,
    pub hide_log: &'static str,
    pub wrote: With,
    pub done: &'static str,
    pub done_with_problems: Count,
    pub failed: With,
    pub cancelled: &'static str,
    pub cancelled_extract: &'static str,
    pub more_problems: Count,
    pub open_folder: &'static str,
    pub close: &'static str,
    pub busy: &'static str,

    // Closing the window during a job.
    pub quit_title: &'static str,
    pub quit_text: &'static str,
    pub quit_confirm: &'static str,
    pub quit_keep: &'static str,

    // What can go wrong.
    pub disk_full: &'static str,
    pub not_found: &'static str,
    pub access_denied: &'static str,
    pub in_use: &'static str,
    pub system_error: With,
    pub damaged: &'static str,
    pub unknown_file: &'static str,
    pub unsupported: &'static str,
    pub unreadable: &'static str,
    pub bad_key_file: &'static str,
    pub no_keys: &'static str,
    pub nothing_inside: &'static str,
    pub nothing_written: &'static str,
    pub update_needs_game: &'static str,
    pub part_missing: With,
    pub more_programs: &'static str,
    pub unsafe_name: &'static str,
    pub same_name: &'static str,
    pub output_inside_input: &'static str,
    pub not_enough_space: WithTwo,
    pub title_id_missing: &'static str,
    pub output_folder: WithTwo,
    pub packages_only: &'static str,
    pub no_version: With,
    pub is_input: &'static str,
    pub wrong_input: &'static str,
    pub nxformat: With,
    pub internal: &'static str,

    pub mac: MacTexts,

    pub decimal_mark: char,
    /// Kilobytes, megabytes, gigabytes and terabytes.
    pub size_units: [&'static str; 4],
}

/// "1 file" or "2 files".
fn counted(count: usize, one: &str, many: &str) -> String {
    format!("{count}\u{A0}{}", if count == 1 { one } else { many })
}

/// Where the Mac says it in its own way: English titles have capitals, and three dots stand for another question.
pub struct MacTexts {
    pub add_files: &'static str,
    pub add_folder: &'static str,
    pub choose: &'static str,
    pub change: &'static str,
    pub remove: &'static str,
    pub remove_all: &'static str,
    pub create_copy: &'static str,
    pub drop_files: &'static str,
    pub show_in_finder: &'static str,
    pub show_log: &'static str,
    pub hide_log: &'static str,
    pub open_settings: &'static str,
    pub quit_confirm: &'static str,
    pub quit_keep: &'static str,
    pub check_for_updates: &'static str,
    pub help: &'static str,
    /// Instead of "The system doesn't allow access".
    pub access: &'static str,
}

impl Texts {
    /// "Ctrl+O", as it is written on the keys.
    pub fn with_ctrl(&self, key: &str) -> String {
        format!("{}+{key}", self.ctrl)
    }

    pub fn error(&self, error: &Error) -> String {
        match error {
            Error::Cancelled => self.cancelled.into(),
            Error::DiskFull => self.disk_full.into(),
            Error::Io(error) => self.io_error(error),
            Error::Damaged(_) => self.damaged.into(),
            Error::UnknownFile => self.unknown_file.into(),
            Error::Unsupported(_) => self.unsupported.into(),
            Error::MissingKey(name) => self.missing_key(name),
            Error::Unreadable => self.unreadable.into(),
            Error::BadKeyFile => self.bad_key_file.into(),
            Error::NoKeys => self.no_keys.into(),
            Error::NothingInside => self.nothing_inside.into(),
            Error::NothingWritten => self.nothing_written.into(),
            Error::GameMissing => self.update_needs_game.into(),
            Error::PartMissing(id) => (self.part_missing)(id),
            Error::MorePrograms => self.more_programs.into(),
            Error::UnsafeName(_) => self.unsafe_name.into(),
            Error::SameName(_) => self.same_name.into(),
            Error::OutputInsideInput => self.output_inside_input.into(),
            Error::NotEnoughSpace { needed, free } => (self.not_enough_space)(&self.size(*needed), &self.size(*free)),
            Error::TitleIdMissing => self.title_id_missing.into(),
            Error::OutputFolder { path, reason } => (self.output_folder)(path, &self.error(reason)),
            Error::PackagesOnly => self.packages_only.into(),
            Error::NoVersion(name) => (self.no_version)(name),
            Error::IsInput => self.is_input.into(),
            Error::WrongInput => self.wrong_input.into(),
            Error::Nxformat(message) => (self.nxformat)(message),
            Error::Internal => self.internal.into(),
        }
    }

    fn io_error(&self, error: &io::Error) -> String {
        match (error.kind(), error.raw_os_error()) {
            (_, Some(number)) if crate::system::IN_USE.contains(&number) => self.in_use.into(),
            (io::ErrorKind::NotFound, _) => self.not_found.into(),
            (io::ErrorKind::PermissionDenied | io::ErrorKind::ReadOnlyFilesystem, _) => self.access_denied.into(),
            _ => (self.system_error)(&error.to_string()),
        }
    }

    fn missing_key(&self, name: &str) -> String {
        match name.strip_prefix(TITLE_KEY) {
            Some(rights) => (self.title_key_missing)(rights),
            None => (self.key_missing)(name),
        }
    }

    pub fn obstacle(&self, obstacle: &Obstacle) -> String {
        match obstacle {
            Obstacle::NotInFiles => self.not_in_files.into(),
            Obstacle::GameMissing => self.game_missing.into(),
            Obstacle::MissingKey(name) => self.missing_key(name),
        }
    }

    pub fn step(&self, step: &Step) -> String {
        match step {
            Step::Reading(name) => (self.step_reading)(name),
            Step::Unpacking(name) => (self.step_unpacking)(name),
            Step::Extracting(name) => (self.step_extracting)(name),
            Step::Copying(name) => (self.step_copying)(name),
            Step::Compressing(name) => (self.step_compressing)(name),
            Step::Packing(name) => (self.step_packing)(name),
            Step::Verifying(name) => (self.step_verifying)(name),
        }
    }

    pub fn about_target(&self, target: Target) -> &'static str {
        match target {
            Target::Nsp => self.about_nsp,
            Target::Nsz { .. } => self.about_nsz,
            Target::Nup => self.about_nup,
            Target::Nx => self.about_nx,
        }
    }

    /// How much is needed and free. Nothing if the disk doesn't say.
    pub fn space_line(&self, needed: Option<u64>, free: Option<u64>) -> Option<String> {
        let free_text = self.size(free?);
        Some(match needed {
            Some(needed) if Some(needed) > free => (self.too_little_space)(&self.size(needed), &free_text),
            Some(needed) => (self.space)(&self.size(needed), &free_text),
            None => (self.free)(&free_text),
        })
    }

    /// Three digits are enough to compare, and the Explorer of Windows counts in 1024, too.
    pub fn size(&self, bytes: u64) -> String {
        let mut value = bytes as f64 / 1024.0;
        let mut unit = 0;
        while value >= 999.5 && unit + 1 < self.size_units.len() {
            value /= 1024.0;
            unit += 1;
        }
        let digits = if unit == 0 || value >= 99.95 { 0 } else { 1 };
        let number = format!("{:.digits$}", if unit == 0 { value.ceil() } else { value });
        format!("{}\u{A0}{}", number.replace('.', &self.decimal_mark.to_string()), self.size_units[unit])
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn sizes_are_short() {
        let english = Language::English.texts();
        let of = |bytes| english.size(bytes).replace('\u{A0}', " ");
        assert_eq!(of(0), "0 KB");
        assert_eq!(of(1), "1 KB");
        assert_eq!(of(1_500_000), "1.4 MB");
        assert_eq!(of(16_629_738_764), "15.5 GB");
        assert_eq!(of(999 << 30), "999 GB");
        assert_eq!(of(2 << 40), "2.0 TB");
        assert_eq!(Language::German.texts().size(1_500_000), "1,4\u{A0}MB");
        assert_eq!(Language::French.texts().size(1_500_000), "1,4\u{A0}Mo");
    }

    #[test]
    fn a_number_that_means_a_file_in_use_does_so_only_on_windows() {
        let texts = Language::English.texts();
        let is_in_use = |number| texts.error(&Error::Io(io::Error::from_raw_os_error(number))) == texts.in_use;
        assert_eq!([is_in_use(32), is_in_use(33)], [cfg!(windows); 2]);
    }

    #[test]
    fn languages_come_from_tags() {
        assert_eq!(Language::from_tag("de-AT"), Language::German);
        assert_eq!(Language::from_tag("ja"), Language::Japanese);
        assert_eq!(Language::from_tag("de_AT.UTF-8"), Language::German);
        assert_eq!(Language::from_tag("C.UTF-8"), Language::English);
        assert_eq!(Language::from_tag("pt-BR"), Language::English);
        assert_eq!(Language::from_tag(""), Language::English);
    }

    #[test]
    fn names_end_up_in_the_texts() {
        for language in Language::ALL {
            let texts = language.texts();
            let with = [
                texts.remove_file,
                texts.update,
                texts.version,
                texts.key_missing,
                texts.title_key_missing,
                texts.free,
                texts.becomes,
                texts.replaces,
                texts.replaces_again,
                texts.keys_up_to,
                texts.updates_available,
                texts.choose_file,
                texts.forget_file,
                texts.file_forgotten,
                texts.step_reading,
                texts.step_unpacking,
                texts.step_extracting,
                texts.step_copying,
                texts.step_compressing,
                texts.step_packing,
                texts.step_verifying,
                texts.wrote,
                texts.failed,
                texts.system_error,
                texts.part_missing,
                texts.no_version,
                texts.nxformat,
            ];
            assert!(with.iter().all(|text| text("NAME").contains("NAME")), "{language:?}");
            for text in [texts.space, texts.too_little_space, texts.not_enough_space, texts.output_folder] {
                let text = text("ONE", "TWO");
                assert!(text.contains("ONE") && text.contains("TWO"), "{language:?}: {text}");
            }
            for text in [
                texts.dlc,
                texts.title_key_count,
                texts.done_with_problems,
                texts.more_problems,
                texts.file_count,
                texts.files_removed,
                texts.item_count,
                texts.items_removed,
            ] {
                assert!([1, 2, 7].iter().all(|n| text(*n).contains(&n.to_string())), "{language:?}");
            }
        }
    }
}
