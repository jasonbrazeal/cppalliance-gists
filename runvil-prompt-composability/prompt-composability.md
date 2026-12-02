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

## Option 2: frontmatter require/include/import (Engine imports other prompts)

A prompt lists the prompts it imports in its frontmatter by filename:

    require:
      - strings.md
      - house-style.md

Each section that uses an import binds it with `require` and the filename, choosing its own local name:

    local strlib = require 'strings.md'
    local style = require 'house-style.md'

The Engine finds and parses every listed prompt before the run starts, and `require` refuses a filename the frontmatter does not list. A filename never starts with `/`, so it cannot be confused with an in-prompt section path such as `require '/helpers'`. As with today's `require`, each section VM loads an import at most once, and only when a section asks for it.

The value `require` returns holds the table returned by the Lua before the imported prompt's first heading, as in `strlib.slug(...)`, along with that prompt's sections, read the way `prompt.section` reads the current prompt, as in `strlib.section('/House style')`. Paths written inside the imported prompt keep resolving in that prompt, and errors point at its own file and line.

This option meets every requirement: shared Lua and Markdown live in ordinary prompt files, edits take effect on the next run, and it works on every Host, the Workshop included. It needs an Engine change, though.
