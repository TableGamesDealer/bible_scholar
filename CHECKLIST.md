1. Core Architecture & Data Handling

Multi-source downloader (CLI): Fetch Bibles from various free JSON APIs (different schemes) and other sources (USFM-native where available).
Normalization layer: Convert all incoming JSON blobs into a unified internal Rust domain model (e.g., Book, Chapter, Verse, Paragraph, Heading, Note, Poetry, etc.).
USFM as canonical storage format: Export normalized data to standard USFM files (one file per book) in the user's workspace. Use usfm3 crate for parsing, normalization, error-tolerance, and output formats (USJ, normalized USFM, verse-reference maps, USX).
Import support for mainstream USFM sources: Direct parsing and ingestion of existing USFM Bibles without loss of semantics (footnotes, cross-references, poetry, etc.).
Persistent workspace management: Store multiple translations/versions in a user-managed folder structure, with metadata (language, version, copyright info, etc.).

2. TUI / CLI Workspace Manager

CLI commands: Download, list, update, delete, search Bibles; manage workspace; launch editor with LSP.
Terminal User Interface (TUI): Browse/download Bibles, select translations, open chapters/books, launch viewer or external editor.
Built-in TUI viewer: Render clean, natural readable text (paragraphs, headings, poetry with proper line breaks/indentation, verse numbers styled appropriately) using parsed USFM/USJ or the internal model.
Workspace overview: Show installed Bibles, quick search across translations, basic comparison tools.

3. Rendering & User-Facing Text Presentation

Clean natural text rendering: Generate plain, readable Bible text from USFM (no backslash marker spam visible to casual readers).
Dual-view support:
Default: Clean natural text view (virtual document or decorated view).
Advanced: Raw USFM markup view (for precise editing when needed).

Rich formatting in views: Proper paragraphs (\p), section headings (\s1), poetry line breaks and indentation, character styles (italics, bold, etc.), footnotes as hoverable/superscript indicators.
Switch between views: Commands/code actions to toggle between clean reading mode and markup mode.

4. LSP (Language Server Protocol) Features – "Code-Level" Bible Study

Custom LSP server (built with tower-lsp in Rust): Runs alongside the TUI/CLI and attaches to editors for the workspace.
Virtual / generated documents: Serve clean natural text via custom URIs (e.g., bible://mat/1) while tracking underlying USFM structure in memory.
Syntax / semantic highlighting: Subtle styling for headings, poetry, notes, verses (even in clean view via decorations or semantic tokens).
Hover information: Show full verse text, footnotes, alternate readings, or cross-reference previews on hover.
Go to definition / jump to verse: Click a verse reference or cross-reference to navigate within the same or another translation.
Find all references: Show where a verse is quoted or referenced across the entire workspace (multiple translations).
Verse autocomplete & injection: Intelligent completion for verse references, book names, or quick insertion of verses from any translation.
Compare verses across translations: Code action or command to display side-by-side differences or parallel views.
Diagnostics & validation: Leverage usfm3 for chapter/verse sequence checks, malformed markers, semantic rules; show as squiggles/warnings (even in clean view).
Code actions / quick fixes: "Add footnote", "Insert cross-reference", "Normalize markers", "Compare with [translation]", "Convert to poetry style", etc.
Comment / note storage: Support user annotations (as USFM footnotes or sidecar files) with inline display, virtual text, or dedicated panels.
Folding & navigation: Collapse/expand chapters, sections, or poetry blocks.
Workspace-wide search & indexing: Fast lookups using verse-reference maps from usfm3.

5. Editor Integration & Polish

VS Code extension (lightweight): Registers the LSP, provides commands ("Open Bible in Clean View"), handles virtual documents, contributes Bible-specific menus.
Neovim / other LSP clients: Configuration guidance or auto-setup from the TUI/CLI.
USFM syntax highlighting: Bundle or recommend a grammar for raw USFM files (for power users).
Seamless launch: TUI/CLI can open the workspace directly in the user's preferred editor with LSP already running.

6. Additional Nice-to-Haves (Future/Stretch Features)

Export to other formats: Plain text, Markdown, HTML, JSON, or print-ready from the unified model/USFM.
User-contributed notes & highlights: Persistent across sessions, synced with USFM where possible.
Search & concordance tools: Word/phrase search across translations with LSP-powered results.
Audio / multimedia links: If sources provide them, surface via hover or code lenses.
Error-tolerant handling: Graceful fallbacks for imperfect USFM/JSON inputs (already strong with usfm3).
Performance optimizations: Caching of parsed USJ/models, fast verse lookups.

Implementation Priority Suggestion
Phase 1 (MVP): Downloader + normalization → USFM export + basic TUI viewer + simple LSP (hover + verse navigation).
Phase 2: Clean virtual documents + autocomplete + comparisons + diagnostics.
Phase 3: Full code actions, comments, advanced editor integration, polishing.
