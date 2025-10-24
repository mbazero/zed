use collections::HashMap;
use editor::scroll::Autoscroll;
use gpui::{
    actions, App, AppContext as _, AsyncWindowContext, Context, DismissEvent, Entity, EventEmitter, FocusHandle,
    Focusable, InteractiveElement, IntoElement, ParentElement, Pixels, Render, Styled,
    Task, WeakEntity, Window, div, uniform_list, UniformListScrollHandle, px,
};
use language;
use lsp::CallHierarchyItem;
use menu::{SelectNext, SelectPrevious};
use project::Project;
use text::{self, ToPoint};
use ui::{
    h_flex, v_flex, ActiveTheme, FluentBuilder, Icon, IconName, IconSize, Label, LabelCommon,
    ListItem, Toggleable,
};
use workspace::{
    Workspace,
    dock::{DockPosition, Panel, PanelEvent},
};

actions!(
    call_hierarchy_panel,
    [
        /// Toggles focus on the call hierarchy panel.
        ToggleFocus,
        /// Expands the selected entry to show its children.
        ExpandSelectedEntry,
        /// Collapses the selected entry.
        CollapseSelectedEntry,
        /// Opens the selected entry in the editor.
        OpenSelectedEntry,
    ]
);

const CALL_HIERARCHY_PANEL_KEY: &str = "CallHierarchyPanel";

#[derive(Debug, Clone, PartialEq, Eq, Hash)]
enum HierarchyKind {
    Incoming,
    Outgoing,
}

#[derive(Debug, Clone)]
struct HierarchyEntry {
    item: CallHierarchyItem,
    kind: HierarchyKind,
    depth: usize,
    parent_index: Option<usize>,
    is_expanded: bool,
    /// Indices of child entries in the flat list
    children: Vec<usize>,
    /// Whether we've loaded the children for this entry
    children_loaded: bool,
    /// The language server that provided this item
    server_id: language::LanguageServerId,
}

pub struct CallHierarchyPanel {
    project: Entity<Project>,
    workspace: WeakEntity<Workspace>,
    width: Option<Pixels>,
    focus_handle: FocusHandle,
    scroll_handle: UniformListScrollHandle,

    /// The root item for this call hierarchy
    root_item: Option<CallHierarchyItem>,

    /// Flat list of all entries for rendering
    entries: Vec<HierarchyEntry>,

    /// Currently selected entry index
    selected_entry: Option<usize>,

    /// Pending LSP requests
    pending_requests: HashMap<usize, Task<Option<()>>>,

    _subscriptions: Vec<gpui::Subscription>,
}

impl CallHierarchyPanel {
    pub fn new(workspace: &Workspace, _window: &mut Window, cx: &mut Context<Workspace>) -> Entity<Self> {
        let project = workspace.project().clone();
        let workspace_handle = workspace.weak_handle();

        cx.new(|cx: &mut Context<Self>| {
            let focus_handle = cx.focus_handle();
            let scroll_handle = UniformListScrollHandle::new();

            Self {
                project,
                workspace: workspace_handle,
                width: None,
                focus_handle,
                scroll_handle,
                root_item: None,
                entries: Vec::new(),
                selected_entry: None,
                pending_requests: HashMap::default(),
                _subscriptions: Vec::new(),
            }
        })
    }

    pub fn load_hierarchy(&mut self, item: CallHierarchyItem, server_id: language::LanguageServerId, cx: &mut Context<Self>) {
        self.root_item = Some(item.clone());
        self.entries.clear();
        self.selected_entry = None;

        // Create root entry with both incoming and outgoing sections
        let incoming_root = HierarchyEntry {
            item: item.clone(),
            kind: HierarchyKind::Incoming,
            depth: 0,
            parent_index: None,
            is_expanded: false,
            children: Vec::new(),
            children_loaded: false,
            server_id,
        };

        let outgoing_root = HierarchyEntry {
            item,
            kind: HierarchyKind::Outgoing,
            depth: 0,
            parent_index: None,
            is_expanded: false,
            children: Vec::new(),
            children_loaded: false,
            server_id,
        };

        self.entries.push(incoming_root);
        self.entries.push(outgoing_root);

        cx.notify();
    }

