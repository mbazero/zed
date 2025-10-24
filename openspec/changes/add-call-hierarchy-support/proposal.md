# Change Proposal: Add Call Hierarchy Support

**Change ID**: `add-call-hierarchy-support`
**Status**: Proposed
**Created**: 2025-10-24
**Author**: Claude Code

## Summary

Add support for the Language Server Protocol's Call Hierarchy feature, enabling users to visualize and navigate incoming and outgoing function/method calls in their codebase. This feature is supported by multiple LSP servers (rust-analyzer, gopls, clangd, typescript-language-server, etc.) and is a frequently requested capability for code navigation and understanding.

## Motivation

### Problem

Currently, Zed lacks support for the LSP Call Hierarchy protocol, which prevents users from:
- Discovering all callers of a function (incoming calls)
- Discovering all callees from a function (outgoing calls)
- Understanding code flow and dependencies in large codebases
- Refactoring with confidence by seeing all call sites

This is particularly important for developers working in large codebases where understanding the impact of changes requires comprehensive call-site analysis.

### User Impact

**Who Benefits:**
- All developers working with languages that have LSP servers supporting call hierarchy (Rust, Go, TypeScript, JavaScript, C++, Java, Haskell, and more)
- Teams performing refactoring or code cleanup operations
- Developers exploring unfamiliar codebases

**Value Proposition:**
- Improved code navigation and understanding
- Faster refactoring workflows
- Better impact analysis before making changes
- Feature parity with VS Code and other modern editors

### Reference Issue

