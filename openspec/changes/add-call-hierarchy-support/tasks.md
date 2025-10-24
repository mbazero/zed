# Implementation Tasks: Add Call Hierarchy Support

**Change ID**: `add-call-hierarchy-support`
**Estimated Effort**: Medium (3-5 days)

## Task Breakdown

### Phase 1: LSP Protocol Foundation

- [ ] **Add LSP types for call hierarchy**
  - Add `CallHierarchyItem`, `CallHierarchyIncomingCall`, `CallHierarchyOutgoingCall` types to `crates/lsp/src/lsp.rs` (likely already exported from `lsp-types` crate)
  - Verify these are re-exported or accessible from the `lsp` module
  - **Validation**: Types compile and are accessible from project crate

- [ ] **Implement LSP request methods**
  - Add `prepare_call_hierarchy` method to `LanguageServer` in `crates/lsp/src/lsp.rs`
  - Add `incoming_calls` method for retrieving callers
  - Add `outgoing_calls` method for retrieving callees
  - Follow existing pattern from `request::<GotoDefinition>()` and similar methods
  - **Validation**: Methods can be called and return proper futures

- [ ] **Add server capability checking**
  - Add helper to check if server supports call hierarchy in server capabilities
  - Location: `crates/project/src/lsp_store.rs` or similar
  - **Validation**: Can detect when a language server supports/doesn't support call hierarchy

### Phase 2: Editor Action and Command

- [ ] **Define ShowCallHierarchy action**
  - Add `ShowCallHierarchy` action to `crates/editor/src/actions.rs`
  - Follow pattern of `GoToDefinition` and `FindAllReferences`
  - Add appropriate doc comment describing the action
  - **Validation**: Action compiles and appears in actions list

- [ ] **Implement action handler**
  - Add `show_call_hierarchy` method to `impl Editor` in `crates/editor/src/editor.rs`
  - Extract current symbol position and buffer information
  - Call into project layer to initiate call hierarchy request
  - Handle case where no symbol is at cursor
  - **Validation**: Action can be dispatched from editor

- [ ] **Add context menu integration**
  - Update `crates/editor/src/mouse_context_menu.rs` to include "Show Call Hierarchy" option
  - Position it near "Go to Definition" and "Find All References"
  - **Validation**: Right-clicking on a symbol shows the menu item

- [ ] **Add keyboard shortcut**
  - Add default keybinding to `assets/keymaps/default-*.json` files
  - Consider platform-specific shortcuts (macOS, Linux, Windows)
  - **Validation**: Keyboard shortcut triggers the action

### Phase 3: Call Hierarchy Panel UI

- [ ] **Create call_hierarchy_panel crate**
  - Create new crate: `crates/call_hierarchy_panel/`
  - Add `Cargo.toml` with dependencies on `gpui`, `ui`, `editor`, `project`, `workspace`, etc.
  - Set up basic module structure
  - **Validation**: Crate builds successfully

- [ ] **Define panel state and data structures**
  - Create `CallHierarchyPanel` struct implementing panel traits
  - Define `CallHierarchyItem` internal representation
  - Define tree state (expanded nodes, selected item, etc.)
  - **Validation**: Data structures compile and can hold hierarchy data

- [ ] **Implement panel registration**
  - Register panel with workspace panel system
  - Follow pattern from `outline_panel` or `project_panel`
  - Add panel to workspace initialization
  - **Validation**: Panel can be opened (even if empty initially)

- [ ] **Build tree view UI**
  - Implement `Render` trait for `CallHierarchyPanel`
  - Create tree structure showing incoming and outgoing calls
  - Add expand/collapse controls for hierarchy items
  - Display symbol names, file paths, and line numbers
  - **Validation**: Panel displays mock/test hierarchy data correctly

- [ ] **Implement lazy loading for hierarchy expansion**
  - When user expands a node, trigger LSP request for that item's calls
  - Update tree state with new children
  - Show loading indicators during requests
  - **Validation**: Expanding nodes loads and displays children