    fn toggle_expand_entry(&mut self, index: usize, window: &mut Window, cx: &mut Context<Self>) {
        if index >= self.entries.len() {
            return;
        }

        let entry = &mut self.entries[index];

        if entry.is_expanded {
            // Collapse: remove children from the flat list
            self.collapse_entry(index, cx);
        } else {
            // Expand: load children if not loaded, then add to flat list
            if !entry.children_loaded {
                self.load_children(index, window, cx);
            } else {
                self.expand_entry(index, cx);
            }
        }
    }

    fn collapse_entry(&mut self, index: usize, cx: &mut Context<Self>) {
        let entry = &mut self.entries[index];
        entry.is_expanded = false;

        // Remove all descendants from the flat list
        let children = entry.children.clone();
        for &child_index in children.iter().rev() {
            if child_index < self.entries.len() {
                // Recursively collapse children
                self.collapse_entry(child_index, cx);
                self.entries.remove(child_index);
            }
        }

        // Update indices after removal
        self.update_indices_after_removal(index, children.len());
        self.entries[index].children.clear();

        cx.notify();
    }

    fn expand_entry(&mut self, index: usize, cx: &mut Context<Self>) {
        self.entries[index].is_expanded = true;
        cx.notify();
    }

    fn load_children(&mut self, index: usize, window: &mut Window, cx: &mut Context<Self>) {
        let entry = &self.entries[index];
        let item = entry.item.clone();
        let kind = entry.kind.clone();
        let depth = entry.depth;
        let server_id = entry.server_id;

        let project = self.project.clone();

        log::info!("Loading children for {:?} entry at index {} (item: {})", kind, index, item.name);

        let task = match kind {
            HierarchyKind::Incoming => {
                cx.spawn_in(window, async move |panel, cx| {
                    log::info!("Requesting incoming calls for {}", item.name);
                    let result = project
                        .update(cx, |project, cx| {
                            project.incoming_calls(item.clone(), server_id, cx)
                        })
                        .ok()?
                        .await;

                    log::info!("Incoming calls request completed for {}", item.name);

                    panel
                        .update_in(cx, |panel, _window, cx| {
                            panel.pending_requests.remove(&index);

                            match result {
                                Ok(Some(calls)) => {
                                    log::info!("Received {} incoming calls", calls.len());
                                    panel.insert_incoming_children(index, calls, HierarchyKind::Incoming, depth, cx);
                                }
                                Ok(None) => {
                                    log::info!("No incoming calls available");
                                    if index < panel.entries.len() {
                                        panel.entries[index].children_loaded = true;
                                    }
                                }
                                Err(ref e) => {
                                    log::error!("Error loading incoming calls: {}", e);
                                    if index < panel.entries.len() {
                                        panel.entries[index].children_loaded = true;
                                    }
                                }
                            }

                            cx.notify();
                        })
                        .ok()?;

                    Some(())
                })
            }
            HierarchyKind::Outgoing => {
                cx.spawn_in(window, async move |panel, cx| {
                    log::info!("Requesting outgoing calls for {}", item.name);
                    let result = project
                        .update(cx, |project, cx| {
                            project.outgoing_calls(item.clone(), server_id, cx)
                        })
                        .ok()?
                        .await;

                    log::info!("Outgoing calls request completed for {}", item.name);

                    panel
                        .update_in(cx, |panel, _window, cx| {
                            panel.pending_requests.remove(&index);

                            match result {
                                Ok(Some(calls)) => {
                                    log::info!("Received {} outgoing calls", calls.len());
                                    panel.insert_outgoing_children(index, calls, HierarchyKind::Outgoing, depth, cx);
                                }
                                Ok(None) => {
                                    log::info!("No outgoing calls available");
                                    if index < panel.entries.len() {
                                        panel.entries[index].children_loaded = true;
                                    }
                                }
                                Err(ref e) => {
                                    log::error!("Error loading outgoing calls: {}", e);
                                    if index < panel.entries.len() {
                                        panel.entries[index].children_loaded = true;
                                    }
                                }
                            }

                            cx.notify();
                        })
                        .ok()?;

                    Some(())
                })
            }
        };

        self.pending_requests.insert(index, task);
    }