GitHub Issue: [#14203](https://github.com/zed-industries/zed/issues/14203)

## Scope

### In Scope

1. **LSP Protocol Integration**
   - Support for `textDocument/prepareCallHierarchy` request
   - Support for `callHierarchy/incomingCalls` request
   - Support for `callHierarchy/outgoingCalls` request

2. **Editor Actions**
   - New "Show Call Hierarchy" action accessible via:
     - Context menu on symbols
     - Keyboard shortcut
     - Command palette

3. **UI Panel**
   - New hierarchical panel displaying call relationships
   - Tree view showing incoming and outgoing calls
   - Navigation to call sites on selection
   - Ability to expand/collapse hierarchy levels

4. **Multi-language Support**
   - Generic implementation working with any LSP server that supports the protocol
   - No language-specific customization required

### Out of Scope

- Custom call hierarchy implementations for languages without LSP support
- Graph visualization of call hierarchies (initial implementation uses tree view)
- Cross-project call hierarchy (limited to current workspace)
- Performance optimizations beyond initial implementation
- Advanced filtering/search within call hierarchy results

### Future Considerations

- Inline call hierarchy peek view (similar to VS Code)
- Call hierarchy graph visualization
- Performance optimizations for very deep hierarchies
- Persistent call hierarchy state across editor sessions

## Impact Analysis

### Components Affected

1. **LSP Integration** (`crates/lsp/`, `crates/project/src/lsp_store.rs`)
   - New LSP request methods for call hierarchy protocol
   - Capability checking for server support

2. **Editor** (`crates/editor/src/`)
   - New action: `ShowCallHierarchy`
   - Context menu integration
   - Keyboard shortcut binding

3. **UI** (New crate or extension to existing panel system)
   - New call hierarchy panel component
   - Tree view implementation
   - Navigation integration

4. **Project** (`crates/project/`)
   - Coordination between LSP and UI layers
   - Workspace-level call hierarchy queries

### Breaking Changes

None. This is a purely additive feature.

### Dependencies

- Requires LSP servers to implement the Call Hierarchy protocol (LSP 3.16+)
- Leverages existing tree view/panel UI patterns from outline_panel
- Uses existing LSP infrastructure for requests

### Migration Path

N/A - No migration required for new feature.

## Alternatives Considered

### Alternative 1: Extend "Find All References" Instead

**Pros:**
- Reuses existing UI
- Simpler implementation

**Cons:**
- Doesn't provide hierarchical view
- Doesn't distinguish between incoming/outgoing calls
- Misses the semantic context that call hierarchy provides
- Doesn't match user expectations from other editors

**Decision:** Rejected - Call hierarchy is semantically different and provides richer information

### Alternative 2: Inline Peek View Only (No Panel)

**Pros:**
- Less UI chrome
- Faster for quick lookups

**Cons:**
- Limited screen real estate for deep hierarchies
- Can't keep reference open while navigating
- Harder to explore multiple levels

**Decision:** Deferred to future iteration - Start with panel for better exploration

### Alternative 3: Graph Visualization

**Pros:**
- More intuitive for complex call patterns
- Better for circular dependencies

**Cons:**
- More complex to implement
- Requires additional UI framework support
- May be overwhelming for simple cases

**Decision:** Deferred to future iteration - Tree view is simpler and matches VS Code

## Success Criteria

### Functional Requirements

- [ ] User can invoke "Show Call Hierarchy" on a function/method symbol
- [ ] Panel displays incoming calls for selected symbol
- [ ] Panel displays outgoing calls for selected symbol
- [ ] User can navigate to call sites by clicking items
- [ ] Hierarchy can be expanded/collapsed at each level
- [ ] Works with all supported LSP servers that implement the protocol

### Non-Functional Requirements

- [ ] Call hierarchy requests complete within 2 seconds for typical codebases
- [ ] UI remains responsive while loading hierarchy data
- [ ] Panel integrates consistently with existing Zed panel system
- [ ] Keyboard navigation works throughout the hierarchy

### Acceptance Tests

1. Open Rust file with rust-analyzer, invoke call hierarchy on a function → See incoming/outgoing calls
2. Click on a call site in hierarchy → Editor navigates to that location
3. Expand a hierarchy node → Children load and display correctly
4. Switch between incoming/outgoing views → UI updates appropriately
5. Invoke on symbol without calls → Appropriate empty state shown

## Implementation Notes

### Key Technical Decisions

1. **Panel vs Inline View**: Start with panel implementation (similar to outline_panel) for better exploration, consider inline peek view in future
2. **Tree Structure**: Use existing tree UI patterns from outline_panel and project_panel
3. **LSP Request Pattern**: Follow existing patterns from go_to_definition and find_all_references
4. **Caching**: Initial implementation without aggressive caching, optimize later if needed

### Architecture Overview

```
User Action (Context Menu / Keyboard)
    ↓
Editor Action Handler (ShowCallHierarchy)
    ↓
Project LSP Coordinator
    ↓
LSP Server (prepareCallHierarchy → incoming/outgoingCalls)
    ↓
Call Hierarchy Panel (Tree View)
    ↓
Navigation on Selection
```

### Open Questions

1. **Default view mode**: Should panel default to showing incoming calls, outgoing calls, or both?
   - **Recommendation**: Both, with separate expandable sections (matches VS Code)

2. **Panel placement**: Where should the call hierarchy panel appear by default?
   - **Recommendation**: Right panel, similar to outline panel

3. **Keybinding**: What should be the default keyboard shortcut?
   - **Recommendation**: Follow VS Code convention if possible, or use available Zed shortcut

## References

- [LSP Call Hierarchy Specification](https://microsoft.github.io/language-server-protocol/specifications/lsp/3.17/specification/#textDocument_prepareCallHierarchy)
- [GitHub Issue #14203](https://github.com/zed-industries/zed/issues/14203)
- [VS Code Call Hierarchy](https://code.visualstudio.com/docs/editor/editingevolved#_call-hierarchy)

## Appendix

### Supported LSP Servers

As of proposal creation, the following LSP servers support call hierarchy:
- rust-analyzer (Rust)
- gopls (Go)
- clangd (C/C++)
- typescript-language-server / vtsls (TypeScript/JavaScript)
- jdtls (Java)
- haskell-language-server (Haskell)
- And more...

### Related Zed Features

- Go to Definition (`GoToDefinition`)
- Find All References (`FindAllReferences`)
- Outline Panel (`outline_panel`)
- Project Symbols (`project_symbols`)
