//! The App constructor (phase 147 split; L30).

use std::collections::HashMap;

use datacraft_core::core::Core;
use datacraft_core::port::StoragePort;

use super::{App, DatasheetUiState, DesignerUiState, DialogUiState, ShellUiState};
use super::{ToolWindowsUiState, form_edit, notices};

impl App {
    pub fn new(port: Box<dyn StoragePort>) -> Self {
        let core = Core::new(port);
        let snapshot = core.inspect();
        let active_ribbon_tab = Self::landing_tab(&snapshot);
        let shell = ShellUiState {
            open_path: String::new(),
            active_object_kind: None,
            active_ribbon_tab,
            backstage_page: crate::backstage::BackstagePage::default(),
            nav_sort: datacraft_core::nav::NavSortOrder::default(),
            nav_search: String::new(),
            nav_selection: Vec::new(),
            nav_anchor: None,
            group_draft: None,
            render_mode: crate::render_mode::RenderMode::default(),
            last_frame: None,
            window_title: "DataCraft".to_owned(),
            keytips: None,
            alt_down: false,
            notices: notices::NoticeLog::default(),
            notices_open: false,
            shortcuts_help_open: false,
            busy: crate::busy::BusyState::default(),
            sidecar_path: String::new(),
            new_database: crate::backstage::NewDatabaseDraft::default(),
            save_as_path: String::new(),
            convert_path: String::new(),
            save_as_encrypted: false,
            save_as_password: String::new(),
            change_password: String::new(),
            settings: crate::settings::Settings::default(),
            settings_path: None,
            position_rescued: false,
            exit_after_close: false,
            context_menu_request: None,
            grid_focus_armed: false,
        };
        let datasheet = DatasheetUiState {
            value_filter: None,
            find_replace: None,
            column_order: std::collections::HashMap::new(),
            row_windows: std::collections::HashMap::new(),
            rows: HashMap::new(),
            results: HashMap::new(),
            view_results: HashMap::new(),
            view_draft: None,
            record_cursor: HashMap::new(),
            selections: HashMap::new(),
            load_errors: HashMap::new(),
            filter_drafts: HashMap::new(),
            filter_row_drafts: HashMap::new(),
            filter_dialog: HashMap::new(),
            new_row: HashMap::new(),
            cell_edit: HashMap::new(),
            column_widths: HashMap::new(),
            frozen_columns: HashMap::new(),
            edit_buffers: HashMap::new(),
            cursor_slots: HashMap::new(),
            submission: None,
            fk_histories: HashMap::new(),
            count_results: HashMap::new(),
            count_pending: Vec::new(),
            count_menu_tab: None,
            filter_builder_drafts: HashMap::new(),
        };
        let designer = DesignerUiState {
            form_selection: HashMap::new(),
            control_content_drafts: HashMap::new(),
            property_drafts: HashMap::new(),
            field_drag: None,
            preview_page: HashMap::new(),
            previews: HashMap::new(),
            drags: HashMap::new(),
            form_record: HashMap::new(),
            form_edit: form_edit::FormEditState::default(),
            design_selection: HashMap::new(),
            design_new_field: HashMap::new(),
            design_new_kind: HashMap::new(),
            design_field_drafts: HashMap::new(),
            design_rename: HashMap::new(),
            relationship_draft: None,
            relationship_zoom: 1.0,
            relationship_selected: None,
        };
        let tools = ToolWindowsUiState {
            sql_text: "SELECT 1 AS one;".to_owned(),
            sql_explain: false,
            import_source: String::new(),
            import_table: String::new(),
            sql_error: None,
            expression_text: String::new(),
            expression_target: None,
            expression_context: None,
            expression_output: None,
            expression_error: None,
            sql_column_widths: Vec::new(),
            sql_selection: datacraft_core::selection::Selection::collapse(0, 0),
            value_viewer: HashMap::new(),
            value_editor: HashMap::new(),
            vba_search: String::new(),
            vba_analysis: None,
            vba_analysis_error: None,
            readiness_report: None,
            readiness_error: None,
            salvage_report: None,
            salvage_error: None,
            salvage_window_open: false,
        };
        let dialogs = DialogUiState {
            dialogs: Box::new(crate::dialogs::NativeDialogs::default()),
            clipboard: Box::new(crate::clipboard::SystemClipboard),
            pending_dialog: None,
            rename_draft: None,
            field_draft: None,
            password_prompt: None,
        };
        Self {
            core,
            snapshot,
            shell,
            datasheet,
            designer,
            tools,
            dialogs,
            print_host: None,
        }
    }
}