    fn insert_incoming_children(
        &mut self,
        parent_index: usize,
        calls: Vec<lsp::CallHierarchyIncomingCall>,
        kind: HierarchyKind,
        parent_depth: usize,
        cx: &mut Context<Self>,
    ) {
        if parent_index >= self.entries.len() {
            log::warn!("Parent index {} out of bounds (entries.len = {})", parent_index, self.entries.len());
            return;
        }

        let server_id = self.entries[parent_index].server_id;

        self.entries[parent_index].children_loaded = true;
        self.entries[parent_index].is_expanded = true;

        let child_depth = parent_depth + 1;

        let new_entries: Vec<HierarchyEntry> = calls
            .into_iter()
            .map(|call| {
                let item = call.from;
                log::info!("Adding incoming call from: {}", item.name);
                HierarchyEntry {
                    item,
                    kind: kind.clone(),
                    depth: child_depth,
                    parent_index: Some(parent_index),
                    is_expanded: false,
                    children: Vec::new(),
                    children_loaded: false,
                    server_id,
                }
            })
            .collect();

        log::info!("Inserting {} incoming children at parent index {}", new_entries.len(), parent_index);
        self.insert_children_entries(parent_index, new_entries, cx);
    }

    fn insert_outgoing_children(
        &mut self,
        parent_index: usize,
        calls: Vec<lsp::CallHierarchyOutgoingCall>,
        kind: HierarchyKind,
        parent_depth: usize,
        cx: &mut Context<Self>,
    ) {
        if parent_index >= self.entries.len() {
            log::warn!("Parent index {} out of bounds (entries.len = {})", parent_index, self.entries.len());
            return;
        }

        let server_id = self.entries[parent_index].server_id;

        self.entries[parent_index].children_loaded = true;
        self.entries[parent_index].is_expanded = true;

        let child_depth = parent_depth + 1;

        let new_entries: Vec<HierarchyEntry> = calls
            .into_iter()
            .map(|call| {
                let item = call.to;
                log::info!("Adding outgoing call to: {}", item.name);
                HierarchyEntry {
                    item,
                    kind: kind.clone(),
                    depth: child_depth,
                    parent_index: Some(parent_index),
                    is_expanded: false,
                    children: Vec::new(),
                    children_loaded: false,
                    server_id,
                }
            })
            .collect();

        log::info!("Inserting {} outgoing children at parent index {}", new_entries.len(), parent_index);
        self.insert_children_entries(parent_index, new_entries, cx);
    }

    fn insert_children_entries(
        &mut self,
        parent_index: usize,
        new_entries: Vec<HierarchyEntry>,
        cx: &mut Context<Self>,
    ) {
        let insert_pos = parent_index + 1;

        let child_count = new_entries.len();
        let child_indices: Vec<usize> = (insert_pos..insert_pos + child_count).collect();

        // Insert new entries
        self.entries.splice(insert_pos..insert_pos, new_entries);

        // Update parent's children
        self.entries[parent_index].children = child_indices;

        // Update indices for entries after insertion
        self.update_indices_after_insertion(parent_index, child_count);

        cx.notify();
    }

    fn update_indices_after_insertion(&mut self, after_index: usize, count: usize) {
        for entry in &mut self.entries {
            if let Some(parent_idx) = entry.parent_index {
                if parent_idx > after_index {
                    entry.parent_index = Some(parent_idx + count);
                }
            }

            for child_idx in &mut entry.children {
                if *child_idx > after_index {
                    *child_idx += count;
                }
            }
        }
    }

    fn update_indices_after_removal(&mut self, after_index: usize, count: usize) {
        for entry in &mut self.entries {
            if let Some(parent_idx) = entry.parent_index {
                if parent_idx > after_index {
                    entry.parent_index = Some(parent_idx.saturating_sub(count));
                }
            }

            for child_idx in &mut entry.children {
                if *child_idx > after_index {
                    *child_idx = child_idx.saturating_sub(count);
                }
            }
        }
    }