- [ ] **Add navigation on item selection**
  - When user clicks/selects a call item, navigate editor to that location
  - Highlight the selected line in the editor
  - Maintain focus state appropriately
  - **Validation**: Clicking items navigates to correct locations

### Phase 4: Project-Level Integration

- [ ] **Add call hierarchy coordinator in project crate**
  - Add methods to `Project` or `LspStore` to coordinate call hierarchy requests
  - Handle multi-buffer and workspace context
  - Route requests to appropriate language server
  - **Validation**: Can query call hierarchy through project API

- [ ] **Implement prepare call hierarchy flow**
  - Given a buffer position, prepare call hierarchy via LSP
  - Return `CallHierarchyItem` or None if not available
  - Handle errors gracefully
  - **Validation**: Returns call hierarchy items for valid symbols

- [ ] **Implement incoming/outgoing calls retrieval**
  - Methods to fetch incoming and outgoing calls for a given item
  - Convert LSP responses to internal representation
  - **Validation**: Returns correct call lists from LSP server

### Phase 5: UI Polish and Edge Cases

- [ ] **Add empty state handling**
  - When no calls are found, display friendly empty state message
  - Differentiate between "no calls" and "not supported"
  - **Validation**: Appropriate messages shown for edge cases

- [ ] **Add keyboard navigation**
  - Arrow keys to navigate between items
  - Enter to navigate to selected item
  - Left/right arrows to collapse/expand
  - **Validation**: Full keyboard navigation works

- [ ] **Style and theming**
  - Apply consistent Zed theming to panel
  - Icons for incoming/outgoing calls
  - Proper spacing, fonts, and colors
  - **Validation**: Panel looks consistent with Zed UI

- [ ] **Add loading states**
  - Show spinner/progress during LSP requests
  - Prevent interaction with incomplete data
  - **Validation**: Loading indicators appear during requests

### Phase 6: Testing and Documentation

- [ ] **Write unit tests**
  - Test LSP request/response handling
  - Test tree state management (expand/collapse)
  - Test navigation logic
  - **Validation**: `cargo test` passes for new code

- [ ] **Write integration tests**
  - Test full flow from action to panel display
  - Test with mock LSP server responses
  - **Validation**: End-to-end test passes

- [ ] **Manual testing with real language servers**
  - Test with Rust (rust-analyzer)
  - Test with TypeScript (typescript-language-server)
  - Test with Go (gopls)
  - Test with C++ (clangd)
  - **Validation**: Works correctly with multiple languages

- [ ] **Add documentation**
  - Update relevant user-facing docs to mention call hierarchy
  - Add doc comments to public APIs
  - **Validation**: Documentation is clear and accurate

- [ ] **Update CHANGELOG**
  - Add entry describing the new feature
  - **Validation**: CHANGELOG entry is present

## Dependencies and Sequencing

- **Sequential**: Phase 1 must complete before Phase 2 and Phase 4
- **Sequential**: Phase 2 and Phase 3 must complete before Phase 4 integration
- **Parallel**: Phase 3 (UI) can be developed in parallel with Phase 4 (project integration) after Phase 1
- **Sequential**: Phase 5 (polish) requires Phases 3 and 4
- **Sequential**: Phase 6 (testing) should come after all functional phases

## Risk Mitigation

1. **LSP Type Availability**: Most types should already be in `lsp-types` crate. Verify early.
2. **Panel System Integration**: Follow existing panel patterns closely. Reference `outline_panel` implementation.
3. **Performance**: Implement lazy loading from the start to avoid loading entire hierarchies.
4. **Multi-language Testing**: Start with one well-supported language (Rust) and expand testing gradually.

## Validation Checklist

Before marking this change as complete:

- [ ] All functional requirements from spec.md are implemented
- [ ] All scenarios from spec.md pass manual testing
- [ ] Unit and integration tests pass
- [ ] Manual testing completed with at least 3 different language servers
- [ ] Performance meets requirements (< 2 second initial load)
- [ ] UI is consistent with Zed design patterns
- [ ] Documentation is updated
- [ ] Code review completed
- [ ] No regressions in existing LSP features
