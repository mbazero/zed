# Specification: LSP Call Hierarchy

**Capability ID**: `lsp-call-hierarchy`
**Status**: Proposed
**Change**: `add-call-hierarchy-support`

## Overview

This capability enables users to visualize and navigate function/method call hierarchies using the Language Server Protocol's Call Hierarchy feature. It provides a tree-based view of incoming calls (callers) and outgoing calls (callees) for any symbol in the codebase.

## ADDED Requirements

### Requirement: LSP Protocol Integration

The system SHALL support the LSP Call Hierarchy protocol to retrieve call relationship information from language servers.

#### Scenario: Prepare Call Hierarchy

**Given** a user has positioned the cursor on a function/method symbol
**And** the active language server supports the call hierarchy protocol
**When** the user invokes the "Show Call Hierarchy" action
**Then** the system sends a `textDocument/prepareCallHierarchy` request to the LSP server
**And** receives `CallHierarchyItem[]` representing the symbol(s) at that position

#### Scenario: Retrieve Incoming Calls

**Given** a valid `CallHierarchyItem` has been prepared
**When** the user requests to see incoming calls (callers)
**Then** the system sends a `callHierarchy/incomingCalls` request
**And** receives `CallHierarchyIncomingCall[]` containing calling locations and symbols
**And** displays them in the hierarchy view

#### Scenario: Retrieve Outgoing Calls

**Given** a valid `CallHierarchyItem` has been prepared
**When** the user requests to see outgoing calls (callees)
**Then** the system sends a `callHierarchy/outgoingCalls` request
**And** receives `CallHierarchyOutgoingCall[]` containing called locations and symbols
**And** displays them in the hierarchy view

#### Scenario: Server Does Not Support Call Hierarchy

**Given** the active language server does not support call hierarchy
**When** the user invokes the "Show Call Hierarchy" action
**Then** the system checks server capabilities
**And** displays a user-friendly message indicating the feature is not available
**And** does not send any call hierarchy requests

---

### Requirement: Editor Action

Users SHALL be able to invoke the call hierarchy feature through multiple interaction methods.

#### Scenario: Invoke via Context Menu

**Given** the user has right-clicked on a function/method symbol
**When** the context menu is displayed
**Then** a "Show Call Hierarchy" menu item is present
**And** selecting it triggers the call hierarchy panel to open

#### Scenario: Invoke via Keyboard Shortcut

**Given** the user has focused the cursor on a function/method symbol
**When** the user presses the call hierarchy keyboard shortcut
**Then** the call hierarchy panel opens and loads the hierarchy for that symbol

#### Scenario: Invoke via Command Palette

**Given** the user opens the command palette
**When** the user searches for "call hierarchy"
**Then** the "Show Call Hierarchy" command appears in results
**And** executing it opens the call hierarchy panel for the current symbol

#### Scenario: No Symbol at Cursor

**Given** the cursor is not positioned on a valid symbol
**When** the user invokes "Show Call Hierarchy"
**Then** the system displays an appropriate message
**And** does not open the call hierarchy panel or makes minimal change

---

### Requirement: Call Hierarchy Panel

The system SHALL provide a dedicated panel to display and interact with call hierarchy information.

#### Scenario: Display Panel with Hierarchy Tree

**Given** call hierarchy data has been retrieved from the LSP server
**When** the call hierarchy panel opens
**Then** it displays a tree view with the root symbol
**And** shows expandable sections for "Incoming Calls" and "Outgoing Calls"

#### Scenario: Expand Incoming Calls

**Given** the call hierarchy panel is open
**And** there are incoming calls for the symbol
**When** the user expands the "Incoming Calls" section
**Then** each caller is displayed with:
  - The calling symbol name
  - The file path and location
  - An expand/collapse control if that caller also has incoming calls

#### Scenario: Expand Outgoing Calls

**Given** the call hierarchy panel is open
**And** there are outgoing calls for the symbol
**When** the user expands the "Outgoing Calls" section
**Then** each callee is displayed with:
  - The called symbol name
  - The file path and location
  - An expand/collapse control if that callee also has outgoing calls

#### Scenario: Navigate to Call Site

