//! The texts without data in them, for Swift, which has none of its own.

use cartlift::texts::Texts;

macro_rules! labels {
    ($($name:ident)*; $($mac:ident)*) => {
        /// Every fixed text of the Mac app in the language of the user.
        #[derive(uniffi::Record, Clone, Debug)]
        pub struct Labels {
            $(pub $name: String,)*
            $(pub $mac: String,)*
        }

        impl From<&Texts> for Labels {
            fn from(texts: &Texts) -> Self {
                Self {
                    $($name: texts.$name.into(),)*
                    $($mac: texts.mac.$mac.into(),)*
                }
            }
        }
    };
}

labels! {
    extract convert firmware
    drop_folder_or_nx drop_folder_or_nup drop_hint_extract drop_hint_packages drop_hint_folder reading_files
    what_to_extract save_to
    convert_to about_nsp about_nsz about_nup about_nx level level_hint checking
    firmware_about firmware_signature firmware_crash firmware_untested firmware_target nothing_to_choose firmware_no_keys
    lower_required lower_required_hint
    no_keys_title no_keys_text keys keys_hint
    starting progress cancel cancelling close busy
    quit_title quit_text
    updates updates_automatic updates_automatic_hint;
    add_files add_folder choose change remove remove_all create_copy drop_files show_in_finder show_log hide_log open_settings
    quit_confirm quit_keep check_for_updates help access
}
