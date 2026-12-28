use crate::backend::{self, AiTool, AiToolStatus, StudioMcpReadiness};
use crate::components::command_dialog::show_command_dialog;
use crate::localization::{tr, translatable};
use crate::state::AppState;
use adw::prelude::*;
use gtk::glib;

const WHAT_IT_DOES: &str = translatable(
    "Lets an AI tool see and change the place you have open in Studio. In Studio, open the Assistant, then its settings, and turn on Studio as an MCP server. Only connect tools you trust.",
);

pub fn ai_tools_group(state: &AppState) -> adw::PreferencesGroup {
    let group = adw::PreferencesGroup::builder()
        .title(tr("AI tools (MCP)"))
        .build();
    let mut rows: Vec<gtk::Widget> = AiTool::ALL
        .into_iter()
        .map(|tool| ai_tool_row(state, tool).upcast())
        .collect();
    rows.push(other_tools_row(state).upcast());
    for row in &rows {
        group.add(row);
    }

    let show_readiness = glib::clone!(
        #[weak]
        group,
        move |state: &AppState| {
            let readiness = backend::studio_mcp_readiness(state);
            group.set_description(Some(match readiness {
                StudioMcpReadiness::NeedsStudio => tr("Install Roblox Studio first."),
                StudioMcpReadiness::NeedsNewerRosemary => {
                    tr("This needs a newer Rosemary. Update it, then come back here.")
                }
                StudioMcpReadiness::Ready => tr(WHAT_IT_DOES),
            }));
            for row in &rows {
                row.set_sensitive(readiness == StudioMcpReadiness::Ready);
            }
        }
    );
    state.follow_properties(
        &[
            "studio-installed",
            "studio-runner",
            "rosemary-installed",
            "busy",
        ],
        show_readiness,
    );
    group
}

fn ai_tool_row(state: &AppState, tool: AiTool) -> adw::ActionRow {
    let row = adw::ActionRow::builder().title(tool.name()).build();
    let button = gtk::Button::builder().valign(gtk::Align::Center).build();
    button.set_visible(false);
    row.add_suffix(&button);
    button.connect_clicked(glib::clone!(
        #[strong]
        state,
        #[weak]
        row,
        move |button| {
            let connects = !button.has_css_class("destructive-action");
            button.set_sensitive(false);
            backend::change_ai_tool(
                &state,
                tool,
                connects,
                glib::clone!(
                    #[weak]
                    row,
                    #[weak]
                    button,
                    move || look_up(&row, &button, tool)
                ),
            );
        }
    ));
    row.connect_map(glib::clone!(
        #[weak]
        button,
        move |row| look_up(row, &button, tool)
    ));
    row
}

fn look_up(row: &adw::ActionRow, button: &gtk::Button, tool: AiTool) {
    backend::look_up_ai_tool(
        tool,
        glib::clone!(
            #[weak]
            row,
            #[weak]
            button,
            move |status| {
                let connected = status == AiToolStatus::Connected;
                row.set_subtitle(match status {
                    AiToolStatus::NotInstalled => tr("Not found on this computer"),
                    AiToolStatus::Available => tr("Not connected to Studio"),
                    AiToolStatus::Connected => tr("Connected to Studio"),
                });
                button.set_label(if connected {
                    tr("Disconnect")
                } else {
                    tr("Connect")
                });
                button.set_css_classes(if connected {
                    &["destructive-action"]
                } else {
                    &[]
                });
                button.set_visible(status != AiToolStatus::NotInstalled);
                button.set_sensitive(true);
            }
        ),
    );
}

fn other_tools_row(state: &AppState) -> adw::ActionRow {
    let row = adw::ActionRow::builder()
        .title(tr("Other tools"))
        .subtitle(tr(
            "Cursor, Gemini CLI, Windsurf and others that read MCP settings",
        ))
        .build();
    let button = gtk::Button::builder()
        .label(tr("Show settings"))
        .valign(gtk::Align::Center)
        .build();
    button.connect_clicked(glib::clone!(
        #[strong]
        state,
        move |button| match backend::studio_mcp_settings() {
            Ok(settings) => show_command_dialog(
                button,
                tr("Settings for your AI tool"),
                tr("Paste this into the tool's MCP settings, then restart it with Studio open:"),
                &settings,
            ),
            Err(error) => state.report_error(&format!("{error:#}")),
        }
    ));
    row.add_suffix(&button);
    row
}
