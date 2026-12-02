# Runvil Prompt Composability

## Goals/Requirements

* high level: some way to include sections from one prompt inside another
* requirement: lua code sections and markdown-only sections defined outside the prompt can be accessed
* requirement: changing shared code or prose must not require recompiling anything
* requirement: works in the Workshop and similar hosts

Today the only cross-file mechanism is `execute`, which runs another prompt as a whole and returns its final text. Nothing lets a prompt use another file's Lua functions or sections directly.

## Option 1: pack preludes

A Runvil Pack can add Lua functions to a prompt through a prelude, but only one of the three ways of adding a plugin can supply one:

1. Rust plugin compiled into the Host (`HostBuilder::with_rust_plugin`): can set a prelude.
2. C-contract plugin linked into the Host (`HostBuilder::with_plugin`): no prelude.
3. C-contract plugin loaded as a DLL (`with_plugin_dir` / `with_plugin_file`): no prelude.

The Engine side of preludes works, and the intended use is Lua wrappers around a Pack's own tools, but none of the Packs that ship today (`web`, `std`, `bash`, `mcp`, `user`, `subagents`) defines a prelude. The C contract's `RvPackInfo` carries only a name and a description, so a DLL drop-in would need a contract change plus a harness loader change.

Preludes also see only a limited set of globals: base Lua functions, `string`, `table`, `math`, `utf8`, `tools`, `store`, `untrusted`, `json`, and a read-only `var`. There is no `markdown`, `prompt`, `models`, `call`, or `require`, so a prelude can't read prompt sections.

Option 1 meets the requirements only partly. Lua functions work, but markdown-only sections can exist only as Lua strings inside the prelude, with no `markdown` library to parse them. It also only works through a Rust plugin compiled into every Host that needs it.

## Option 2: import prompts listed under `prompts:` (Engine change)

Reuse the existing `prompts:` frontmatter key, which today lists the prompts `execute` may run. A listed prompt can also be imported:

    prompts:
      - strings.md

`require` with a filename returns a handle to that prompt. The handle loads library sections and reads sections from the imported prompt, the same way `require '/lib'` and `prompt.section` work on the current prompt:

    local strings = require 'strings.md'
    local strlib = strings.require('/lib')
    local style = strings.section('/House style')

The imported prompt is an ordinary prompt and its libraries are ordinary sections, with no special preamble or module file.

Design Decisions:

* `require` refuses a filename not listed under `prompts:`, the same rule as `execute`. Filenames never start with `/`, so they can't be confused with section paths.
* Paths written in imported code (`prompt.section`, `require`) resolve in the imported prompt, even when the caller calls its functions later. Today's per-library environment already does this within one prompt; the library key gains the prompt.
* First cut: `call`, `jump`, and `tasks` raise an error in imported code.
* Imported code's globals stay in its own environment. Only the value its library returns reaches the caller. It still sees the Engine globals and shares the caller's `var`.
* The imported prompt's frontmatter: `runvil:` is checked, its own `prompts:` governs its nested imports, and its `uses:` preludes install into its own environment. `models:`, `max_tool_iterations`, and `args:` come from the caller.
* The `require` cache and cycle check are keyed by prompt and section, so cycles across files are caught.
* Every traceback frame names its file, as in ``strings.md section `lib` prologue:18``. The order stays Lua-style.
* A prompt that is imported and also run directly must not let its walk reach a library section, the same rule as in-prompt libraries today.

This option meets every requirement: shared Lua and Markdown live in ordinary prompt files, and edits take effect on the next run. It needs an Engine change, though.

## Engine vs Host

* Engine: refusing names not listed under `prompts:`, parsing every listed prompt before the run starts, `execute`, and the import design above.
* Host: what a listed name such as `strings.md` resolves to. The Engine asks the Host's `PromptFinder` for each name and never reads files itself.
* Names are Host-specific. The Workshop's finder serves the agents in its agents folder by file stem, so `strings.md` in that folder is listed as `strings`, and subfolders are not reachable. Imports would reuse that finder with no Host change.
