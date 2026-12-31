use adw::prelude::*;

use nvhvc_core::config::Settings;
use nvhvc_core::pipeline::Container;
use nvhvc_core::tools::{Overrides, Resolution, Tool, Toolset};
use nvhvc_core::uimodel;

/// Marked up as inline code, to match the WinUI chip.
const SAVE_AS_HINT: &str = "You can still switch it per file in the \
    <span font_family=\"monospace\" background=\"#808080\" background_alpha=\"20%\"> Save as </span> \
    dialog";

/// `on_default_container` fires when the default container changes. The wizard applies it to the
/// current run too, unless the user has picked an output file.
pub fn show(parent: &adw::ApplicationWindow, on_default_container: impl Fn(Container) + 'static) {
    let page = adw::PreferencesPage::new();

    let tools_group = adw::PreferencesGroup::builder()
        .title("External tools")
        .build();
    let settings = Settings::load();
    let toolset = Toolset::discover(&settings.tool_overrides);
    // Built before the tool rows: setting or clearing MP4Box's path unlocks or locks it.
    let container = container_row(&settings, &toolset, on_default_container);
    for (tool, resolution) in toolset.all() {
        tools_group.add(&tool_row(parent, tool, resolution, &container));
    }
    page.add(&tools_group);

    let output_group = adw::PreferencesGroup::builder().title("Output").build();
    output_group.add(&container);
    output_group.add(&suffix_row(parent, &settings));
    output_group.add(&folder_row(parent, &settings));
    page.add(&output_group);

    let dialog = adw::PreferencesDialog::new();
    dialog.set_title("Preferences");
    dialog.add(&page);
    dialog.present(Some(parent));
}

fn tool_row(
    window: &adw::ApplicationWindow,
    tool: Tool,
    resolution: &Resolution,
    container: &adw::ComboRow,
) -> adw::ActionRow {
    let row = adw::ActionRow::builder()
        .title(tool.label())
        .subtitle(status_subtitle(tool, resolution))
        .build();

    let dot = gtk::Box::new(gtk::Orientation::Horizontal, 0);
    dot.add_css_class("tool-dot");
    dot.set_valign(gtk::Align::Center);
    apply_dot(&dot, resolution);
    row.add_prefix(&dot);

    let edit = gtk::Button::from_icon_name("document-edit-symbolic");
    edit.add_css_class("flat");
    edit.set_valign(gtk::Align::Center);
    edit.set_tooltip_text(Some("Edit path"));
    row.add_suffix(&edit);
    row.set_activatable_widget(Some(&edit));

    {
        let window = window.clone();
        let row = row.clone();
        let dot = dot.clone();
        let container = container.clone();
        edit.connect_clicked(move |_| open_editor(&window, tool, &row, &dot, &container));
    }
    row
}

fn open_editor(
    window: &adw::ApplicationWindow,
    tool: Tool,
    row: &adw::ActionRow,
    dot: &gtk::Box,
    container: &adw::ComboRow,
) {
    let settings = Settings::load();
    let toolset = Toolset::discover(&settings.tool_overrides);
    // A saved path that doesn't resolve is still shown, so it can be corrected.
    let current = tool_override(&settings.tool_overrides, tool)
        .map(|p| p.display().to_string())
        .or_else(|| {
            toolset
                .resolution(tool)
                .path()
                .map(|p| p.display().to_string())
        })
        .unwrap_or_default();

    let entry = gtk::Entry::builder()
        .text(&current)
        .placeholder_text("/path/to/executable")
        .hexpand(true)
        .activates_default(true)
        .build();

    let dialog = adw::AlertDialog::new(
        Some(&format!("{} — custom executable", tool.label())),
        Some("Point at your own build, or leave empty to auto-detect."),
    );
    dialog.set_extra_child(Some(&entry));
    dialog.add_responses(&[("cancel", "Cancel"), ("set", "Set")]);
    dialog.set_response_appearance("set", adw::ResponseAppearance::Suggested);
    dialog.set_default_response(Some("set"));
    dialog.set_close_response("cancel");

    {
        let row = row.clone();
        let dot = dot.clone();
        let container = container.clone();
        let entry = entry.clone();
        dialog.connect_response(None, move |_, response| {
            if response != "set" {
                return;
            }
            let value = entry.text().trim().to_string();
            let mut settings = Settings::load();
            set_tool_override(&mut settings.tool_overrides, tool, &value);
            let _ = settings.save();
            let toolset = Toolset::discover(&settings.tool_overrides);
            let res = toolset.resolution(tool);
            row.set_subtitle(&status_subtitle(tool, res));
            apply_dot(&dot, res);
            sync_container_row(&container, &toolset);
        });
    }
    dialog.present(Some(window));
    entry.grab_focus();
}