    fn dispatch_context(&self, _window: &mut Window, _cx: &mut Context<Self>) -> gpui::KeyContext {
        let mut dispatch_context = gpui::KeyContext::new_with_defaults();
        dispatch_context.add("CallHierarchyPanel");
        dispatch_context.add("menu");
        dispatch_context
    }

    fn select_next(&mut self, _: &SelectNext, _window: &mut Window, cx: &mut Context<Self>) {
        if self.entries.is_empty() {
            return;
        }

        let next_index = match self.selected_entry {
            Some(current) => (current + 1).min(self.entries.len() - 1),
            None => 0,
        };

        self.selected_entry = Some(next_index);
        cx.notify();
    }

    fn select_previous(&mut self, _: &SelectPrevious, _window: &mut Window, cx: &mut Context<Self>) {
        if self.entries.is_empty() {
            return;
        }

        let prev_index = match self.selected_entry {
            Some(current) => current.saturating_sub(1),
            None => self.entries.len() - 1,
        };

        self.selected_entry = Some(prev_index);
        cx.notify();
    }

    fn expand_selected_entry(&mut self, _: &ExpandSelectedEntry, window: &mut Window, cx: &mut Context<Self>) {
        if let Some(index) = self.selected_entry {
            if index < self.entries.len() && !self.entries[index].is_expanded {
                self.toggle_expand_entry(index, window, cx);
            }
        }
    }

    fn collapse_selected_entry(&mut self, _: &CollapseSelectedEntry, _window: &mut Window, cx: &mut Context<Self>) {
        if let Some(index) = self.selected_entry {
            if index < self.entries.len() && self.entries[index].is_expanded {
                self.collapse_entry(index, cx);
            }
        }
    }

    fn open_selected_entry(&mut self, _: &OpenSelectedEntry, window: &mut Window, cx: &mut Context<Self>) {
        if let Some(index) = self.selected_entry {
            self.open_entry(index, window, cx);
        }
    }

    fn open_entry(&mut self, index: usize, window: &mut Window, cx: &mut Context<Self>) {
        if index >= self.entries.len() {
            return;
        }

        let entry = &self.entries[index];
        let item = entry.item.clone();

        let Some(workspace) = self.workspace.upgrade() else {
            return;
        };

        let project = self.project.clone();

        cx.spawn_in(window, async move |_panel, cx| {
            // Convert LSP URI to file path
            let path = item.uri.to_file_path().ok()?;

            // Find the worktree for this path to get a ProjectPath
            let project_path = project.update(cx, |project, cx| {
                project.find_worktree(&path, cx).map(|(worktree, relative_path)| {
                    (worktree.read(cx).id(), relative_path)
                })
            }).ok()??;

            // Open the buffer
            let buffer = project
                .update(cx, |project, cx| {
                    project.open_buffer(project_path, cx)
                })
                .ok()?
                .await
                .ok()?;

            // Convert LSP range to buffer anchors
            let range = buffer.read_with(cx, |buffer, _| {
                let start = buffer.clip_point_utf16(
                    language::point_from_lsp(item.selection_range.start),
                    text::Bias::Left,
                );
                let end = buffer.clip_point_utf16(
                    language::point_from_lsp(item.selection_range.end),
                    text::Bias::Left,
                );
                buffer.anchor_after(start)..buffer.anchor_before(end)
            }).ok()?;

            // Open the buffer in the workspace and navigate to the range
            workspace.update_in(cx, |workspace, window, cx| {
                let pane = workspace.active_pane().clone();

                let editor = workspace.open_project_item(
                    pane.clone(),
                    buffer.clone(),
                    true,
                    true,
                    window,
                    cx,
                );

                window.defer(cx, move |window, cx| {
                    editor.update(cx, |editor: &mut editor::Editor, cx| {
                        // Disable history to avoid cluttering nav history
                        pane.update(cx, |pane, _| pane.disable_history());

                        // Navigate to the range by converting to buffer points
                        let (start_point, end_point) = buffer.read_with(cx, |buffer, _| {
                            (range.start.to_point(buffer), range.end.to_point(buffer))
                        });

                        // Select the range
                        editor.change_selections(editor::SelectionEffects::scroll(Autoscroll::center()), window, cx, |s| {
                            s.select_ranges([start_point..end_point]);
                        });

                        pane.update(cx, |pane, _| pane.enable_history());
                    });
                });
            }).ok()?;

            Some(())
        })
        .detach();
    }

