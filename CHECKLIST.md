
Phase 1 – MVP (Core functionality – get something working in Helix)

[] Project skeleton: Rust + tower-lsp + anyhow + tracing (basic server that starts and responds to initialize/shutdown)
[] Workspace/folder detection & configuration file support (.bible-lsp.toml or similar in workspace root)
[] Basic verse reference detection & completion (trigger characters: space after book abbr, colon after chapter, etc.)
[] Hover provider: show verse text when hovering over a detected reference
[] Embedded fallback translation(s): WEB and/or KJV included in binary (~10–15 MB acceptable)
[] Persistent disk cache for additional translations (~/.cache/bible-lsp/translations/ or workspace-local)
[] Downloader/installer command or initialization hook (fetch from eBible, bible-api.com, etc.)
[] Code action provider skeleton (at minimum: “Insert full verse text” and “Switch active translation”)
[] Active translation selection (per workspace or per document)
[] Shutdown hook: normalize monofile/books mode back to per-chapter files if configured to do so

Phase 2 – Study Power Features

[] In-place translation switching via code action / command (replace verse text with another version)
[] Parallel / side-by-side preview support (custom request that returns virtual document URIs for splits)
[] Goto definition on verse references (jump to verse in same or different translation)
[] Find all references (workspace-wide symbol search for a given verse citation)
[] Inline commentary recognition (detect common patterns: //, >, {…}, blockquote after verse)
[] Code action: “Add commentary note” (insert template at cursor/selection)
[] Code action: “Extract commentary” (collect notes → generate structured commentary file)
[] Cross-reference support (load Treasury of Scripture Knowledge or basic public-domain set)
[] Hover / code action showing cross-references for a verse

Phase 3 – Polish & Advanced Capabilities

[] Word/phrase search across translation(s) via custom request (results in quickpick or scratch buffer)
[] Basic word frequency / concordance view (custom request)
[] Tree-sitter integration hooks (custom queries for refs, chapters, footnotes, commentary blocks)
[] Diff-like highlighting between two translations on the same verse/range
[] Gospel harmony / synoptic parallel view mode
[] OT-in-NT quotation highlighting & linking
[] Commentary export formats (Markdown, JSON, Anki-friendly CSV, Obsidian vault stub)
[] LRU / memory management for many loaded translations
[] Auto-git commit on shutdown (configurable, with sensible message)
[] Integrity/validation checks on load (verse count per book, no missing chapters)

Supporting / Infrastructure Items (throughout phases)

[] Config schema & parsing (.bible-lsp.toml: translations list, active default, layout preference, cache path, etc.)
[] Efficient on-disk format for translations (bincode/postcard preferred over JSON for size & speed)
[] Index building (verse → offset, optional word → verse posting list)
[] Logging & user feedback (progress messages during download/indexing)
[] Error handling & fallback UX (missing translation → warn + use bundled)
[] Documentation: README with setup, key bindings example for Helix, feature list
[] Basic tests: completion, hover, shutdown normalization logic
