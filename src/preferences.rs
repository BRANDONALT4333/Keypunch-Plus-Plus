/* preferences.rs
 *
 * SPDX-License-Identifier: GPL-3.0-or-later
 */

use crate::application::KpApplication;
use crate::settings;
use adw::prelude::*;
use gettextrs::gettext;
use gtk::{gdk, gio, glib};

const SHORTCUTS: &[(&str, &str)] = &[
    ("shortcut-text-language", "Text Language"),
    ("shortcut-cancel-test", "Cancel Test"),
    ("shortcut-close-window", "Close Window"),
    ("shortcut-quit", "Quit"),
];

pub fn show_preferences(app: &KpApplication) {
    let settings = app.settings().clone();
    let dialog = adw::PreferencesDialog::builder()
        .title(gettext("Preferences"))
        .build();
    let page = adw::PreferencesPage::new();
    dialog.add(&page);

    let appearance_group = adw::PreferencesGroup::builder()
        .title(gettext("Appearance"))
        .description(gettext("Choose the appearance used by Keypunch++."))
        .build();
    page.add(&appearance_group);

    let theme_names = [gettext("System"), gettext("Light"), gettext("Dark")];
    let theme_model =
        gtk::StringList::new(&theme_names.iter().map(String::as_str).collect::<Vec<_>>());
    let theme_row = adw::ComboRow::builder()
        .title(gettext("Theme"))
        .subtitle(gettext("Light is the standard white theme"))
        .model(&theme_model)
        .build();
    settings::bind_combo_row_selected(
        &settings,
        &theme_row,
        "color-scheme",
        settings::COLOR_SCHEME_VALUES,
    );
    appearance_group.add(&theme_row);

    let shortcuts_group = adw::PreferencesGroup::builder()
        .title(gettext("Keyboard Shortcuts"))
        .description(gettext(
            "Select a shortcut, then press the new key combination. Changes are saved automatically.",
        ))
        .build();
    page.add(&shortcuts_group);

    for &(key, title) in SHORTCUTS {
        add_shortcut_row(&shortcuts_group, &settings, key, &gettext(title));
    }

    let reset_row = adw::ActionRow::builder()
        .title(gettext("Reset Shortcuts"))
        .subtitle(gettext("Restore all keyboard shortcuts to their defaults"))
        .build();
    let reset_button = gtk::Button::builder()
        .label(gettext("Reset"))
        .valign(gtk::Align::Center)
        .build();
    reset_button.add_css_class("destructive-action");
    reset_button.connect_clicked(glib::clone!(
        #[strong]
        settings,
        move |_| {
            for &(key, _) in SHORTCUTS {
                settings.reset(key);
            }
        }
    ));
    reset_row.add_suffix(&reset_button);
    reset_row.set_activatable_widget(Some(&reset_button));
    shortcuts_group.add(&reset_row);

    dialog.present(app.active_window().as_ref());
}

fn add_shortcut_row(
    group: &adw::PreferencesGroup,
    settings: &gio::Settings,
    key: &'static str,
    title: &str,
) {
    let row = adw::ActionRow::builder().title(title).build();
    let shortcut_label = gtk::ShortcutLabel::builder()
        .accelerator(settings.string(key))
        .build();
    let button = gtk::Button::builder()
        .child(&shortcut_label)
        .valign(gtk::Align::Center)
        .tooltip_text(gettext("Press a new keyboard shortcut"))
        .build();

    settings.connect_changed(
        Some(key),
        glib::clone!(
            #[weak]
            shortcut_label,
            move |settings, _| {
                shortcut_label.set_accelerator(&settings.string(key));
            }
        ),
    );

    let key_controller = gtk::EventControllerKey::new();
    key_controller.connect_key_pressed(glib::clone!(
        #[strong]
        settings,
        move |_, keyval, _, state| {
            if is_modifier(keyval) {
                return glib::Propagation::Proceed;
            }

            let state = state & gtk::accelerator_get_default_mod_mask();
            if !gtk::accelerator_valid(keyval, state) {
                return glib::Propagation::Proceed;
            }

            let accelerator = gtk::accelerator_name(keyval, state);
            if settings.set_string(key, &accelerator).is_err() {
                return glib::Propagation::Proceed;
            }

            glib::Propagation::Stop
        }
    ));
    button.add_controller(key_controller);
    row.add_suffix(&button);
    row.set_activatable_widget(Some(&button));
    group.add(&row);
}

fn is_modifier(key: gdk::Key) -> bool {
    matches!(
        key,
        gdk::Key::Shift_L
            | gdk::Key::Shift_R
            | gdk::Key::Control_L
            | gdk::Key::Control_R
            | gdk::Key::Alt_L
            | gdk::Key::Alt_R
            | gdk::Key::Super_L
            | gdk::Key::Super_R
            | gdk::Key::Meta_L
            | gdk::Key::Meta_R
            | gdk::Key::ISO_Level3_Shift
    )
}