**Given** the call hierarchy panel displays call items
**When** the user clicks on a call item
**Then** the editor navigates to that specific call location
**And** the cursor is positioned at the relevant line and column

#### Scenario: Expand Nested Hierarchy

**Given** a call item in the hierarchy has child calls
**When** the user expands that item
**Then** the system sends a new LSP request for that item's calls
**And** displays the nested results under that item
**And** maintains the expanded state of parent items

#### Scenario: Empty Call Hierarchy

**Given** the LSP server returns no incoming or outgoing calls
**When** the call hierarchy panel displays
**Then** it shows an appropriate empty state message
**And** indicates that the symbol has no call relationships

#### Scenario: Loading State

**Given** a call hierarchy request is in progress
**When** the panel is waiting for LSP response
**Then** it displays a loading indicator
**And** prevents interaction with incomplete data

---

### Requirement: Multi-Language Support

The call hierarchy feature SHALL work generically with any LSP server that implements the protocol.

#### Scenario: Rust with rust-analyzer

**Given** the user is editing a Rust file
**And** rust-analyzer is the active language server
**When** the user invokes call hierarchy on a Rust function
**Then** the panel displays call relationships from rust-analyzer
**And** navigation works to Rust source locations

#### Scenario: TypeScript with typescript-language-server

**Given** the user is editing a TypeScript file
**And** typescript-language-server is active
**When** the user invokes call hierarchy on a TypeScript method
**Then** the panel displays call relationships from the TS server
**And** navigation works to TypeScript source locations

#### Scenario: Language Without Call Hierarchy Support

**Given** the user is editing a file with an LSP server that doesn't support call hierarchy
**When** the user invokes "Show Call Hierarchy"
**Then** the system gracefully informs the user the feature is unavailable
**And** does not display an error or crash

---

### Requirement: Panel Integration

The call hierarchy panel SHALL integrate consistently with Zed's existing panel system.

#### Scenario: Panel Placement

**Given** the user opens the call hierarchy for the first time
**When** the panel is displayed
**Then** it appears in the right panel area (or user-configured location)
**And** it can be moved, resized, and closed like other panels

#### Scenario: Panel Persistence

**Given** the call hierarchy panel is open
**When** the user switches to a different file
**Then** the panel remains open with previous hierarchy data
**And** the user can invoke call hierarchy again to update the view

#### Scenario: Close Panel

**Given** the call hierarchy panel is open
**When** the user closes the panel
**Then** it is removed from view
**And** can be reopened via the "Show Call Hierarchy" action

---

### Requirement: Keyboard Navigation

Users SHALL be able to navigate the call hierarchy panel entirely with the keyboard.

#### Scenario: Navigate Between Items

**Given** the call hierarchy panel is focused
**When** the user presses arrow keys (up/down)
**Then** the selection moves between visible hierarchy items
**And** the selected item is visually highlighted

#### Scenario: Expand/Collapse with Keyboard

**Given** a hierarchy item with children is selected
**When** the user presses the right arrow key
**Then** the item expands to show its children
**When** the user presses the left arrow key
**Then** the item collapses to hide its children

#### Scenario: Navigate to Selected Item

**Given** a call item is selected in the hierarchy
**When** the user presses Enter
**Then** the editor navigates to that call location
**And** focus moves to the editor

---

### Requirement: Performance

The call hierarchy feature SHALL remain responsive and performant in typical usage scenarios.

#### Scenario: Reasonable Response Time

**Given** a user invokes call hierarchy in a typical codebase
**When** the LSP server processes the request
**Then** the initial hierarchy loads within 2 seconds
**And** the UI remains responsive during loading

#### Scenario: Lazy Loading of Nested Calls

**Given** a hierarchy with deep nesting
**When** the user expands an item
**Then** only that item's direct children are loaded
**And** deeper levels are loaded on-demand as the user expands further
**And** this prevents loading the entire hierarchy upfront

#### Scenario: UI Responsiveness During Loading

**Given** a call hierarchy request is in progress
**When** the user interacts with other parts of the editor
**Then** the editor remains responsive
**And** the loading operation does not block other actions