/// Such as `"On PATH · /usr/bin/ffmpeg"`.
fn status_subtitle(tool: Tool, resolution: &Resolution) -> String {
    match resolution {
        Resolution::OnPath(p) => format!("On PATH · {}", p.display()),
        Resolution::Override(p) => format!("Custom path · {}", p.display()),
        Resolution::Fallback(p) => format!("Install dir · {}", p.display()),
        Resolution::OverrideMissing(p) => format!("Custom path not found · {}", p.display()),
        Resolution::NotFound => format!("Not found · {}", tool.install_hint()),
    }
}

fn apply_dot(dot: &gtk::Box, resolution: &Resolution) {
    for c in ["green", "blue", "purple", "red"] {
        dot.remove_css_class(c);
    }
    let class = match resolution {
        Resolution::OnPath(_) => "green",
        Resolution::Override(_) => "blue",
        Resolution::Fallback(_) => "purple",
        Resolution::OverrideMissing(_) | Resolution::NotFound => "red",
    };
    dot.add_css_class(class);
}

/// Saved on change. A file's container can still change in the Save as dialog.
fn container_row(
    settings: &Settings,
    toolset: &Toolset,
    on_change: impl Fn(Container) + 'static,
) -> adw::ComboRow {
    let labels: Vec<&str> = Container::ALL.iter().map(|c| c.label()).collect();
    let row = adw::ComboRow::builder()
        .title("Default output container")
        // AdwComboRow switches markup off, though a plain AdwActionRow has it on.
        .use_markup(true)
        .model(&gtk::StringList::new(&labels))
        .build();
    let current = Container::from_setting(settings.default_container.as_deref());
    row.set_selected(
        Container::ALL
            .iter()
            .position(|&c| c == current)
            .unwrap_or(0) as u32,
    );
    sync_container_row(&row, toolset);
    row.connect_selected_notify(move |row| {
        let Some(&container) = Container::ALL.get(row.selected() as usize) else {
            return;
        };
        let mut settings = Settings::load();
        settings.default_container = Some(container.as_setting().to_owned());
        let _ = settings.save();
        // Switching away from MP4 while MP4Box is missing locks the row.
        sync_container_row(row, &Toolset::discover(&settings.tool_overrides));
        on_change(container);
    });
    row
}

fn sync_container_row(row: &adw::ComboRow, toolset: &Toolset) {
    let current = Container::ALL
        .get(row.selected() as usize)
        .copied()
        .unwrap_or(Container::Mkv);
    row.set_sensitive(uimodel::container_pref_enabled(toolset, current));
    row.set_subtitle(uimodel::container_pref_note(toolset, current).unwrap_or(SAVE_AS_HINT));
}

fn suffix_subtitle(settings: &Settings) -> String {
    settings
        .default_output_suffix
        .as_deref()
        .filter(|s| !s.trim().is_empty())
        .unwrap_or(nvhvc_core::uimodel::DEFAULT_OUTPUT_SUFFIX)
        .to_owned()
}

/// The suffix goes between the encode's name and the extension.
fn suffix_row(window: &adw::ApplicationWindow, settings: &Settings) -> adw::ActionRow {
    let row = adw::ActionRow::builder()
        .title("Default output filename suffix")
        .subtitle(suffix_subtitle(settings))
        .build();
    let edit = gtk::Button::from_icon_name("document-edit-symbolic");
    edit.add_css_class("flat");
    edit.set_valign(gtk::Align::Center);
    edit.set_tooltip_text(Some("Edit suffix"));
    row.add_suffix(&edit);
    row.set_activatable_widget(Some(&edit));
    {
        let window = window.clone();
        let row = row.clone();
        edit.connect_clicked(move |_| open_suffix_editor(&window, &row));
    }
    row
}

fn open_suffix_editor(window: &adw::ApplicationWindow, row: &adw::ActionRow) {
    let settings = Settings::load();
    let current = settings.default_output_suffix.clone().unwrap_or_default();

    let entry = gtk::Entry::builder()
        .text(&current)
        .placeholder_text(nvhvc_core::uimodel::DEFAULT_OUTPUT_SUFFIX)
        .hexpand(true)
        .activates_default(true)
        .build();

    let dialog = adw::AlertDialog::new(
        Some("Default output filename suffix"),
        Some("Added to the encode's file name, before the extension. Leave empty for the default."),
    );
    dialog.set_extra_child(Some(&entry));
    dialog.add_responses(&[("cancel", "Cancel"), ("set", "Set")]);
    dialog.set_response_appearance("set", adw::ResponseAppearance::Suggested);
    dialog.set_default_response(Some("set"));
    dialog.set_close_response("cancel");
    {
        let row = row.clone();
        let entry = entry.clone();
        dialog.connect_response(None, move |_, response| {
            if response != "set" {
                return;
            }
            // Kept as typed, because a leading space matters in a suffix. Only a blank entry resets
            // it.
            let value = entry.text().to_string();
            let mut settings = Settings::load();
            settings.default_output_suffix = if value.trim().is_empty() {
                None
            } else {
                Some(value)
            };
            let _ = settings.save();
            row.set_subtitle(&suffix_subtitle(&settings));
        });
    }
    dialog.present(Some(window));
    entry.grab_focus();
}

