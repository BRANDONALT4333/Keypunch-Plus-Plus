/* application.rs
 *
 * SPDX-FileCopyrightText: © 2024 Brage Fuglseth <bragefuglseth@gnome.org>
 * SPDX-License-Identifier: GPL-3.0-or-later
 *
 * This program is free software: you can redistribute it and/or modify
 * it under the terms of the GNU General Public License as published by
 * the Free Software Foundation, either version 3 of the License, or
 * (at your option) any later version.
 *
 * This program is distributed in the hope that it will be useful,
 * but WITHOUT ANY WARRANTY; without even the implied warranty of
 * MERCHANTABILITY or FITNESS FOR A PARTICULAR PURPOSE.  See the
 * GNU General Public License for more details.
 *
 * You should have received a copy of the GNU General Public License
 * along with this program.  If not, see <https://www.gnu.org/licenses/>.
 */

use crate::config::{APP_ID, BASE_PATH};
use crate::discord_rpc::RpcWrapper;
use adw::subclass::prelude::*;
use gtk::prelude::*;
use gtk::{gio, glib};
use std::cell::OnceCell;

use crate::widgets::KpWindow;

mod imp {
    use super::*;

    #[derive(Default)]
    pub struct KpApplication {
        pub settings: OnceCell<gio::Settings>,
        pub discord_rpc: RpcWrapper,
    }

    #[glib::object_subclass]
    impl ObjectSubclass for KpApplication {
        const NAME: &'static str = "KpApplication";
        type Type = super::KpApplication;
        type ParentType = adw::Application;
    }

    impl ObjectImpl for KpApplication {
        fn constructed(&self) {
            self.parent_constructed();
            let obj = self.obj();
            obj.set_resource_base_path(Some(BASE_PATH));

            obj.setup_gactions();
            obj.setup_shortcuts();
        }
    }

    impl ApplicationImpl for KpApplication {
        fn startup(&self) {
            self.parent_startup();
            self.obj().setup_color_scheme();
        }

        // We connect to the activate callback to create a window when the application
        // has been launched. Additionally, this callback notifies us when the user
        // tries to launch a "second instance" of the application. When they try
        // to do that, we'll just present any existing window.
        fn activate(&self) {
            let application = self.obj();
            // Get the current window or create one if necessary
            let window = application.active_window().unwrap_or_else(|| {
                let window = KpWindow::new(&*application);
                window.upcast()
            });

            // Ask the window manager/compositor to present the window
            window.present();
        }
    }

    impl GtkApplicationImpl for KpApplication {}
    impl AdwApplicationImpl for KpApplication {}
}

glib::wrapper! {
    pub struct KpApplication(ObjectSubclass<imp::KpApplication>)
        @extends gio::Application, gtk::Application, adw::Application,
        @implements gio::ActionGroup, gio::ActionMap;
}

impl KpApplication {
    pub fn new(application_id: &str, flags: &gio::ApplicationFlags) -> Self {
        glib::Object::builder()
            .property("application-id", application_id)
            .property("flags", flags)
            .build()
    }

    fn setup_gactions(&self) {
        let actions = [
            gio::ActionEntry::builder("quit")
                .activate(move |app: &Self, _, _| app.quit())
                .build(),
            gio::ActionEntry::builder("preferences")
                .activate(move |app: &Self, _, _| {
                    crate::preferences::show_preferences(app);
                })
                .build(),
        ];

        self.add_action_entries(actions);

        let text_language_action = self.settings().create_action("text-language");

        self.add_action(&text_language_action);
    }

    fn setup_shortcuts(&self) {
        const SHORTCUTS: &[(&str, &str)] = &[
            ("shortcut-text-language", "win.text-language-dialog"),
            ("shortcut-cancel-test", "win.cancel-test"),
            ("shortcut-close-window", "window.close"),
            ("shortcut-quit", "app.quit"),
        ];

        for &(key, action) in SHORTCUTS {
            let accelerator = self.settings().string(key);
            self.set_accels_for_action(action, &[accelerator.as_str()]);

            self.settings().connect_changed(
                Some(key),
                glib::clone!(
                    #[weak(rename_to = app)]
                    self,
                    move |settings, _| {
                        let accelerator = settings.string(key);
                        app.set_accels_for_action(action, &[accelerator.as_str()]);
                    }
                ),
            );
        }
    }

    fn setup_color_scheme(&self) {
        fn apply(settings: &gio::Settings) {
            let scheme = match settings.string("color-scheme").as_str() {
                "light" => adw::ColorScheme::ForceLight,
                "dark" => adw::ColorScheme::ForceDark,
                _ => adw::ColorScheme::Default,
            };
            adw::StyleManager::default().set_color_scheme(scheme);
        }

        apply(self.settings());
        self.settings()
            .connect_changed(Some("color-scheme"), |settings, _| {
                apply(settings);
            });
    }

    pub fn settings(&self) -> &gio::Settings {
        self.imp()
            .settings
            .get_or_init(|| gio::Settings::new(APP_ID))
    }

    pub fn discord_rpc(&self) -> &RpcWrapper {
        &self.imp().discord_rpc
    }
}
