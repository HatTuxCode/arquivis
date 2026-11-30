// SPDX-License-Identifier: MIT

//! The system disk row of the sidebar, with its used and total space.

use std::{path::Path, rc::Rc, time::Duration};

use gtk::{gio, glib, prelude::*};

use crate::model::Location;

use super::{SidebarState, drive_ops, sidebar::PlaceNavigation, sidebar_rows::sidebar_button};

#[cfg(test)]
mod tests;

pub(super) const USAGE_CLASS: &str = "sidebar-usage";
const REFRESH: Duration = Duration::from_secs(30);
const GIGABYTE: u64 = 1_000_000_000;
const TERABYTE: u64 = 1_000 * GIGABYTE;

/// Used and total space in one unit, such as "178/789 GB".
fn usage_text(total: u64, available: u64) -> String {
    let used = total.saturating_sub(available);
    let (unit, pattern) = if total >= 10 * TERABYTE {
        (TERABYTE, "%{size} TB")
    } else {
        (GIGABYTE, "%{size} GB")
    };
    let rounded = |bytes: u64| bytes.saturating_add(unit / 2) / unit;
    let size = format!("{}/{}", rounded(used), rounded(total));
    rust_i18n::t!(pattern, size = size).into_owned()
}

fn usage_details(total: u64, available: u64) -> String {
    [
        ("Used", total.saturating_sub(available)),
        ("Free", available),
        ("Capacity", total),
    ]
    .map(|(label, bytes)| {
        format!(
            "{}: {}",
            crate::i18n::tr(label),
            crate::i18n::file_size(bytes)
        )
    })
    .join("\n")
}

fn refresh(label: &gtk::Label) {
    let label = label.downgrade();
    glib::spawn_future_local(async move {
        let usage = gio::spawn_blocking(|| drive_ops::usage_for_path(Path::new("/"))).await;
        let Some(label) = label.upgrade() else {
            return;
        };
        match usage.ok().flatten() {
            Some((total, available)) => {
                label.set_text(&usage_text(total, available));
                label.set_tooltip_text(Some(&usage_details(total, available)));
            }
            None => label.set_text(""),
        }
    });
}

impl SidebarState {
    pub(super) fn append_system_disk(self: &Rc<Self>) {
        let row = sidebar_button(crate::assets::icons::HARD_DRIVE, &crate::i18n::tr("System"));
        let location = Location::local("/");
        crate::ui::accessibility::set_description(&row, Some(&location.display_path()));
        self.bind_place_row(&row, location, PlaceNavigation::Validate);
        if let Some(content) = row.child().and_downcast::<gtk::Box>() {
            let usage = gtk::Label::new(None);
            usage.add_css_class(USAGE_CLASS);
            content.append(&usage);
            refresh(&usage);
            usage.connect_map(refresh);
            let weak = usage.downgrade();
            glib::timeout_add_local(REFRESH, move || match weak.upgrade() {
                Some(usage) => {
                    if usage.is_mapped() {
                        refresh(&usage);
                    }
                    glib::ControlFlow::Continue
                }
                None => glib::ControlFlow::Break,
            });
        }
        self.append_sidebar_row(&row);
    }
}