fn folder_subtitle(settings: &Settings) -> String {
    settings
        .default_output_dir
        .as_ref()
        .filter(|d| !d.as_os_str().is_empty())
        .map(|d| d.display().to_string())
        .unwrap_or_else(|| "Same folder as the encode".to_owned())
}

/// Auto-named outputs go here. Empty is the encode's folder.
fn folder_row(window: &adw::ApplicationWindow, settings: &Settings) -> adw::ActionRow {
    let row = adw::ActionRow::builder()
        .title("Default output folder")
        .subtitle(folder_subtitle(settings))
        .build();
    let edit = gtk::Button::from_icon_name("document-edit-symbolic");
    edit.add_css_class("flat");
    edit.set_valign(gtk::Align::Center);
    edit.set_tooltip_text(Some("Edit folder"));
    row.add_suffix(&edit);
    row.set_activatable_widget(Some(&edit));
    {
        let window = window.clone();
        let row = row.clone();
        edit.connect_clicked(move |_| open_folder_editor(&window, &row));
    }
    row
}

fn open_folder_editor(window: &adw::ApplicationWindow, row: &adw::ActionRow) {
    let settings = Settings::load();
    let current = settings
        .default_output_dir
        .as_ref()
        .map(|d| d.display().to_string())
        .unwrap_or_default();

    let entry = gtk::Entry::builder()
        .text(&current)
        .placeholder_text("/path/to/output/folder")
        .hexpand(true)
        .activates_default(true)
        .build();
    let browse = gtk::Button::from_icon_name("folder-open-symbolic");
    browse.set_tooltip_text(Some("Browse…"));
    let box_ = gtk::Box::new(gtk::Orientation::Horizontal, 8);
    box_.append(&entry);
    box_.append(&browse);
    {
        let entry = entry.clone();
        let window = window.clone();
        browse.connect_clicked(move |_| {
            let entry = entry.clone();
            gtk::FileDialog::builder()
                .title("Choose the default output folder")
                .build()
                .select_folder(Some(&window), gtk::gio::Cancellable::NONE, move |result| {
                    if let Some(path) = result.ok().and_then(|f| f.path()) {
                        entry.set_text(&path.display().to_string());
                    }
                });
        });
    }

    let dialog = adw::AlertDialog::new(
        Some("Default output folder"),
        Some("Auto-named outputs are saved here. Leave empty to save next to the encode."),
    );
    dialog.set_extra_child(Some(&box_));
    dialog.add_responses(&[("cancel", "Cancel"), ("set", "Set")]);
    dialog.set_response_appearance("set", adw::ResponseAppearance::Suggested);
    dialog.set_default_response(Some("set"));
    dialog.set_close_response("cancel");
    {
        let row = row.clone();
        let entry = entry.clone();
        dialog.connect_response(None, move |_, response| {
            if response != "set" {
                return;
            }
            let value = entry.text().trim().to_string();
            let mut settings = Settings::load();
            settings.default_output_dir = if value.is_empty() {
                None
            } else {
                Some(std::path::PathBuf::from(value))
            };
            let _ = settings.save();
            row.set_subtitle(&folder_subtitle(&settings));
        });
    }
    dialog.present(Some(window));
    entry.grab_focus();
}

fn tool_override(overrides: &Overrides, tool: Tool) -> Option<std::path::PathBuf> {
    match tool {
        Tool::Ffmpeg => overrides.ffmpeg.clone(),
        Tool::Ffprobe => overrides.ffprobe.clone(),
        Tool::Mkvmerge => overrides.mkvmerge.clone(),
        Tool::Mkvextract => overrides.mkvextract.clone(),
        Tool::Mp4box => overrides.mp4box.clone(),
    }
}

/// An empty `value` clears it.
fn set_tool_override(overrides: &mut Overrides, tool: Tool, value: &str) {
    let path = if value.is_empty() {
        None
    } else {
        Some(std::path::PathBuf::from(value))
    };
    match tool {
        Tool::Ffmpeg => overrides.ffmpeg = path,
        Tool::Ffprobe => overrides.ffprobe = path,
        Tool::Mkvmerge => overrides.mkvmerge = path,
        Tool::Mkvextract => overrides.mkvextract = path,
        Tool::Mp4box => overrides.mp4box = path,
    }
}