    fn render_entry(&self, ix: usize, panel_handle: WeakEntity<Self>, _cx: &App) -> impl IntoElement {
        let entry = &self.entries[ix];
        let is_selected = self.selected_entry == Some(ix);

        let indent_level = entry.depth;
        let has_children = match entry.kind {
            HierarchyKind::Incoming | HierarchyKind::Outgoing => true,
        };

        // Icon to indicate direction: incoming (arrow down) or outgoing (arrow up)
        let direction_icon = match entry.kind {
            HierarchyKind::Incoming => IconName::ArrowDown,
            HierarchyKind::Outgoing => IconName::ArrowUp,
        };

        let name = entry.item.name.clone();
        let detail = entry.item.detail.clone().unwrap_or_default();

        let panel_handle_for_toggle = panel_handle.clone();

        ListItem::new(ix)
            .indent_level(indent_level)
            .indent_step_size(px(20.0))
            .toggle_state(is_selected)
            .toggle(has_children.then_some(entry.is_expanded))
            .on_toggle(move |_event, window, cx| {
                if let Some(panel) = panel_handle_for_toggle.upgrade() {
                    panel.update(cx, |panel, cx| {
                        panel.toggle_expand_entry(ix, window, cx);
                    });
                }
            })
            .start_slot(
                Icon::new(direction_icon).size(IconSize::XSmall).color(ui::Color::Muted)
            )
            .on_click(move |_event, window, cx| {
                if let Some(panel) = panel_handle.upgrade() {
                    panel.update(cx, |panel, cx| {
                        panel.selected_entry = Some(ix);
                        panel.open_entry(ix, window, cx);
                    });
                }
            })
            .child(
                h_flex()
                    .gap_2()
                    .child(Label::new(name))
                    .when(!detail.is_empty(), |el| {
                        el.child(
                            Label::new(detail)
                                .size(ui::LabelSize::Small)
                                .color(ui::Color::Muted),
                        )
                    }),
            )
    }
}

impl EventEmitter<PanelEvent> for CallHierarchyPanel {}
impl EventEmitter<DismissEvent> for CallHierarchyPanel {}

impl Focusable for CallHierarchyPanel {
    fn focus_handle(&self, _cx: &App) -> FocusHandle {
        self.focus_handle.clone()
    }
}

impl Panel for CallHierarchyPanel {
    fn persistent_name() -> &'static str {
        CALL_HIERARCHY_PANEL_KEY
    }

    fn panel_key() -> &'static str {
        CALL_HIERARCHY_PANEL_KEY
    }

    fn position(&self, _window: &Window, _cx: &App) -> DockPosition {
        DockPosition::Right
    }

    fn position_is_valid(&self, position: DockPosition) -> bool {
        matches!(position, DockPosition::Right | DockPosition::Left)
    }

    fn set_position(&mut self, _position: DockPosition, _window: &mut Window, cx: &mut Context<Self>) {
        cx.notify();
    }

    fn size(&self, _window: &Window, _cx: &App) -> Pixels {
        self.width.unwrap_or(px(360.0))
    }

    fn set_size(&mut self, size: Option<Pixels>, _window: &mut Window, cx: &mut Context<Self>) {
        self.width = size;
        cx.notify();
    }

    fn icon(&self, _window: &Window, _cx: &App) -> Option<IconName> {
        Some(IconName::ListTree)
    }

    fn icon_tooltip(&self, _window: &Window, _cx: &App) -> Option<&'static str> {
        Some("Call Hierarchy Panel")
    }

    fn toggle_action(&self) -> Box<dyn gpui::Action> {
        Box::new(ToggleFocus)
    }

    fn activation_priority(&self) -> u32 {
        100
    }
}

impl Render for CallHierarchyPanel {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let entry_count = self.entries.len();

        v_flex()
            .key_context(self.dispatch_context(window, cx))
            .on_action(cx.listener(Self::select_next))
            .on_action(cx.listener(Self::select_previous))
            .on_action(cx.listener(Self::expand_selected_entry))
            .on_action(cx.listener(Self::collapse_selected_entry))
            .on_action(cx.listener(Self::open_selected_entry))
            .size_full()
            .bg(cx.theme().colors().panel_background)
            .child(
                h_flex()
                    .p_2()
                    .border_b_1()
                    .border_color(cx.theme().colors().border)
                    .child(Label::new("Call Hierarchy")),
            )
            .child(
                div()
                    .flex_1()
                    .overflow_hidden()
                    .when(entry_count > 0, |el| {
                        let panel_weak = cx.entity().downgrade();
                        el.child(
                            uniform_list(
                                "call-hierarchy-entries",
                                entry_count,
                                move |visible_range, _window, cx| {
                                    visible_range
                                        .map(|ix| {
                                            panel_weak
                                                .upgrade()
                                                .map(|panel| {
                                                    panel.read(cx).render_entry(ix, panel_weak.clone(), cx).into_any_element()
                                                })
                                                .unwrap_or_else(|| div().into_any_element())
                                        })
                                        .collect()
                                },
                            )
                            .size_full()
                            .track_scroll(self.scroll_handle.clone()),
                        )
                    })
                    .when(entry_count == 0, |el| {
                        let message = if self.root_item.is_some() {
                            "No callers or callees found"
                        } else {
                            "Right-click on a symbol and select 'Show Call Hierarchy'\nor press Shift+Alt+H"
                        };
                        el.child(
                            div()
                                .flex_1()
                                .flex()
                                .items_center()
                                .justify_center()
                                .child(
                                    v_flex()
                                        .gap_2()
                                        .items_center()
                                        .child(Label::new(message).color(ui::Color::Muted))
                                ),
                        )
                    }),
            )
    }
}

pub fn init(cx: &mut App) {
    cx.observe_new(|workspace: &mut Workspace, _window, _cx| {
        workspace.register_action(|workspace, _: &ToggleFocus, window, cx| {
            workspace.toggle_panel_focus::<CallHierarchyPanel>(window, cx);
        });
    })
    .detach();
}

impl CallHierarchyPanel {
    pub async fn load(
        workspace: WeakEntity<Workspace>,
        mut cx: AsyncWindowContext,
    ) -> anyhow::Result<Entity<Self>> {
        workspace.update_in(&mut cx, |workspace, window, cx| {
            Self::new(workspace, window, cx)
        })
    }
}

/// Helper function to open the call hierarchy panel with the given item
pub fn open_panel_with_item(
    workspace: &mut Workspace,
    item: CallHierarchyItem,
    server_id: language::LanguageServerId,
    window: &mut Window,
    cx: &mut Context<Workspace>,
) {
    workspace.focus_panel::<CallHierarchyPanel>(window, cx);

    if let Some(panel) = workspace.panel::<CallHierarchyPanel>(cx) {
        // First set up the hierarchy structure
        panel.update(cx, |panel, cx| {
            panel.root_item = Some(item.clone());
            panel.entries.clear();
            panel.selected_entry = None;

            // Create root entry with both incoming and outgoing sections
            let incoming_root = HierarchyEntry {
                item: item.clone(),
                kind: HierarchyKind::Incoming,
                depth: 0,
                parent_index: None,
                is_expanded: false,
                children: Vec::new(),
                children_loaded: false,
                server_id,
            };

            let outgoing_root = HierarchyEntry {
                item,
                kind: HierarchyKind::Outgoing,
                depth: 0,
                parent_index: None,
                is_expanded: false,
                children: Vec::new(),
                children_loaded: false,
                server_id,
            };

            panel.entries.push(incoming_root);
            panel.entries.push(outgoing_root);
            cx.notify();
        });

        // Then defer loading children to ensure we have Window access
        let panel_handle = panel.clone();
        log::info!("Deferring automatic load of incoming and outgoing calls");
        window.defer(cx, move |window, cx| {
            log::info!("Executing deferred load of children");
            panel_handle.update(cx, |panel, cx| {
                log::info!("Panel has {} entries, loading children for indices 0 and 1", panel.entries.len());
                panel.load_children(0, window, cx); // Incoming
                panel.load_children(1, window, cx); // Outgoing
            });
        });
    }
}
